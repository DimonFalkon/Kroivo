// Copyright (C) 2026 DimonFalkon. GPL-3.0-only. See NOTICE for the section 7(b) attribution term.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod desktop;
mod update;
use base64::prelude::*;
use zeroize::Zeroizing;

use kroivo::{Options, Problem, Source};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::{Theme, WindowBuilder},
};
use wry::{DragDropEvent, WebViewBuilder};

enum Msg {
    Request(Value),
    Drag(bool),
    Drop(Vec<PathBuf>),
    Progress(kroivo::Report),
    Selected(kroivo::Result<Vec<Source>>, Option<desktop::Journal>),
    Item(usize, u64),
    Completed(usize, PathBuf),
    Space(u64, Option<kroivo::Space>),
    End(kroivo::Result<kroivo::Output>),
    Available(update::Release),
    Downloaded(Option<Vec<u8>>),
    Installed(update::Outcome),
}

// Only non-destructive preferences may survive a change of source.
#[derive(Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct Preferences {
    reserve_gb: u8,
    verify: bool,
    omit_scripts: bool,
    auto_open: bool,
    #[serde(default = "enabled")]
    notify: bool,
    #[serde(default = "enabled")]
    awake: bool,
    size_limit: u64,
    count: u64,
}

fn enabled() -> bool {
    true
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            reserve_gb: 0,
            verify: false,
            omit_scripts: false,
            auto_open: false,
            notify: true,
            awake: true,
            size_limit: 49_000_000_000,
            count: 0,
        }
    }
}
impl Preferences {
    fn parse(value: Value) -> Self {
        serde_json::from_value(value)
            .ok()
            .filter(|p: &Self| matches!(p.reserve_gb, 0 | 1 | 5 | 10 | 20))
            .unwrap_or_default()
    }

    fn options(&self) -> Options {
        Options {
            reserve: u64::from(self.reserve_gb) * 1_000_000_000,
            verify: self.verify,
            omit_scripts: self.omit_scripts,
            trash_original: false,
        }
    }
}

fn destination(src: &Source, folder: &Option<PathBuf>) -> PathBuf {
    folder.clone().unwrap_or_else(|| {
        if src.parts.is_some() && src.path.is_dir() {
            src.path.clone()
        } else {
            src.path.parent().unwrap().to_owned()
        }
    })
}

fn open_folder(dir: &std::path::Path) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    let mut cmd = Command::new("/usr/bin/open");
    #[cfg(windows)]
    let mut cmd = Command::new("explorer.exe");
    #[cfg(not(any(windows, target_os = "macos")))]
    let mut cmd = Command::new("xdg-open");
    cmd.arg(dir).spawn().map(|_| ())
}

fn settings() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    let base = PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support");
    #[cfg(windows)]
    let base = PathBuf::from(std::env::var_os("APPDATA")?);
    #[cfg(not(any(windows, target_os = "macos")))]
    let base = PathBuf::from(std::env::var_os("HOME")?).join(".config");
    Some(base.join("Kroivo"))
}
fn problem(e: Problem) -> Value {
    json!({"event":"error","code":e.0,"detail":e.1})
}

fn preference(key: &str, value: &str) -> bool {
    settings()
        .and_then(|d| std::fs::read_to_string(d.join(key)).ok())
        .as_deref()
        == Some(value)
}

fn save_preference(key: &str, value: &str) {
    if let Some(dir) = settings() {
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join(key), value);
    }
}

fn appearance(dark: bool) -> (Theme, (u8, u8, u8, u8)) {
    if dark {
        (Theme::Dark, (20, 20, 22, 255))
    } else {
        (Theme::Light, (255, 255, 255, 255))
    }
}

