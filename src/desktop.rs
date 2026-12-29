// Copyright (C) 2026 DimonFalkon. GPL-3.0-only. See NOTICE for the section 7(b) attribution term.
use super::*;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(windows)]
fn powershell(script: &str) -> Command {
    use std::os::windows::process::CommandExt;
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let mut cmd =
        Command::new(PathBuf::from(root).join(r"System32\WindowsPowerShell\v1.0\powershell.exe"));
    cmd.args(["-NoProfile", "-NonInteractive", "-STA", "-Command", script])
        .creation_flags(0x08000000);
    cmd
}
pub fn notify(ok: bool, english: bool) {
    let text = match (ok, english) {
        (true, true) => "Transfer complete",
        (false, true) => "Transfer failed",
        (true, false) => "Обработка завершена",
        (false, false) => "Ошибка обработки",
    };
    std::thread::spawn(move || {
        #[cfg(target_os = "macos")]
        let _ = Command::new("/usr/bin/osascript")
            .args([
                "-e",
                &format!("display notification \"{text}\" with title \"Kroivo\""),
            ])
            .status();
        #[cfg(windows)]
        let _ = powershell(
            r#"Add-Type -AssemblyName System.Windows.Forms
 $n = New-Object System.Windows.Forms.NotifyIcon
 $n.Icon = [Drawing.SystemIcons]::Application
 $n.Visible = $true
 $n.ShowBalloonTip(5000, 'Kroivo', $env:KROIVO_NOTICE, [Windows.Forms.ToolTipIcon]::Info)
 Start-Sleep 6
 $n.Dispose()"#,
        )
        .env("KROIVO_NOTICE", text)
        .status();
    });
}

pub struct Awake {
    #[cfg(target_os = "macos")]
    child: Option<std::process::Child>,
}
#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetThreadExecutionState(flags: u32) -> u32;
}
impl Awake {
    pub fn start() -> Self {
        #[cfg(windows)]
        unsafe {
            SetThreadExecutionState(0x80000001);
        }
        Self {
            #[cfg(target_os = "macos")]
            child: Command::new("/usr/bin/caffeinate")
                .args(["-i", "-w", &std::process::id().to_string()])
                .spawn()
                .ok(),
        }
    }
}
impl Drop for Awake {
    fn drop(&mut self) {
        #[cfg(target_os = "macos")]
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        #[cfg(windows)]
        unsafe {
            SetThreadExecutionState(0x80000000);
        }
    }
}
pub fn profile(repo: bool) {
    let url = if repo {
        "https://github.com/DimonFalkon/Kroivo"
    } else {
        "https://github.com/DimonFalkon"
    };
    #[cfg(target_os = "macos")]
    let _ = Command::new("/usr/bin/open").arg(url).spawn();
    #[cfg(windows)]
    let _ = Command::new("explorer.exe").arg(url).spawn();
}
pub fn copy(text: &str) -> bool {
    if text.len() > 8000 {
        return false;
    }
    #[cfg(target_os = "macos")]
    {
        use std::io::Write;
        if let Ok(mut child) = Command::new("/usr/bin/pbcopy")
            .env("LC_CTYPE", "UTF-8")
            .stdin(std::process::Stdio::piped())
            .spawn()
        {
            let wrote = child
                .stdin
                .take()
                .is_some_and(|mut w| w.write_all(text.as_bytes()).is_ok());
            return child.wait().is_ok_and(|s| s.success()) && wrote;
        }
    }
    #[cfg(windows)]
    {
        return powershell("Add-Type -AssemblyName System.Windows.Forms; [Windows.Forms.Clipboard]::SetText($env:KROIVO_TEXT)").env("KROIVO_TEXT",text).status().is_ok_and(|s|s.success());
    }
    #[cfg(not(windows))]
    false
}
pub fn history() -> Vec<Value> {
    settings()
        .and_then(|d| fs::read(d.join("history.json")).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}
pub fn log(src: &Source, path: &std::path::Path) {
    let mut list = history();
    list.insert(0,json!({"name":src.name,"size":src.size,"join":src.parts.is_some(),"path":path,"time":SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()}));
    list.truncate(20);
    save_preference("history.json", &json!(list).to_string())
}

#[derive(Clone)]
pub struct Journal {
    pub ticket: PathBuf,
    pub pending: kroivo::Pending,
}
pub fn pending() -> Vec<Journal> {
    let Some(dir) = settings() else { return vec![] };
    let Ok(files) = fs::read_dir(dir) else {
        return vec![];
    };
    files
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("pending-"))
        .filter_map(|e| {
            let ticket = e.path();
            if !ticket.symlink_metadata().ok()?.is_file() {
                return None;
            }
            let pending = kroivo::Pending::load(&ticket).ok()?;
            Some(Journal { ticket, pending })
        })
        .collect()
}
pub fn ticket() -> Option<PathBuf> {
    let root = settings()?;
    fs::create_dir_all(&root).ok()?;
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_nanos();
    Some(root.join(format!("pending-{}-{nanos}.json", std::process::id())))
}
pub fn library(jobs: &[Journal]) -> Value {
    let pending=jobs.iter().map(|j|json!({"source":j.pending.source,"size":j.pending.size,"saved":j.pending.existing(),"encrypted":j.pending.salt.is_some(),"folder":j.pending.dir})).collect::<Vec<_>>();
    json!({"event":"library","history":history(),"pending":pending})
}
pub fn source(list: &[Source], folder: &Option<PathBuf>, journal: &Option<Journal>) -> Value {
    let s = &list[0];
    let p = s.parts.as_ref();
    let resume = journal.as_ref().map(|j| {
        json!({
            "chunk":j.pending.chunk, "count":j.pending.count, "recovery":j.pending.recovery,
            "encrypted":j.pending.salt.is_some(),"saved":j.pending.existing(),
            "omit":j.pending.options.omit_scripts,"verify":j.pending.options.verify
        })
    });
    let files = list
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let chunk = journal.as_ref().map(|j| {
                if i == 0 {
                    j.pending.chunk
                } else {
                    j.pending.remaining[i - 1].1
                }
            });
            json!({"name":f.name,"size":f.size,"tree":f.folder(),"chunk":chunk})
        })
        .collect::<Vec<_>>();
    let missing = p
        .map(|p| p.missing.iter().take(100).copied().collect::<Vec<_>>())
        .unwrap_or_default();
    json!({"event":"source","name":s.name,"size":s.size,"join":p.is_some(),"original":s.path.file_name().and_then(|n|n.to_str()),
 "count":p.map(|p|p.count),"path":s.path,"folder":folder,"tree":s.folder(),"zip":p.is_some()&&s.path.is_file(),
 "encrypted":s.encrypted(),"missing":missing,"canRepair":p.is_some_and(|p|p.can_repair),"hashes":p.is_some_and(|p|p.has_hashes()),
 "files":files,"resume":resume})
}

