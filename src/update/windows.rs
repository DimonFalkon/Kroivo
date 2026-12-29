// Copyright (C) 2026 DimonFalkon. GPL-3.0-only. See NOTICE for the section 7(b) attribution term.
use super::{Result, unpack};
use std::{
    io::{BufRead, BufReader},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc,
    time::Duration,
};

pub(super) fn install(exe: &Path, bytes: &[u8]) -> Result<()> {
    let dir = exe.parent().ok_or("Missing application folder")?;
    if exe.file_name().unwrap() != "Kroivo.exe" || !dir.join("WebView2Loader.dll").is_file() {
        return Err("Not running the portable package".into());
    }
    let stage = tempfile::Builder::new()
        .prefix(".kroivo-")
        .tempdir_in(dir)?;
    unpack(
        bytes,
        stage.path(),
        &[
            "Kroivo-Windows/Kroivo.exe",
            "Kroivo-Windows/WebView2Loader.dll",
        ],
    )?;

    // The running process holds both files open. Wait for the helper to acknowledge
    // that it has a handle to this process before allowing the event loop to exit.
    let shell = PathBuf::from(std::env::var_os("SystemRoot").ok_or("Missing SystemRoot")?)
        .join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    let mut helper = Command::new(shell)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            include_str!("install.ps1"),
        ])
        .env("KROIVO_PID", std::process::id().to_string())
        .env("KROIVO_STAGE", stage.path())
        .env(
            "KROIVO_ERROR",
            if crate::preference("language", "en") {
                "Update failed. Download Kroivo manually from GitHub Releases."
            } else {
                "Не удалось обновить Kroivo. Скачайте архив вручную с GitHub Releases."
            },
        )
        .current_dir(dir)
        .creation_flags(0x08000000) // CREATE_NO_WINDOW
        .stdout(Stdio::piped())
        .spawn()?;
    let pipe = helper.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut reply = String::new();
        let _ = BufReader::new(pipe).read_line(&mut reply);
        let _ = tx.send(reply.trim() == "ready");
    });
    if rx.recv_timeout(Duration::from_secs(15)) != Ok(true) {
        let _ = helper.kill();
        let _ = helper.wait();
        return Err("Could not start update helper".into());
    }
    let _ = stage.keep();
    Ok(())
}
