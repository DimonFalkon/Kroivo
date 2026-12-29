// Copyright (C) 2026 DimonFalkon. GPL-3.0-only. See NOTICE for the section 7(b) attribution term.
use super::{Result, unpack};
use semver::Version;
use std::{ffi::CString, fs, io, os::unix::fs::PermissionsExt, path::Path, process::Command};

const EXE: &str = "Kroivo.app/Contents/MacOS/Kroivo";
const INFO: &str = "Kroivo.app/Contents/Info.plist";

fn swap(a: &Path, b: &Path) -> io::Result<()> {
    let a = CString::new(a.as_os_str().as_encoded_bytes())?;
    let b = CString::new(b.as_os_str().as_encoded_bytes())?;
    // SAFETY: both NUL-terminated paths stay alive for the synchronous call.
    if unsafe { libc::renamex_np(a.as_ptr(), b.as_ptr(), libc::RENAME_SWAP) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub(super) fn install(exe: &Path, bytes: &[u8], version: &Version) -> Result<()> {
    replace(exe, bytes, version, |app| {
        Command::new("/usr/bin/open")
            .arg("-n")
            .arg(app)
            .status()
            .is_ok_and(|s| s.success())
    })
}

fn replace(
    exe: &Path,
    bytes: &[u8],
    version: &Version,
    launch: impl FnOnce(&Path) -> bool,
) -> Result<()> {
    if !exe.ends_with(EXE) {
        return Err("Not running from Kroivo.app".into());
    }
    let app = exe.ancestors().nth(3).unwrap();
    let stage = tempfile::Builder::new()
        .prefix(".kroivo-")
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir_in(app.parent().ok_or("Missing application folder")?)?;
    let new = stage.path().join("Kroivo.app");
    unpack(
        bytes,
        stage.path(),
        &[
            EXE,
            INFO,
            "Kroivo.app/Contents/Resources/Kroivo.icns",
            "Kroivo.app/Contents/_CodeSignature/CodeResources",
        ],
    )?;
    fs::set_permissions(stage.path().join(EXE), fs::Permissions::from_mode(0o755))?;
    let info = Command::new("/usr/bin/plutil")
        .args(["-extract", "CFBundleShortVersionString", "raw"])
        .arg(stage.path().join(INFO))
        .output()?;
    if !info.status.success()
        || String::from_utf8(info.stdout)?.trim() != version.to_string()
        || !Command::new("/usr/bin/codesign")
            .args([
                "--verify",
                "--strict",
                "--all-architectures",
                "-R=identifier \"app.kroivo.desktop\"",
            ])
            .arg(&new)
            .status()?
            .success()
    {
        return Err("Unexpected Kroivo bundle".into());
    }
    swap(app, &new)?;
    if !launch(app) {
        if let Err(e) = swap(app, &new) {
            let _ = stage.keep(); // Never remove the backup if rollback failed.
            return Err(e.into());
        }
        return Err("Failed to relaunch Kroivo".into());
    }
    Ok(())
}

#[test]
#[ignore = "requires a current dist/Kroivo-macOS.zip from packaging/mac.sh"]
fn install_and_rollback() -> Result<()> {
    let path =
        std::env::var_os("KROIVO_TEST_MAC_ZIP").unwrap_or_else(|| "dist/Kroivo-macOS.zip".into());
    let bytes = fs::read(path)?;
    let version = Version::parse(env!("CARGO_PKG_VERSION"))?;
    let root = tempfile::tempdir()?;
    let exe = root.path().join(EXE);
    fs::create_dir_all(exe.parent().unwrap())?;
    fs::write(&exe, b"old")?;
    let failure = replace(&exe, &bytes, &version, |_| false).unwrap_err();
    assert_eq!(failure.to_string(), "Failed to relaunch Kroivo");
    assert_eq!(fs::read(&exe)?, b"old");
    replace(&exe, &bytes, &version, |app| {
        app.join("Contents/MacOS/Kroivo").is_file()
    })?;
    assert!(fs::metadata(exe)?.len() > 3);
    Ok(())
}