pub fn select(paths: Vec<PathBuf>, mode: Option<bool>) -> kroivo::Result<Vec<Source>> {
    if paths.is_empty() {
        return Err(Problem("chooseFile", String::new()));
    }
    let mut list: Vec<Source> = vec![];
    for path in paths {
        let s = kroivo::detect(path, mode)?;
        if !list.is_empty() && (s.parts.is_some() || list[0].parts.is_some()) {
            return Err(Problem("single", String::new()));
        }
        list.push(s)
    }
    Ok(list)
}

#[derive(Clone)]
pub struct Plan {
    pub limit: u64,
    pub count: u64,
    pub encrypted: bool,
    pub recovery: bool,
    pub resume: Option<Journal>,
    pub opts: Options,
}
impl Plan {
    pub fn chunk(&self, src: &Source, i: usize) -> u64 {
        if src.parts.is_some() {
            return 0;
        }
        if let Some(j) = &self.resume {
            return if i == 0 {
                j.pending.chunk
            } else {
                j.pending.remaining[i - 1].1
            };
        }
        if self.count > 0 {
            return src.size.div_ceil(self.count);
        }
        if self.encrypted {
            kroivo::payload_limit(self.limit)
        } else {
            self.limit
        }
    }
    pub fn space(&self, list: &[Source], base: &std::path::Path) -> Option<kroivo::Space> {
        let mut required = self.opts.reserve;
        let mut available = 0;
        for (i, src) in list.iter().enumerate() {
            let disk = kroivo::job_space(
                src,
                base,
                self.chunk(src, i),
                Options {
                    reserve: 0,
                    ..self.opts
                },
                self.encrypted,
                self.recovery,
                self.resume.as_ref().filter(|_| i == 0).map(|j| &j.pending),
            )
            .ok()?;
            available = disk.available;
            required = required.saturating_add(disk.required)
        }
        Some(kroivo::Space {
            required,
            available,
        })
    }
}
