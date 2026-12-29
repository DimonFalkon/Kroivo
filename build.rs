// Copyright (C) 2026 DimonFalkon. GPL-3.0-only. See NOTICE for the section 7(b) attribution term.
use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-env-changed=WINDRES");
    println!("cargo:rerun-if-changed=packaging/icon.rc");
    println!("cargo:rerun-if-changed=packaging/Kroivo.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let icon = dir.join("icon.res");
    let gnu = env::var("CARGO_CFG_TARGET_ENV").unwrap() == "gnu";
    let mut rc = if gnu {
        let tool = env::var("WINDRES").unwrap_or_else(|_| "windres".into());
        let mut cmd = Command::new(tool);
        cmd.args(["-O", "coff", "-i", "packaging/icon.rc", "-o"])
            .arg(&icon);
        cmd
    } else {
        let mut cmd = Command::new("rc.exe");
        cmd.arg("/fo").arg(&icon).arg("packaging/icon.rc");
        cmd
    };
    if rc.status().is_ok_and(|s| s.success()) {
        println!("cargo:rustc-link-arg-bin=kroivo={}", icon.display());
    } else {
        println!("cargo:warning=Resource compiler unavailable. Using the default icon.");
    }
}
