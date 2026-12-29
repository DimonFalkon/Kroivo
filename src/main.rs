#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use kroivo::{Problem, Source};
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
    End(kroivo::Result<PathBuf>),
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
        (Theme::Dark, (8, 9, 13, 255))
    } else {
        (Theme::Light, (247, 249, 255, 255))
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
        .with_inner_size(LogicalSize::new(740., 680.))
        .with_min_inner_size(LogicalSize::new(540., 555.))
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
    let html = include_str!("../ui/index.html")
        .replace("/*STYLES*/", include_str!("../ui/style.css"))
        .replace("__THEME__", if dark { "dark" } else { "light" })
        .replace("<!--LOGO-->", include_str!("../packaging/icon.svg"))
        .replace("<!--WAVES-->", include_str!("../ui/waves.svg"))
        .replace("<!--ART-->", include_str!("../ui/art.svg"))
        .replace("/*APP*/", include_str!("../ui/app.js"))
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
                if !busy {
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
            Msg::Progress(p) => {
                send(json!({"event":"progress","done":p.done,"index":p.index,"seconds":p.seconds}));
                return;
            }
            Msg::End(res) => {
                busy = false;
                if exiting {
                    *flow = ControlFlow::Exit;
                    return;
                }
                match res {
                    Ok(path) => {
                        send(json!({"event":"done","path":path.to_string_lossy()}));
                        result = Some(path);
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
                "reset" => {
                    source = None;
                    folder = None;
                    result = None;
                    return;
                }
                "open" => {
                    if let Some(p) = &result {
                        #[cfg(target_os = "macos")]
                        let mut cmd = Command::new("/usr/bin/open");
                        #[cfg(windows)]
                        let mut cmd = Command::new("explorer.exe");
                        #[cfg(not(any(windows, target_os = "macos")))]
                        let mut cmd = Command::new("xdg-open");
                        let dir = if p.is_dir() {
                            p.as_path()
                        } else {
                            p.parent().unwrap_or(p)
                        };
                        if let Err(e) = cmd.arg(dir).spawn() {
                            send(problem(e.into()))
                        }
                    }
                    return;
                }
                "start" => {
                    let Some(src) = source.clone() else {
                        send(problem(Problem("chooseFile", String::new())));
                        return;
                    };
                    let base = folder.clone().unwrap_or_else(|| {
                        if src.parts.is_some() {
                            src.path.clone()
                        } else {
                            src.path.parent().unwrap().to_owned()
                        }
                    });
                    let chunk = v["chunk"].as_u64().unwrap_or(0);
                    busy = true;
                    result = None;
                    cancel.store(false, Ordering::Relaxed);
                    let flag = cancel.clone();
                    let proxy = proxy.clone();
                    std::thread::spawn(move || {
                        let res = kroivo::run(&src, &base, chunk, &flag, |r| {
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