fn main() {
    let events = EventLoopBuilder::<Msg>::with_user_event().build();
    let ipc = events.create_proxy();
    let drag = events.create_proxy();
    let proxy = events.create_proxy();
    let dark = preference("theme", "dark");
    let mut system = !dark && !preference("theme", "light");
    let (theme, bg) = appearance(dark);
    let builder = WindowBuilder::new()
        .with_title("Kroivo")
        .with_inner_size(LogicalSize::new(656., 520.))
        .with_min_inner_size(LogicalSize::new(510., 440.))
        .with_theme((!system).then_some(theme))
        .with_background_color(bg);
    #[cfg(target_os = "macos")]
    let builder = {
        use tao::platform::macos::WindowBuilderExtMacOS;
        builder
            .with_title_hidden(true)
            .with_titlebar_transparent(true)
    };
    let window = builder.build(&events).expect("Window");
    let dark = if system {
        window.theme() == Theme::Dark
    } else {
        dark
    };
    let (_, bg) = appearance(dark);
    window.set_background_color(Some(bg));
    let mut english = preference("language", "en");
    let mut prefs = Preferences::parse(
        settings()
            .and_then(|d| std::fs::read(d.join("options.json")).ok())
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default(),
    );
    let html = include_str!("../ui/index.html")
        .replace("__VERSION__", env!("CARGO_PKG_VERSION"))
        .replace(
            "__AVATAR__",
            &BASE64_STANDARD.encode(include_bytes!("../packaging/developer.jpg")),
        )
        .replace(
            "__LICENSE__",
            &concat!(include_str!("../NOTICE"), "\n", include_str!("../LICENSE"))
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;"),
        )
        .replace("__SYSTEM__", if system { "true" } else { "false" })
        .replace("/*STYLES*/", include_str!("../ui/style.css"))
        .replace("__THEME__", if dark { "dark" } else { "light" })
        .replace("<!--LOGO-->", include_str!("../packaging/icon.svg"))
        .replace("/*APP*/", include_str!("../ui/app.js"))
        .replace("__PREFS__", &json!(prefs).to_string())
        .replace("__LANG__", if english { "en" } else { "ru" });
    let web = WebViewBuilder::new()
        .with_background_color(bg)
        .with_html(html)
        .with_navigation_handler(|s| s == "about:blank" || s.starts_with("data:text/html"))
        .with_drag_drop_handler(move |event| {
            let msg = match event {
                DragDropEvent::Enter { .. } => Msg::Drag(true),
                DragDropEvent::Leave => Msg::Drag(false),
                DragDropEvent::Drop { paths, .. } => Msg::Drop(paths),
                _ => return true,
            };
            let _ = drag.send_event(msg);
            true
        })
        .with_ipc_handler(move |req| {
            if let Ok(v) = serde_json::from_str(req.body()) {
                let _ = ipc.send_event(Msg::Request(v));
            }
        })
        .build(&window);
    let web = match web {
        Ok(view) => view,
        Err(e) => {
            let reason = if english {
                "Could not open the interface. On Windows, check Microsoft Edge WebView2 Runtime."
            } else {
                "Не удалось открыть интерфейс. На Windows проверьте наличие Microsoft Edge WebView2 Runtime."
            };
            rfd::MessageDialog::new()
                .set_title("Kroivo")
                .set_description(format!("{reason}\n{e}"))
                .show();
            return;
        }
    };
    let send = move |v: Value| {
        let _ = web.evaluate_script(&format!("receive({v})"));
    };
    let mut sources: Vec<Source> = Vec::new();
    let mut journals = desktop::pending();
    let mut journal: Option<desktop::Journal> = None;
    let mut selecting = false;
    let mut completed = 0;
    let mut resumable = false;
    let pause = Arc::new(AtomicBool::new(false));
    let suspend = Arc::new(AtomicBool::new(false));
    let mut folder: Option<PathBuf> = None;
    let mut result: Option<PathBuf> = None;
    let mut busy = false;
    let mut checked = false;
    let mut available = None;
    let mut downloading = false;
    let mut installing = false;
    let mut saved_zip: Option<PathBuf> = None;
    let mut exiting = false;
    let cancel = Arc::new(AtomicBool::new(false));
    let handler = move |event: Event<Msg>,
                        _: &tao::event_loop::EventLoopWindowTarget<Msg>,
                        flow: &mut ControlFlow| {
        *flow = ControlFlow::Wait;
        let msg = match event {
            Event::WindowEvent {
                event: WindowEvent::ThemeChanged(theme),
                ..
            } if system => {
                let dark = theme == Theme::Dark;
                window.set_background_color(Some(appearance(dark).1));
                send(json!({"event":"theme","dark":dark,"system":true}));
                return;
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if installing {
                    return;
                } else if !busy {
                    *flow = ControlFlow::Exit;
                } else if !exiting {
                    let ok = rfd::MessageDialog::new()
                        .set_title("Kroivo")
                        .set_parent(&window)
                        .set_description(if resumable && english {
                            "Save this split and the remaining queue for later and quit?"
                        } else if resumable {
                            "Сохранить текущее разделение и остаток очереди перед выходом?"
                        } else if english {
                            "Cancel the current operation and quit?"
                        } else {
                            "Отменить операцию и выйти?"
                        })
                        .set_buttons(rfd::MessageButtons::YesNo)
                        .show();
                    if ok == rfd::MessageDialogResult::Yes {
                        exiting = true;
                        if resumable {
                            suspend.store(true, Ordering::Relaxed)
                        } else {
                            cancel.store(true, Ordering::Relaxed)
                        }
                    }
                }
                return;
            }
            Event::UserEvent(m) => m,
            _ => return,
        };
        let (paths, mode, pending) = match msg {
            Msg::Request(v) if v["cmd"] == "checkUpdate" && !checked => {
                checked = true;
                let proxy = proxy.clone();
                std::thread::spawn(move || {
                    if let Some(release) = update::check() {
                        let _ = proxy.send_event(Msg::Available(release));
                    }
                });
                return;
            }
            Msg::Available(release) => {
                send(
                    json!({"event":"update","state":"available","version":release.version.to_string()}),
                );
                available = Some(Arc::new(release));
                return;
            }
            Msg::Downloaded(bytes) => {
                downloading = false;
                let (Some(bytes), Some(release)) = (bytes, available.clone()) else {
                    send(json!({"event":"update","state":"failed"}));
                    return;
                };
                installing = true;
                send(json!({"event":"update","state":"installing"}));
                let proxy = proxy.clone();
                std::thread::spawn(move || {
                    let _ = proxy.send_event(Msg::Installed(release.apply(&bytes)));
                });
                return;
            }
            Msg::Installed(outcome) => {
                installing = false;
                match outcome {
                    update::Outcome::Restart => *flow = ControlFlow::Exit,
                    update::Outcome::Manual(path) => {
                        send(
                            json!({"event":"update","state":"manual","path":path.to_string_lossy()}),
                        );
                        saved_zip = Some(path);
                    }
                    update::Outcome::Failed => send(json!({"event":"update","state":"failed"})),
                }
                return;
            }
            _ if installing || downloading => return,
            Msg::Space(id, disk) => {
                send(json!({"event":"space","id":id,
                    "available":disk.as_ref().map(|d|d.available),
                    "required":disk.as_ref().map(|d|d.required),
                    "short":disk.is_some_and(|d| d.available < d.required)}));
                return;
            }
            Msg::Item(i, chunk) => {
                send(json!({"event":"item","index":i,"chunk":chunk}));
                return;
            }
            Msg::Completed(i, path) => {
                desktop::log(&sources[i], &path);
                completed = i + 1;
                return;
            }
            Msg::Progress(p) => {
                send(json!({"event":"progress","done":p.done,"index":p.index,
                    "seconds":p.seconds,"verifying":p.verifying,"stage":p.stage,"total":p.total}));
                return;
            }
            Msg::End(res) => {
                busy = false;
                if exiting {
                    *flow = ControlFlow::Exit;
                    return;
                }
                if prefs.notify && !matches!(&res, Err(Problem("cancelled" | "suspended", _))) {
                    desktop::notify(res.is_ok(), english)
                }
                journals = desktop::pending();
                send(desktop::library(&journals));
                match res {
                    Ok(out) => {
                        send(json!({"event":"done","path":out.path.to_string_lossy(),
                            "trashed":out.trashed,"warning":out.warning.map(problem),"repaired":out.repaired,"total":sources.len()}));
                        result = Some(out.path);
                    }
                    Err(e) => {
                        if completed > 0 && completed < sources.len() {
                            sources.drain(..completed);
                            journal = None;
                            send(desktop::source(&sources, &folder, &journal))
                        }
                        send(problem(e))
                    }
                }
                return;
            }
            Msg::Request(v) if v["cmd"] == "language" => {
                english = v["en"] == true;
                save_preference("language", if english { "en" } else { "ru" });
                return;
            }
            Msg::Request(v) if v["cmd"] == "theme" => {
                let dark = v["dark"] == true;
                let (theme, bg) = appearance(dark);
                system = v["system"] == true;
                window.set_theme((!system).then_some(theme));
                let dark = if system {
                    window.theme() == Theme::Dark
                } else {
                    dark
                };
                window.set_background_color(Some(if system { appearance(dark).1 } else { bg }));
                save_preference(
                    "theme",
                    if system {
                        "system"
                    } else if dark {
                        "dark"
                    } else {
                        "light"
                    },
                );
                send(json!({"event":"theme","dark":dark,"system":system}));
                return;
            }
            Msg::Request(v) if v["cmd"] == "cancel" => {
                cancel.store(true, Ordering::Relaxed);
                return;
            }
            Msg::Request(v) if v["cmd"] == "pause" => {
                pause.store(v["paused"] == true, Ordering::Relaxed);
                return;
            }
            Msg::Request(v) if v["cmd"] == "library" => {
                send(desktop::library(&journals));
                return;
            }
            Msg::Request(v) if v["cmd"] == "profile" => {
                desktop::profile(v["repo"] == true);
                return;
            }
            Msg::Selected(res, resume) => {
                selecting = false;
                match res {
                    Ok(list) => {
                        let join = list[0].parts.is_some();
                        if sources.first().is_some_and(|s| s.parts.is_some() != join)
                            || journal.is_some()
                        {
                            folder = None
                        }
                        if let Some(j) = &resume {
                            folder = j.pending.dir.parent().map(|p| p.to_owned())
                        }
                        if list.len() > 1 && folder.is_none() {
                            folder = Some(destination(&list[0], &None));
                        }
                        journal = resume;
                        sources = list;
                        result = None;
                        send(desktop::source(&sources, &folder, &journal))
                    }
                    Err(e) => send(problem(e)),
                }
                return;
            }
            _ if busy || selecting => return,
            Msg::Drag(on) => {
                send(json!({"event":"drag","on":on}));
                return;
            }
            Msg::Drop(paths) => {
                send(json!({"event":"drag","on":false}));
                (paths, None, None)
            }
            Msg::Request(mut v) => match v["cmd"].as_str().unwrap_or_default() {
                "resume" => {
                    let Some(j) = v["index"]
                        .as_u64()
                        .and_then(|i| journals.get(i as usize))
                        .cloned()
                    else {
                        return;
                    };
                    let mut paths = vec![j.pending.source.clone()];
                    paths.extend(j.pending.remaining.iter().map(|(p, _)| p.clone()));
                    (paths, Some(false), Some(j))
                }
                "forget" => {
                    if let Some(job) = v["index"].as_u64().and_then(|i| journals.get(i as usize))
                        && journal.as_ref().is_none_or(|j| j.ticket != job.ticket)
                    {
                        let _ = std::fs::remove_file(&job.ticket);
                        journals = desktop::pending();
                        send(desktop::library(&journals));
                    }
                    return;
                }
                "historyClear" => {
                    save_preference("history.json", "[]");
                    send(desktop::library(&journals));
                    return;
                }
                "historyOpen" => {
                    if let Some(p) = v["index"].as_u64().and_then(|i| {
                        desktop::history()
                            .get(i as usize)
                            .and_then(|h| h["path"].as_str())
                            .map(PathBuf::from)
                    }) {
                        let dir = if p.is_dir() {
                            Some(p.as_path())
                        } else {
                            p.parent()
                        };
                        if let Some(dir) = dir.filter(|d| d.is_dir()) {
                            let _ = open_folder(dir);
                        }
                    }
                    return;
                }
                "copy" => {
                    send(
                        json!({"event":"copied","ok":desktop::copy(v["text"].as_str().unwrap_or(""))}),
                    );
                    return;
                }
                "refresh" => {
                    if sources.len() != 1 || sources[0].parts.is_none() {
                        return;
                    }
                    (vec![sources[0].path.clone()], Some(true), None)
                }
                "installUpdate" => {
                    if let Some(release) = available.clone() {
                        downloading = true;
                        send(json!({"event":"update","state":"downloading"}));
                        let proxy = proxy.clone();
                        std::thread::spawn(move || {
                            let _ = proxy.send_event(Msg::Downloaded(release.download().ok()));
                        });
                    }
                    return;
                }
                "showUpdate" => {
                    if let Some(dir) = saved_zip.as_ref().and_then(|p| p.parent()) {
                        let _ = open_folder(dir);
                    }
                    return;
                }
                "reset" => {
                    sources.clear();
                    journal = None;
                    folder = None;
                    result = None;
                    return;
                }
                "open" => {
                    if let Some(p) = &result {
                        let dir = if p.is_dir() {
                            p.as_path()
                        } else {
                            p.parent().unwrap_or(p)
                        };
                        if let Err(e) = open_folder(dir) {
                            send(problem(e.into()))
                        }
                    }
                    return;
                }
                "preferences" => {
                    let changed = Preferences::parse(v["prefs"].clone());
                    prefs = Preferences {
                        size_limit: prefs.size_limit,
                        count: prefs.count,
                        ..changed
                    };
                    save_preference("options.json", &json!(prefs).to_string());
                    return;
                }
                "space" | "start" => {
                    let Some(src) = sources.first() else {
                        send(problem(Problem("chooseFile", String::new())));
                        return;
                    };
                    let base = destination(src, &folder);
                    let mut plan = desktop::Plan {
                        opts: prefs.options(),
                        limit: v["chunk"].as_u64().unwrap_or(0),
                        count: v["count"].as_u64().unwrap_or(0),
                        encrypted: v["encrypted"] == true,
                        recovery: v["recovery"] == true,
                        resume: journal.clone(),
                    };
                    if let Some(j) = &journal {
                        plan.opts = j.pending.options;
                        plan.count = j.pending.count;
                        plan.opts.trash_original = false;
                        plan.encrypted = j.pending.salt.is_some();
                        plan.recovery = j.pending.recovery;
                    }
                    if v["cmd"] == "space" {
                        let id = v["id"].as_u64().unwrap_or_default();
                        let proxy = proxy.clone();
                        let list = sources.clone();
                        std::thread::spawn(move || {
                            let disk = plan.space(&list, &base);
                            let _ = proxy.send_event(Msg::Space(id, disk));
                        });
                        return;
                    }
                    if src.parts.is_none() && journal.is_none() {
                        if (plan.count == 0 && !(1_000_000..=50_000_000_000).contains(&plan.limit))
                            || plan.count > kroivo::MAX_PARTS
                            || sources.iter().any(|s| {
                                plan.chunk(s, 0) == 0
                                    || s.size.div_ceil(plan.chunk(s, 0)) > kroivo::MAX_PARTS
                                    || plan.count > 0 && s.size < plan.count
                            })
                        {
                            send(problem(Problem("badSize", String::new())));
                            return;
                        }
                        prefs.count = plan.count;
                        if plan.count == 0 {
                            prefs.size_limit = plan.limit;
                        }
                        save_preference("options.json", &json!(prefs).to_string());
                    }
                    if sources.len() == 1
                        && !src.folder()
                        && journal.is_none()
                        && src.parts.is_none()
                        && v["trash"] == true
                    {
                        let question = if english {
                            "Move the original to the Trash after splitting and verifying all parts?"
                        } else {
                            "Переместить оригинал в корзину после разделения и проверки всех частей?"
                        };
                        let answer = rfd::MessageDialog::new()
                            .set_parent(&window)
                            .set_title("Kroivo")
                            .set_level(rfd::MessageLevel::Warning)
                            .set_description(format!("{question}\n\n{}", src.path.display()))
                            .set_buttons(rfd::MessageButtons::YesNo)
                            .show();
                        if answer != rfd::MessageDialogResult::Yes {
                            send(json!({"event":"declined"}));
                            return;
                        }
                        plan.opts.trash_original = true;
                    }
                    let password = Zeroizing::new(match v["password"].take() {
                        Value::String(p) => p,
                        _ => String::new(),
                    });
                    if (src.encrypted() || plan.encrypted) && password.is_empty() {
                        send(problem(Problem("password", String::new())));
                        return;
                    }
                    busy = true;
                    result = None;
                    completed = 0;
                    resumable = src.parts.is_none() && settings().is_some();
                    cancel.store(false, Ordering::Relaxed);
                    pause.store(false, Ordering::Relaxed);
                    suspend.store(false, Ordering::Relaxed);
                    let flag = cancel.clone();
                    let hold = pause.clone();
                    let stop = suspend.clone();
                    let proxy = proxy.clone();
                    let list = sources.clone();
                    let awake = prefs.awake;
                    std::thread::spawn(move || {
                        let _awake = awake.then(desktop::Awake::start);
                        let mut final_result = Err(Problem("chooseFile", String::new()));
                        for (i, s) in list.iter().enumerate() {
                            let chunk = plan.chunk(s, i);
                            let _ = proxy.send_event(Msg::Item(i, chunk));
                            let extra = kroivo::Extras {
                                password: if s.encrypted() || plan.encrypted {
                                    password.clone()
                                } else {
                                    Zeroizing::default()
                                },
                                recovery: plan.recovery,
                                count: plan.count,
                                remaining: list
                                    .iter()
                                    .enumerate()
                                    .skip(i + 1)
                                    .map(|(k, f)| (f.path.clone(), plan.chunk(f, k)))
                                    .collect(),
                                pause: hold.clone(),
                                suspend: stop.clone(),
                                journal: if s.parts.is_some() {
                                    None
                                } else if let Some(j) = plan.resume.as_ref().filter(|_| i == 0) {
                                    Some(j.ticket.clone())
                                } else {
                                    desktop::ticket()
                                },
                                resume: plan
                                    .resume
                                    .as_ref()
                                    .filter(|_| i == 0)
                                    .map(|j| j.pending.clone()),
                            };
                            final_result =
                                kroivo::run_job(s, &base, chunk, plan.opts, &extra, &flag, |r| {
                                    let _ = proxy.send_event(Msg::Progress(r));
                                });
                            if let Ok(ref out) = final_result {
                                let _ = proxy.send_event(Msg::Completed(i, out.path.clone()));
                            } else {
                                break;
                            }
                        }
                        if list.len() > 1
                            && let Ok(out) = &mut final_result
                        {
                            out.path = base
                        }
                        let _ = proxy.send_event(Msg::End(final_result));
                    });
                    return;
                }
                "folder" => {
                    if let Some(p) = rfd::FileDialog::new().set_parent(&window).pick_folder() {
                        send(json!({"event":"folder","path":p.to_string_lossy()}));
                        folder = Some(p);
                    }
                    return;
                }
                "pick" => {
                    let dialog = rfd::FileDialog::new().set_parent(&window);
                    let join = v["join"] == true;
                    let paths = if v["zip"] == true {
                        dialog
                            .add_filter("ZIP / Kroivo", &["zip", "json", "bin"])
                            .pick_file()
                            .map(|p| vec![p])
                    } else if join || v["tree"] == true {
                        dialog.pick_folder().map(|p| vec![p])
                    } else {
                        dialog.pick_files()
                    };
                    let Some(paths) = paths else { return };
                    (paths, Some(join), None)
                }
                _ => return,
            },
        };
        selecting = true;
        send(json!({"event":"scanning"}));
        let proxy = proxy.clone();
        std::thread::spawn(move || {
            let _ = proxy.send_event(Msg::Selected(desktop::select(paths, mode), pending));
        });
    };
    events.run(handler)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferences_cannot_enable_trashing() {
        let prefs = Preferences::parse(json!({
            "reserveGb": 5, "autoOpen": true, "verify": true, "omitScripts": true,
            "trash": true, "trashOriginal": true,
        }));
        let opts = prefs.options();
        assert_eq!(opts.reserve, 5_000_000_000);
        assert!(opts.verify && opts.omit_scripts && prefs.auto_open);
        assert!(!opts.trash_original);
        assert!(json!(prefs).get("trashOriginal").is_none());
        assert_eq!(Preferences::parse(json!({"reserveGb": 19})).reserve_gb, 0);
    }
}
