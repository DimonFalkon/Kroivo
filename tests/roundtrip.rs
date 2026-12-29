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
    let dir = c.split(11_234_567, 5_000_000);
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
