// Copyright (C) 2026 DimonFalkon. GPL-3.0-only. See NOTICE for the section 7(b) attribution term.
mod codec;
mod store;
mod transfer;
mod tree;
pub use codec::payload_limit;
use codec::*;
use serde::{Deserialize, Serialize};
use store::Store;
pub use store::detect;
pub use transfer::*;
const RECOVERY: &str = "recovery.bin";
use same_file::Handle;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant, SystemTime},
};

pub const MAX_PARTS: u64 = 999_999;
const MANIFEST: &str = "kroivo.json";
const MAC: &str = "Join-macOS.command";
const WIN: &str = "Join-Windows.cmd";
const INFO: &str = "README.txt";
const MAC_SCRIPT: &str = include_str!("../scripts/Join-macOS.command");
fn windows_script() -> String {
    include_str!("../scripts/Join-Windows.cmd")
        .replace("\r\n", "\n")
        .replace('\n', "\r\n")
}
const INSTRUCTIONS: &str = concat!(
    include_str!("../scripts/README.txt"),
    "\n",
    include_str!("../NOTICE"),
    "\n",
    include_str!("../LICENSE")
);

#[derive(Clone, Copy, Default, Serialize, Deserialize, Debug)]
pub struct Options {
    pub reserve: u64,
    pub verify: bool,
    pub trash_original: bool,
    pub omit_scripts: bool,
}

#[derive(Debug)]
pub struct Output {
    pub path: PathBuf,
    pub trashed: bool,
    pub warning: Option<Problem>,
    pub repaired: Option<u64>,
}

pub struct Space {
    pub required: u64,
    pub available: u64,
}

// Each output file occupies whole allocation units. Directory metadata and
// concurrent disk activity can still change the actual space used.
fn estimate(src: &Source, chunk: u64, options: Options, unit: u64) -> u64 {
    let allocated = |bytes: u64| bytes.div_ceil(unit).saturating_mul(unit);
    let mut total = options.reserve;
    if src.parts.is_some() || chunk == 0 {
        return total.saturating_add(allocated(src.size));
    }
    total = total
        .saturating_add(allocated(chunk).saturating_mul(src.size / chunk))
        .saturating_add(allocated(src.size % chunk))
        .saturating_add(allocated(1024)); // manifest
    if !options.omit_scripts {
        for bytes in [MAC_SCRIPT.len(), windows_script().len(), INSTRUCTIONS.len()] {
            total = total.saturating_add(allocated(bytes as u64));
        }
    }
    total
}

pub fn space(src: &Source, base: &Path, chunk: u64, options: Options) -> io::Result<Space> {
    let stats = fs2::statvfs(base)?;
    Ok(Space {
        available: stats.available_space(),
        required: estimate(src, chunk, options, stats.allocation_granularity().max(1)),
    })
}

