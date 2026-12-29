// Copyright (C) 2026 DimonFalkon. GPL-3.0-only. See NOTICE for the section 7(b) attribution term.
use kroivo::*;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};
use tempfile::{TempDir, tempdir};
fn fixture() -> (TempDir, Source) {
    let root = tempdir().unwrap();
    let path = root.path().join("Видео 📹.mp4");
    fs::write(
        &path,
        (0..13_070_122).map(|i| (i % 251) as u8).collect::<Vec<_>>(),
    )
    .unwrap();
    let src = inspect(path, false).unwrap();
    (root, src)
}
fn job(src: &Source, base: &Path, x: &Extras) -> Result<Output> {
    run_job(
        src,
        base,
        payload_limit(5_000_000),
        Options {
            verify: true,
            ..Default::default()
        },
        x,
        &AtomicBool::new(false),
        |_| {},
    )
}
fn encrypt() -> Extras {
    Extras {
        password: "пароль для архива".to_string().into(),
        ..Default::default()
    }
}
fn archive(dir: &Path) -> PathBuf {
    let path = dir.parent().unwrap().join("test.zip");
    let mut z = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        z.start_file(
            format!("video.parts/{}", entry.file_name().to_string_lossy()),
            zip::write::SimpleFileOptions::default(),
        )
        .unwrap();
        z.write_all(&fs::read(entry.path()).unwrap()).unwrap();
    }
    z.finish().unwrap();
    path
}
#[test]
fn encrypted_recovery_zip_and_password() {
    let (root, s) = fixture();
    let dir = job(
        &s,
        root.path(),
        &Extras {
            recovery: true,
            ..encrypt()
        },
    )
    .unwrap()
    .path;
    assert_eq!(
        fs::metadata(dir.join("part-000001.bin")).unwrap().len(),
        5_000_000
    );
    assert!(!dir.join("Join-Windows.cmd").exists());
    fs::remove_file(dir.join("part-000002.bin")).unwrap();
    let zipped = detect(archive(&dir), None).unwrap();
    assert!(zipped.encrypted());
    assert_eq!(zipped.parts.as_ref().unwrap().missing, vec![2]);
    let out = tempdir().unwrap();
    let wrong = Extras {
        password: "incorrect".to_string().into(),
        ..Default::default()
    };
    assert_eq!(job(&zipped, out.path(), &wrong).unwrap_err().0, "password");
    assert_eq!(fs::read_dir(out.path()).unwrap().count(), 0);
    let joined = job(&zipped, out.path(), &encrypt()).unwrap();
    assert_eq!(joined.repaired, Some(2));
    assert_eq!(fs::read(joined.path).unwrap(), fs::read(s.path).unwrap());
}
#[test]
fn detects_same_length_damage_and_repairs_only_one() {
    let (r, s) = fixture();
    for recovery in [true, false] {
        let dir = job(
            &s,
            r.path(),
            &Extras {
                recovery,
                ..Default::default()
            },
        )
        .unwrap()
        .path;
        let last = dir.join("part-000003.bin");
        let mut f = fs::OpenOptions::new().write(true).open(&last).unwrap();
        f.write_all(b"oops").unwrap();
        drop(f);
        let src = detect(last, None).unwrap();
        let result = job(&src, &dir, &Extras::default());
        if recovery {
            let o = result.unwrap();
            assert_eq!(o.repaired, Some(3));
            assert_eq!(fs::read(&o.path).unwrap(), fs::read(&s.path).unwrap());
            fs::remove_file(o.path).unwrap();
            fs::remove_file(dir.join("part-000001.bin")).unwrap();
            assert_eq!(
                job(
                    &detect(dir.clone(), None).unwrap(),
                    &dir,
                    &Extras::default()
                )
                .unwrap_err()
                .0,
                "damaged"
            )
        } else {
            assert_eq!(result.unwrap_err().1, "part-000003.bin")
        }
    }
}
#[test]
fn pause_reopen_and_validate_prefix() {
    let (root, src) = fixture();
    let ticket = root.path().join("pending.json");
    let mut x = Extras {
        journal: Some(ticket.clone()),
        remaining: vec![(root.path().join("next.mov"), 4_000_000)],
        ..encrypt()
    };
    let args = Options::default();
    let stop = AtomicBool::new(false);
    let first = run_job(&src, root.path(), 5_000_000, args, &x, &stop, |m| {
        if m.done > 0 {
            x.suspend.store(true, Ordering::Relaxed)
        }
    });
    assert_eq!(first.unwrap_err().0, "suspended");
    assert!(!fs::read_to_string(&ticket).unwrap().contains("пароль"));
    let state = Pending::load(&ticket).unwrap();
    assert_eq!(state.remaining[0].1, 4_000_000);
    assert!(state.existing() > 4_000_000);
    let first_part = state.dir.join("part-000001.bin");
    let start = fs::read(&first_part).unwrap();
    x.resume = Some(state);
    x.suspend.store(false, Ordering::Relaxed);
    x.password = "invalid".to_string().into();
    assert_eq!(
        run_job(&src, root.path(), 5_000_000, args, &x, &stop, |_| {})
            .unwrap_err()
            .0,
        "password"
    );
    assert!(ticket.exists());
    x.password = encrypt().password;
    let dir = run_job(&src, root.path(), 5_000_000, args, &x, &stop, |_| {})
        .unwrap()
        .path;
    assert!(!ticket.exists());
    assert!(fs::read(first_part).unwrap().starts_with(&start));
    let file = job(&inspect(dir.clone(), true).unwrap(), &dir, &encrypt()).unwrap();
    assert_eq!(fs::read(file.path).unwrap(), fs::read(src.path).unwrap())
}
#[test]
fn folder_nested_empty_and_zip() {
    let r = tempdir().unwrap();
    let original = r.path().join("Проект");
    fs::create_dir_all(original.join("x/empty")).unwrap();
    fs::write(original.join("x/abc.txt"), "Hello").unwrap();
    fs::write(original.join("zero"), "").unwrap();
    let src = detect(original.clone(), None).unwrap();
    assert!(src.folder());
    assert_eq!(job(&src, &original, &encrypt()).unwrap_err().0, "nested");
    let dir = job(&src, r.path(), &encrypt()).unwrap().path;
    let zip = detect(archive(&dir), None).unwrap();
    let output = job(&zip, &dir, &encrypt()).unwrap().path;
    assert!(output.join("x/empty").is_dir());
    assert!(output.join("zero").is_file());
    assert_eq!(
        fs::read_to_string(output.join("x/abc.txt")).unwrap(),
        "Hello"
    )
}
#[test]
fn no_write_for_missing_last_part_and_preserve_extensions() {
    let r = tempdir().unwrap();
    let long = r.path().join(format!("{}.mov", "я".repeat(120)));
    fs::write(&long, [1, 2, 3]).unwrap();
    let s = inspect(long, false).unwrap();
    assert!(s.name.ends_with(".mov"));
    let dir = run(&s, r.path(), 1, &AtomicBool::new(false), |_| {}).unwrap();
    fs::remove_file(dir.join("part-000003.bin")).unwrap();
    let src = detect(dir.join("kroivo.json"), None).unwrap();
    let error = run(&src, &dir, 0, &AtomicBool::new(false), |_| {
        panic!("copied before preflight")
    })
    .unwrap_err();
    assert_eq!(error.1, "part-000003.bin");
}
#[test]
fn legacy_no_part_hashes() {
    let (r, s) = fixture();
    let dir = job(&s, r.path(), &Extras::default()).unwrap().path;
    let m = dir.join("kroivo.json");
    let mut data: serde_json::Value = serde_json::from_slice(&fs::read(&m).unwrap()).unwrap();
    data.as_object_mut().unwrap().remove("hashes");
    fs::write(m, data.to_string()).unwrap();
    let out = job(
        &inspect(dir.clone(), true).unwrap(),
        &dir,
        &Extras::default(),
    )
    .unwrap();
    assert_eq!(fs::read(out.path).unwrap(), fs::read(s.path).unwrap());
}

