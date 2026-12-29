#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod update;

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
    Space(u64, Option<kroivo::Space>),
    End(kroivo::Result<kroivo::Output>),
    Available(update::Release),
    Downloaded(Option<Vec<u8>>),
    Installed(update::Outcome),
}

// Only non-destructive preferences may survive a change of source.
#[derive(Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct Preferences {
    reserve_gb: u8,
    verify: bool,
    omit_scripts: bool,
    auto_open: bool,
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
        if src.parts.is_some() {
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
    let (theme, bg) = appearance(dark);
    let builder = WindowBuilder::new()
        .with_title("Kroivo")
        .with_inner_size(LogicalSize::new(608., 436.))
        .with_min_inner_size(LogicalSize::new(492., 400.))
        .with_theme(Some(theme))
        .with_background_color(bg);
    #[cfg(target_os = "macos")]
    let builder = {
        use tao::platform::macos::WindowBuilderExtMacOS;
        builder
            .with_title_hidden(true)
            .with_titlebar_transparent(true)
    };
    let window = builder.build(&events).expect("Window");
    let mut english = preference("language", "en");
    let mut prefs = Preferences::parse(
        settings()
            .and_then(|d| std::fs::read(d.join("options.json")).ok())
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default(),
    );
    let html = include_str!("../ui/index.html")
        .replace("/*STYLES*/", include_str!("../ui/style.css"))
        .replace("__THEME__", if dark { "dark" } else { "light" })
        .replace("<!--LOGO-->", include_str!("../packaging/icon.svg"))
        .replace("/*APP*/", include_str!("../ui/app.js"))
        .replace("/*PREFS*/", &json!(prefs).to_string())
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
    let mut source: Option<Source> = None;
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
                        .set_description(if english {
                            "Cancel the current operation and quit?"
                        } else {
                            "Отменить операцию и выйти?"
                        })
                        .set_buttons(rfd::MessageButtons::YesNo)
                        .show();
                    if ok == rfd::MessageDialogResult::Yes {
                        exiting = true;
                        cancel.store(true, Ordering::Relaxed);
                    }
                }
                return;
            }
            Event::UserEvent(m) => m,
            _ => return,
        };
        let (path, join) = match msg {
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
            Msg::Progress(p) => {
                send(json!({"event":"progress","done":p.done,"index":p.index,
                    "seconds":p.seconds,"verifying":p.verifying}));
                return;
            }
            Msg::End(res) => {
                busy = false;
                if exiting {
                    *flow = ControlFlow::Exit;
                    return;
                }
                match res {
                    Ok(out) => {
                        send(json!({"event":"done","path":out.path.to_string_lossy(),
                            "trashed":out.trashed,"warning":out.warning.map(problem)}));
                        result = Some(out.path);
                    }
                    Err(e) => send(problem(e)),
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
                window.set_theme(Some(theme));
                window.set_background_color(Some(bg));
                save_preference("theme", if dark { "dark" } else { "light" });
                return;
            }
            Msg::Request(v) if v["cmd"] == "cancel" => {
                cancel.store(true, Ordering::Relaxed);
                return;
            }
            _ if busy => return,
            Msg::Drag(on) => {
                send(json!({"event":"drag","on":on}));
                return;
            }
            Msg::Drop(mut paths) => {
                send(json!({"event":"drag","on":false}));
                if paths.len() != 1 {
                    send(problem(Problem("single", String::new())));
                    return;
                }
                let path = paths.remove(0);
                let join = path.is_dir();
                (path, join)
            }
            Msg::Request(v) => match v["cmd"].as_str().unwrap_or_default() {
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
                    source = None;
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
                    prefs = Preferences::parse(v["prefs"].clone());
                    save_preference("options.json", &json!(prefs).to_string());
                    return;
                }
                "space" | "start" => {
                    let Some(src) = source.clone() else {
                        send(problem(Problem("chooseFile", String::new())));
                        return;
                    };
                    let base = destination(&src, &folder);
                    let chunk = v["chunk"].as_u64().unwrap_or(0);
                    let mut options = prefs.options();
                    if v["cmd"] == "space" {
                        let id = v["id"].as_u64().unwrap_or_default();
                        let proxy = proxy.clone();
                        std::thread::spawn(move || {
                            let disk = kroivo::space(&src, &base, chunk, options).ok();
                            let _ = proxy.send_event(Msg::Space(id, disk));
                        });
                        return;
                    }
                    if src.parts.is_none() && v["trash"] == true {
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
                        options.trash_original = true;
                    }
                    busy = true;
                    result = None;
                    cancel.store(false, Ordering::Relaxed);
                    let flag = cancel.clone();
                    let proxy = proxy.clone();
                    std::thread::spawn(move || {
                        let res =
                            kroivo::run_with_options(&src, &base, chunk, options, &flag, |r| {
                                let _ = proxy.send_event(Msg::Progress(r));
                            });
                        let _ = proxy.send_event(Msg::End(res));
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
                    let path = if join {
                        dialog.pick_folder()
                    } else {
                        dialog.pick_file()
                    };
                    let Some(path) = path else { return };
                    (path, join)
                }
                _ => return,
            },
        };
        match kroivo::inspect(path, join) {
            Ok(src) => {
                if source.as_ref().is_some_and(|s| s.parts.is_some() != join) {
                    folder = None
                }
                let original = if join {
                    None
                } else {
                    src.path.file_name().and_then(|s| s.to_str())
                };
                send(
                    json!({"event":"source","name":src.name,"size":src.size,"join":join,
                    "original":original,"count":src.parts.as_ref().map(|p|p.count),
                    "path":src.path.to_string_lossy(),"folder":folder.as_ref().map(|p|p.to_string_lossy())}),
                );
                source = Some(src);
                result = None;
            }
            Err(e) => send(problem(e)),
        }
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