#[derive(Debug)]
pub struct Problem(pub &'static str, pub String);
impl From<io::Error> for Problem {
    fn from(e: io::Error) -> Self {
        Self("io", e.to_string())
    }
}
pub type Result<T> = std::result::Result<T, Problem>;
fn error(code: &'static str) -> Problem {
    Problem(code, String::new())
}

#[derive(Clone, Debug)]
pub struct Source {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
    pub parts: Option<Parts>,
    modified: Option<SystemTime>,
    tree: Option<std::sync::Arc<tree::Tree>>,
}
#[derive(Clone, Debug)]
pub struct Parts {
    pub chunk: u64,
    pub count: u64,
    pub balanced: bool,
    sha: String,
    hashes: Vec<String>,
    recovery: Option<String>,
    pub tree: bool,
    pub salt: Option<[u8; 16]>,
    pub missing: Vec<u64>,
    pub can_repair: bool,
}

fn part(i: u64) -> String {
    format!("part-{i:06}.bin")
}

// Keep names usable on both platforms, including Windows device names.
fn portable(name: &str) -> String {
    clean(name, true)
}
fn shorten(s: &mut String) {
    if s.len() <= 240 {
        return;
    }
    let suffix = s
        .rsplit_once('.')
        .filter(|(stem, ext)| !stem.is_empty() && !ext.is_empty() && ext.len() < 100)
        .map(|(_, e)| format!(".{e}"))
        .unwrap_or_default();
    s.truncate(s.floor_char_boundary(240 - suffix.len()));
    s.push_str(&suffix)
}
fn clean(name: &str, reserve: bool) -> String {
    let mut s: String = name
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    shorten(&mut s);
    s.truncate(s.trim_end_matches(['.', ' ']).len());
    if s.is_empty() {
        return "file".into();
    }
    let lower = s.to_ascii_lowercase();
    let stem = lower.split('.').next().unwrap().trim_end();
    if matches!(stem, "con" | "prn" | "aux" | "nul" | "conin$" | "conout$")
        || (["com", "lpt"].iter().any(|p| {
            stem.strip_prefix(p)
                .is_some_and(|x| x.chars().count() == 1 && "0123456789¹²³".contains(x))
        }))
        || reserve
            && [MANIFEST, MAC, WIN, INFO, RECOVERY, "splitly.json"]
                .iter()
                .any(|n| lower.eq_ignore_ascii_case(n))
        || reserve && lower.starts_with("part-") && lower.ends_with(".bin")
    {
        s.insert(0, '_');
        shorten(&mut s);
    }
    s
}
pub fn inspect(path: PathBuf, join: bool) -> Result<Source> {
    if !join {
        let md = path.metadata()?;
        if !(md.is_file() || md.is_dir()) {
            return Err(error("chooseFile"));
        }
        if md.is_file() && md.len() == 0 {
            return Err(error("empty"));
        }
        let name = portable(
            path.file_name()
                .and_then(|s| s.to_str())
                .ok_or(error("chooseFile"))?,
        );
        let tree = if md.is_dir() {
            Some(std::sync::Arc::new(tree::Tree::scan(&path)?))
        } else {
            None
        };
        return Ok(Source {
            path,
            name,
            size: tree.as_ref().map_or(md.len(), |t| t.size),
            tree,
            parts: None,
            modified: md.modified().ok(),
        });
    }
    Store::open(&path)?.inspect(path)
}
impl Source {
    pub fn folder(&self) -> bool {
        self.tree.is_some() || self.parts.as_ref().is_some_and(|p| p.tree)
    }
    pub fn encrypted(&self) -> bool {
        self.parts.as_ref().is_some_and(|p| p.salt.is_some())
    }
}
pub struct Report {
    pub total: u64,
    pub done: u64,
    pub index: u64,
    pub seconds: f64,
    pub verifying: bool,
    pub stage: &'static str,
}
// Only ever clean up a new directory created by this invocation.
struct Scratch {
    dir: PathBuf,
    written: u64,
    extra: Vec<&'static str>,
}
impl Scratch {
    fn new(base: &Path, stem: &str) -> Result<Self> {
        for i in 1..=9999 {
            let path = base.join(if i == 1 {
                stem.into()
            } else {
                format!("{stem} ({i})")
            });
            match fs::create_dir(&path) {
                Ok(()) => {
                    return Ok(Self {
                        dir: path,
                        written: 0,
                        extra: Vec::new(),
                    });
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            }
        }
        Err(error("exists"))
    }
    fn create(&mut self, name: &'static str) -> io::Result<File> {
        let file = File::create_new(self.dir.join(name))?;
        self.extra.push(name);
        Ok(file)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        if self.dir.as_os_str().is_empty() {
            return;
        }
        for i in 1..=self.written {
            let _ = fs::remove_file(self.dir.join(part(i)));
        }
        for name in &self.extra {
            let _ = fs::remove_file(self.dir.join(name));
        }
        let _ = fs::remove_dir(&self.dir);
    }
}

pub fn run(
    src: &Source,
    base: &Path,
    chunk: u64,
    cancel: &AtomicBool,
    emit: impl FnMut(Report),
) -> Result<PathBuf> {
    run_with_options(src, base, chunk, Options::default(), cancel, emit).map(|out| out.path)
}

pub fn run_with_options(
    src: &Source,
    base: &Path,
    chunk: u64,
    options: Options,
    cancel: &AtomicBool,
    emit: impl FnMut(Report),
) -> Result<Output> {
    run_job(src, base, chunk, options, &Extras::default(), cancel, emit)
}
fn recycle(src: &Source, input: File, cancel: &AtomicBool) -> Result<()> {
    let current = src.path.symlink_metadata()?;
    if !current.is_file()
        || current.len() != src.size
        || Some(current.modified()?) != src.modified
        || Handle::from_file(input)? != Handle::from_path(&src.path)?
        || cancel.load(Ordering::Relaxed)
    {
        return Err(error("kept"));
    }
    #[cfg(target_os = "macos")]
    let result = {
        use trash::macos::{DeleteMethod, TrashContextExtMacos};
        let mut context = trash::TrashContext::default();
        context.set_delete_method(DeleteMethod::NsFileManager);
        context.delete(&src.path)
    };
    #[cfg(not(target_os = "macos"))]
    let result = trash::delete(&src.path);
    result.map_err(|e| Problem("trashFailed", e.to_string()))
}

// Atomic publication without replacing a file created while we were working.
#[cfg(target_os = "macos")]
fn publish(from: &Path, to: &Path) -> io::Result<()> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    unsafe extern "C" {
        fn renamex_np(from: *const i8, to: *const i8, flags: u32) -> i32;
    }
    let a = CString::new(from.as_os_str().as_bytes())?;
    let b = CString::new(to.as_os_str().as_bytes())?;
    // Both NUL-terminated strings live for the call. RENAME_EXCL = 0x4.
    if unsafe { renamex_np(a.as_ptr(), b.as_ptr(), 4) } == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}
#[cfg(windows)]
fn publish(from: &Path, to: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileW(from: *const u16, to: *const u16) -> i32;
    }
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    let (a, b) = (wide(from), wide(to));
    // Both paths are native, NUL-terminated buffers kept alive across MoveFileW.
    if unsafe { MoveFileW(a.as_ptr(), b.as_ptr()) } != 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}
#[cfg(not(any(windows, target_os = "macos")))]
fn publish(from: &Path, to: &Path) -> io::Result<()> {
    if from.is_dir() {
        fs::rename(from, to)
    } else {
        fs::hard_link(from, to)
    }
}

impl Parts {
    pub fn has_hashes(&self) -> bool {
        !self.hashes.is_empty()
    }
}