// Non-divisible files also exercise the short-part recovery path.
#[test]
fn exact_piece_count_and_balanced_scripts() {
    let root = tempdir().unwrap();
    let p = root.path().join("test.bin");
    fs::write(&p, b"abcde").unwrap();
    let source = inspect(p, false).unwrap();
    let dir = run_job(
        &source,
        root.path(),
        2,
        Options::default(),
        &Extras {
            count: 4,
            recovery: true,
            ..Default::default()
        },
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap()
    .path;
    let lens = (1..=4)
        .map(|i| {
            fs::metadata(dir.join(format!("part-{i:06}.bin")))
                .unwrap()
                .len()
        })
        .collect::<Vec<_>>();
    assert_eq!(lens, [2, 1, 1, 1]);
    #[cfg(target_os = "macos")]
    {
        assert!(
            std::process::Command::new(dir.join("Join-macOS.command"))
                .status()
                .unwrap()
                .success()
        );
        assert_eq!(fs::read(dir.join("test.bin")).unwrap(), b"abcde");
        fs::remove_file(dir.join("test.bin")).unwrap();
    }
    fs::remove_file(dir.join("part-000002.bin")).unwrap();
    let joined = job(
        &inspect(dir.clone(), true).unwrap(),
        &dir,
        &Extras::default(),
    )
    .unwrap();
    assert_eq!(fs::read(joined.path).unwrap(), b"abcde")
}
#[test]
fn safety_for_incomplete_folder_and_damaged_recovery() {
    let r = tempdir().unwrap();
    let path = r.path().join("source");
    fs::create_dir(&path).unwrap();
    fs::write(path.join("file"), b"folder payload").unwrap();
    let src = inspect(path, false).unwrap();
    let dir = run_job(
        &src,
        r.path(),
        7,
        Options::default(),
        &Extras {
            recovery: true,
            ..Default::default()
        },
        &AtomicBool::new(false),
        |_| {},
    )
    .unwrap()
    .path;
    fs::remove_file(dir.join("part-000001.bin")).unwrap();
    fs::write(dir.join("recovery.bin"), b"invalid").unwrap();
    let err = job(
        &inspect(dir.clone(), true).unwrap(),
        &dir,
        &Extras::default(),
    )
    .unwrap_err();
    assert_eq!(err.1, "recovery.bin");
    assert!(!dir.join("source").exists());
}
#[test]
fn pause_really_blocks_until_resume() {
    let (r, s) = fixture();
    let x = Extras::default();
    let pause = x.pause.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    let controller = std::thread::spawn(move || {
        rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(150));
        pause.store(false, Ordering::Relaxed);
    });
    let mut started = None;
    let out = run_job(
        &s,
        r.path(),
        5_000_000,
        Options::default(),
        &x,
        &AtomicBool::new(false),
        |_| {
            if started.is_none() {
                x.pause.store(true, Ordering::Relaxed);
                started = Some(std::time::Instant::now());
                tx.send(()).unwrap()
            }
        },
    )
    .unwrap();
    assert!(!x.pause.load(Ordering::Relaxed));
    assert!(started.unwrap().elapsed().as_millis() >= 130);
    controller.join().unwrap();
    assert_eq!(
        fs::read(&s.path).unwrap(),
        fs::read(
            job(
                &inspect(out.path.clone(), true).unwrap(),
                &out.path,
                &Extras::default()
            )
            .unwrap()
            .path
        )
        .unwrap()
    );
}
