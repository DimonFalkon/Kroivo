// Copyright (C) 2026 DimonFalkon. GPL-3.0-only. See NOTICE for the section 7(b) attribution term.
use kroivo::{inspect, run};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};

struct Case(PathBuf);
impl Case {
    fn new() -> Self {
        static ID: AtomicUsize = AtomicUsize::new(0);
        let p = std::env::temp_dir().join(format!(
            "Kroivo тест & [1] {}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn source(&self) -> PathBuf {
        self.0.join("Видео & [1] % ! ' 🐈.mov")
    }
    fn split(&self, len: usize, chunk: u64) -> PathBuf {
        let data: Vec<_> = (0..len).map(|i| (i % 251) as u8).collect();
        fs::write(self.source(), data).unwrap();
        run(
            &inspect(self.source(), false).unwrap(),
            &self.0,
            chunk,
            &AtomicBool::new(false),
            |_| {},
        )
        .unwrap()
    }
    fn compare(&self, p: &Path) {
        assert_eq!(fs::read(self.source()).unwrap(), fs::read(p).unwrap());
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn join(dir: &Path) -> kroivo::Result<PathBuf> {
    run(
        &inspect(dir.to_owned(), true)?,
        dir,
        0,
        &AtomicBool::new(false),
        |_| {},
    )
}
#[test]
fn roundtrip() {
    for (size, chunk, count) in [
        (1, 49_000_000_000, 1),
        (24, 8, 3),
        (12_345_678, 5_000_000, 3),
    ] {
        let c = Case::new();
        let dir = c.split(size, chunk);
        let src = inspect(dir.clone(), true).unwrap();
        assert_eq!(src.parts.unwrap().count, count);
        c.compare(&join(&dir).unwrap());
        assert_eq!(join(&dir).unwrap_err().0, "exists");
    }
}
#[test]
fn damaged_or_missing() {
    let c = Case::new();
    let dir = c.split(16, 8);
    let last = dir.join("part-000002.bin");
    fs::write(&last, "corrupt!").unwrap();
    assert_eq!(join(&dir).unwrap_err().0, "checksum");
    fs::remove_file(last).unwrap();
    assert_eq!(join(&dir).unwrap_err().0, "damaged");
    assert!(!dir.join(c.source().file_name().unwrap()).exists());
    assert!(!dir.join(".kroivo-joining").exists());
}
#[test]
fn unsafe_manifest() {
    let c = Case::new();
    let dir = c.split(123, 100);
    let manifest = dir.join("kroivo.json");
    let mut m: serde_json::Value = serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
    for name in [
        "..",
        "../escape",
        "a/b",
        "C:\\bad",
        "CON.txt",
        "kroivo.json",
    ] {
        m["name"] = name.into();
        fs::write(&manifest, m.to_string()).unwrap();
        assert_eq!(join(&dir).unwrap_err().0, "invalid");
    }
}
#[test]
fn collision_cancel_and_source_change() {
    let c = Case::new();
    let a = c.split(16, 2);
    let b = c.split(16, 2);
    assert_ne!(a, b);
    let src = inspect(c.source(), false).unwrap();
    assert_eq!(
        run(&src, &c.0, 8, &AtomicBool::new(true), |_| {})
            .unwrap_err()
            .0,
        "cancelled"
    );
    fs::write(&src.path, "modified").unwrap();
    assert_eq!(
        run(&src, &c.0, 8, &AtomicBool::new(false), |_| {})
            .unwrap_err()
            .0,
        "changed"
    );
    assert_eq!(fs::read_dir(&c.0).unwrap().count(), 3);
}
#[cfg(target_os = "macos")]
#[test]
fn mac_script() {
    let c = Case::new();
    let dir = c.split(6_000_001, 3_000_000);
    let launch = || {
        std::process::Command::new(dir.join("Join-macOS.command"))
            .status()
            .unwrap()
            .success()
    };
    assert!(launch());
    let file = dir.join(c.source().file_name().unwrap());
    c.compare(&file);
    assert!(!launch());
    fs::remove_file(&file).unwrap();
    fs::write(dir.join("part-000003.bin"), [255]).unwrap();
    assert!(!launch());
    assert!(!file.exists());
}
#[test]
#[ignore = "requires PowerShell"]
fn powershell_script() {
    let c = Case::new();
    let data: Vec<_> = (0..11_234_567).map(|i| (i % 251) as u8).collect();
    fs::write(c.source(), data).unwrap();
    let src = inspect(c.source(), false).unwrap();
    let dir = kroivo::run_job(
        &src,
        &c.0,
        src.size.div_ceil(3),
        kroivo::Options::default(),
        &kroivo::Extras {
            count: 3,
            ..Default::default()
        },
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap()
    .path;
    let cmd = fs::read_to_string(dir.join("Join-Windows.cmd")).unwrap();
    let script = cmd
        .lines()
        .filter_map(|line| {
            line.strip_prefix("  \"")
                .map(|s| s.trim_end_matches(" ^").trim_end_matches('"'))
        })
        .collect::<Vec<_>>()
        .join(" ");
    let launch = || {
        std::process::Command::new("pwsh")
            .env("KROIVO_DIR", &dir)
            .args(["-NoProfile", "-Command", &script])
            .status()
            .unwrap()
            .success()
    };
    assert!(launch());
    let file = dir.join(c.source().file_name().unwrap());
    c.compare(&file);
    assert!(!launch());
    fs::remove_file(&file).unwrap();
    let last = dir.join("part-000003.bin");
    let mut bytes = fs::read(&last).unwrap();
    bytes[0] ^= 1;
    fs::write(&last, bytes).unwrap();
    assert!(!launch());
    assert!(!file.exists());
    fs::write(dir.join("part-000003.bin"), [255]).unwrap();
    assert!(!launch());
    assert!(!file.exists());
}

#[test]
fn cancel_during_copy_preserves_unrelated_files() {
    let c = Case::new();
    fs::write(c.source(), vec![1u8; 6_000_000]).unwrap();
    let source = inspect(c.source(), false).unwrap();
    let folder = c.0.join(format!("{}.parts", source.name));
    let flag = AtomicBool::new(false);
    let result = run(&source, &c.0, 5_000_000, &flag, |_| {
        fs::write(folder.join("unrelated"), b"keep").unwrap();
        flag.store(true, Ordering::Relaxed);
    });
    assert_eq!(result.unwrap_err().0, "cancelled");
    assert_eq!(fs::read(folder.join("unrelated")).unwrap(), b"keep");
    assert_eq!(fs::read_dir(folder).unwrap().count(), 1);
}

#[test]
fn large_file_metadata_uses_64_bit_sizes() {
    let c = Case::new();
    let m = serde_json::json!({"version":1,"name":"big.mov","size":120_000_000_001u64,
        "chunk":49_000_000_000u64, "count":3, "sha256":"0".repeat(64)});
    fs::write(c.0.join("kroivo.json"), m.to_string()).unwrap();
    let src = inspect(c.0.clone(), true).unwrap();
    let p = src.parts.unwrap();
    assert_eq!(src.size - (p.count - 1) * p.chunk, 22_000_000_001);
}

#[test]
fn previous_manifest_still_joins() {
    let c = Case::new();
    let folder = c.split(17, 5);
    fs::rename(folder.join("kroivo.json"), folder.join("splitly.json")).unwrap();
    c.compare(&join(&folder).unwrap());
}

#[test]
fn space_accounts_for_reserve_and_helpers_before_writing() {
    let c = Case::new();
    fs::write(c.source(), [1; 16]).unwrap();
    let src = inspect(c.source(), false).unwrap();
    let basic = kroivo::Options {
        omit_scripts: true,
        ..Default::default()
    };
    let bare = kroivo::space(&src, &c.0, 8, basic).unwrap();
    let normal = kroivo::space(&src, &c.0, 8, Default::default()).unwrap();
    assert!(normal.required > bare.required && bare.required > src.size);
    let reserved = kroivo::Options {
        reserve: 1_000_000_000,
        ..basic
    };
    assert_eq!(
        kroivo::space(&src, &c.0, 8, reserved).unwrap().required,
        bare.required + reserved.reserve
    );

    let impossible = kroivo::Options {
        reserve: u64::MAX,
        trash_original: true,
        ..basic
    };
    let flag = AtomicBool::new(false);
    let result = kroivo::run_with_options(&src, &c.0, 8, impossible, &flag, |_| panic!());
    assert_eq!(result.unwrap_err().0, "space");
    assert_eq!(fs::read_dir(&c.0).unwrap().count(), 1);
    let dir = c.split(16, 8);
    let parts = inspect(dir.clone(), true).unwrap();
    let result = kroivo::run_with_options(&parts, &dir, 0, impossible, &flag, |_| panic!());
    assert_eq!(result.unwrap_err().0, "space");
    c.compare(&join(&dir).unwrap());
}

#[test]
fn verification_without_scripts_and_join_preserve_input() {
    let c = Case::new();
    fs::write(c.source(), b"hello world").unwrap();
    let src = inspect(c.source(), false).unwrap();
    let flag = AtomicBool::new(false);
    let options = kroivo::Options {
        verify: true,
        omit_scripts: true,
        ..Default::default()
    };
    let mut phases = vec![];
    let result =
        kroivo::run_with_options(&src, &c.0, 6, options, &flag, |p| phases.push(p.verifying))
            .unwrap();
    assert_eq!(phases.first(), Some(&false));
    assert_eq!(phases.last(), Some(&true));
    assert!(!result.trashed && result.warning.is_none());
    let dir = result.path;
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 3);
    let parts = inspect(dir.clone(), true).unwrap();
    let opts = kroivo::Options {
        trash_original: true,
        ..options
    };
    let out =
        kroivo::run_with_options(&parts, &dir, 0, opts, &flag, |p| assert!(!p.verifying)).unwrap();
    assert!(!out.trashed && out.warning.is_none());
    c.compare(&out.path);
    assert!(dir.join("part-000001.bin").is_file());
    assert!(dir.join("part-000002.bin").is_file());
}

#[test]
fn trash_forces_verification_and_never_runs_on_failure() {
    for expected in ["verifyFailed", "cancelled", "damaged"] {
        let c = Case::new();
        fs::write(c.source(), b"hello world!").unwrap();
        let src = inspect(c.source(), false).unwrap();
        let dir = c.0.join(format!("{}.parts", src.name));
        let flag = AtomicBool::new(false);
        let options = kroivo::Options {
            trash_original: true,
            ..Default::default()
        };
        let result = kroivo::run_with_options(&src, &c.0, 6, options, &flag, |p| {
            if p.verifying && p.index == 1 {
                let next = dir.join("part-000002.bin");
                match expected {
                    "cancelled" => flag.store(true, Ordering::Relaxed),
                    "damaged" => fs::remove_file(next).unwrap(),
                    _ => fs::write(next, b"broken").unwrap(),
                }
            }
        });
        assert_eq!(result.unwrap_err().0, expected);
        assert_eq!(fs::read(c.source()).unwrap(), b"hello world!");
        assert!(!dir.exists());
    }
}

#[test]
fn replaced_original_is_never_trashed_even_with_matching_size_and_timestamp() {
    let c = Case::new();
    fs::write(c.source(), b"original").unwrap();
    let src = inspect(c.source(), false).unwrap();
    let options = kroivo::Options {
        trash_original: true,
        ..Default::default()
    };
    let flag = AtomicBool::new(false);
    let out = kroivo::run_with_options(&src, &c.0, 8, options, &flag, |p| {
        if p.verifying {
            let time = fs::metadata(c.source()).unwrap().modified().unwrap();
            fs::rename(c.source(), c.0.join("old")).unwrap();
            fs::write(c.source(), b"replaced").unwrap();
            fs::File::options()
                .write(true)
                .open(c.source())
                .unwrap()
                .set_modified(time)
                .unwrap();
        }
    })
    .unwrap();
    assert!(!out.trashed);
    assert_eq!(out.warning.unwrap().0, "kept");
    assert_eq!(fs::read(c.source()).unwrap(), b"replaced");
    assert_eq!(fs::read(join(&out.path).unwrap()).unwrap(), b"original");
}

#[test]
fn trash_requires_previously_verified_parts_and_manifest_to_still_exist() {
    for name in ["part-000001.bin", "kroivo.json"] {
        let c = Case::new();
        fs::write(c.source(), b"hello world!").unwrap();
        let src = inspect(c.source(), false).unwrap();
        let dir = c.0.join(format!("{}.parts", src.name));
        let flag = AtomicBool::new(false);
        let options = kroivo::Options {
            trash_original: true,
            ..Default::default()
        };
        let result = kroivo::run_with_options(&src, &c.0, 6, options, &flag, |p| {
            if p.verifying && p.index == 1 {
                fs::remove_file(dir.join(name)).unwrap();
            }
        });
        assert!(result.is_err());
        assert_eq!(fs::read(c.source()).unwrap(), b"hello world!");
        assert!(!dir.exists());
    }
}
