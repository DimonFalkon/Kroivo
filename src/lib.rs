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
const INSTRUCTIONS: &str = include_str!("../scripts/README.txt");

#[derive(Clone, Copy, Default)]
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
}
#[derive(Clone, Debug)]
pub struct Parts {
    pub chunk: u64,
    pub count: u64,
    sha: String,
}

fn part(i: u64) -> String {
    format!("part-{i:06}.bin")
}

// Keep names usable on both platforms, including Windows device names.
fn portable(name: &str) -> String {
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
    s.truncate(s.floor_char_boundary(240));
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
        || [MANIFEST, MAC, WIN, INFO]
            .iter()
            .any(|n| lower.eq_ignore_ascii_case(n))
        || lower.starts_with("part-") && lower.ends_with(".bin")
    {
        s.insert(0, '_');
        s.truncate(s.floor_char_boundary(240));
    }
    s
}
pub fn inspect(path: PathBuf, join: bool) -> Result<Source> {
    if !join {
        let md = path.metadata()?;
        if !md.is_file() {
            return Err(error("chooseFile"));
        }
        if md.len() == 0 {
            return Err(error("empty"));
        }
        let name = portable(
            path.file_name()
                .and_then(|s| s.to_str())
                .ok_or(error("chooseFile"))?,
        );
        return Ok(Source {
            path,
            name,
            size: md.len(),
            parts: None,
            modified: md.modified().ok(),
        });
    }
    let invalid = || error("invalid");
    let file = path.join(MANIFEST);
    // Folders created by the prototype use the same schema with an older basename.
    let file = if file.try_exists()? {
        file
    } else {
        path.join("splitly.json")
    };
    let meta = file.symlink_metadata().map_err(|_| invalid())?;
    if !meta.is_file() || meta.len() > 8192 {
        return Err(invalid());
    }
    let data: Value =
        serde_json::from_reader(File::open(file)?.take(8193)).map_err(|_| invalid())?;
    let number = |key: &str| data[key].as_u64().filter(|n| *n > 0).ok_or_else(invalid);
    let name = data["name"].as_str().ok_or_else(invalid)?;
    let size = number("size")?;
    let chunk = number("chunk")?;
    let count = number("count")?;
    let sha = data["sha256"].as_str().ok_or_else(invalid)?;
    if data["version"] != 1
        || name != portable(name)
        || count > MAX_PARTS
        || count != size.div_ceil(chunk)
        || sha.len() != 64
        || !sha.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(invalid());
    }
    Ok(Source {
        path,
        name: name.into(),
        size,
        modified: None,
        parts: Some(Parts {
            chunk,
            count,
            sha: sha.into(),
        }),
    })
}
pub struct Report {
    pub done: u64,
    pub index: u64,
    pub seconds: f64,
    pub verifying: bool,
}
struct Transfer<'a, F> {
    buf: Vec<u8>,
    digest: Sha256,
    done: u64,
    cancel: &'a AtomicBool,
    emit: F,
    started: Instant,
    last: Instant,
    verifying: bool,
}
impl<F: FnMut(Report)> Transfer<'_, F> {
    fn check(&self) -> Result<()> {
        if self.cancel.load(Ordering::Relaxed) {
            Err(error("cancelled"))
        } else {
            Ok(())
        }
    }
    fn copy(
        &mut self,
        input: &mut File,
        output: &mut impl Write,
        mut left: u64,
        index: u64,
    ) -> Result<()> {
        while left > 0 {
            self.check()?;
            let n = left.min(self.buf.len() as u64) as usize;
            let block = &mut self.buf[..n];
            input.read_exact(block)?;
            output.write_all(block)?;
            self.digest.update(&*block);
            self.done += n as u64;
            left -= n as u64;
            if self.done == n as u64 || self.last.elapsed() >= Duration::from_millis(100) {
                self.last = Instant::now();
                (self.emit)(Report {
                    done: self.done,
                    index,
                    seconds: self.started.elapsed().as_secs_f64(),
                    verifying: self.verifying,
                });
            }
        }
        Ok(())
    }

    fn read_parts(&mut self, src: &Source, output: &mut impl Write) -> Result<()> {
        let parts = src.parts.as_ref().ok_or(error("invalid"))?;
        for i in 1..=parts.count {
            self.check()?;
            let file = src.path.join(part(i));
            let size = parts.chunk.min(src.size - self.done);
            if !file
                .symlink_metadata()
                .is_ok_and(|md| md.is_file() && md.len() == size)
            {
                return Err(Problem("damaged", part(i)));
            }
            self.copy(&mut File::open(file)?, output, size, i)?;
        }
        self.check()?;
        if format!("{:x}", self.digest.finalize_reset()) != parts.sha {
            return Err(error(if self.verifying {
                "verifyFailed"
            } else {
                "checksum"
            }));
        }
        Ok(())
    }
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
    if !base.is_dir() {
        return Err(error("directory"));
    }
    match space(src, base, chunk, options) {
        Ok(disk) if disk.available < disk.required => return Err(error("space")),
        Err(_) if options.reserve > 0 => return Err(error("spaceUnknown")),
        _ => {}
    }
    let mut io = Transfer {
        buf: vec![0; 4 * 1024 * 1024],
        digest: Sha256::new(),
        done: 0,
        cancel,
        emit,
        started: Instant::now(),
        last: Instant::now(),
        verifying: false,
    };
    io.check()?;
    if src.parts.is_some() {
        let dest = base.join(&src.name);
        if dest.try_exists()? {
            return Err(error("exists"));
        }
        let mut scratch = Scratch::new(base, &format!(".kroivo-joining-{}", std::process::id()))?;
        let temp = scratch.dir.join("partial");
        let mut output = scratch.create("partial")?;
        io.read_parts(src, &mut output)?;
        output.sync_all()?;
        drop(output);
        if cancel.load(Ordering::Relaxed) {
            return Err(error("cancelled"));
        }
        publish(&temp, &dest)?;
        return Ok(Output {
            path: dest,
            trashed: false,
            warning: None,
        });
    }

    if chunk == 0 || src.size.div_ceil(chunk) > MAX_PARTS {
        return Err(error("tooMany"));
    }
    let count = src.size.div_ceil(chunk);
    let mut input = File::open(&src.path)?;
    let before = input.metadata()?;
    if before.len() != src.size || !before.is_file() || before.modified().ok() != src.modified {
        return Err(error("changed"));
    }
    let mut scratch = Scratch::new(base, &format!("{}.parts", src.name))?;
    let dir = scratch.dir.clone();
    let mut stamps = Vec::new();
    for i in 1..=count {
        io.check()?;
        let mut out = File::create_new(dir.join(part(i)))?;
        scratch.written = i;
        io.copy(&mut input, &mut out, chunk.min(src.size - io.done), i)?;
        out.sync_all()?;
        if options.trash_original {
            drop(out);
            stamps.push(dir.join(part(i)).symlink_metadata()?.modified()?);
        }
    }
    let after = input.metadata()?;
    if after.len() != src.size || before.modified().ok() != after.modified().ok() {
        return Err(error("changed"));
    }
    io.check()?;
    let sha = format!("{:x}", io.digest.finalize_reset());
    let data = json!({"version":1,"name":src.name,"size":src.size,"chunk":chunk,
        "count":count,"sha256":sha});
    let mut save = |name: &'static str, text: &str| -> io::Result<()> {
        let mut file = scratch.create(name)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()
    };
    if !options.omit_scripts {
        save(MAC, MAC_SCRIPT)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(dir.join(MAC), fs::Permissions::from_mode(0o755))?;
        }
        save(WIN, &windows_script())?;
        save(INFO, INSTRUCTIONS)?;
    }
    let manifest = serde_json::to_string_pretty(&data).unwrap();
    save(MANIFEST, &manifest)?;
    io.check()?;
    if options.verify || options.trash_original {
        io.verifying = true;
        io.done = 0;
        io.started = Instant::now();
        // Compare with the digest computed from the input, never a substituted manifest.
        let written = Source {
            path: dir.clone(),
            name: src.name.clone(),
            size: src.size,
            parts: Some(Parts { chunk, count, sha }),
            modified: None,
        };
        io.read_parts(&written, &mut io::sink())?;
        // A part already read might have been removed or edited while later
        // parts were being verified. Recheck before releasing the original.
        for (index, stamp) in stamps.into_iter().enumerate() {
            io.check()?;
            let file = dir.join(part(index as u64 + 1));
            let size = chunk.min(src.size - index as u64 * chunk);
            if !file.symlink_metadata().is_ok_and(|md| {
                md.is_file() && md.len() == size && md.modified().ok() == Some(stamp)
            }) {
                return Err(error("verifyFailed"));
            }
        }
        let file = dir.join(MANIFEST);
        let md = file.symlink_metadata()?;
        if !md.is_file()
            || md.len() != manifest.len() as u64
            || fs::read_to_string(file)? != manifest
        {
            return Err(error("verifyFailed"));
        }
    }
    io.check()?;
    // Commit the verified copy before attempting any action on the original.
    let path = std::mem::take(&mut scratch.dir);
    let warning = if options.trash_original {
        recycle(src, input, cancel).err()
    } else {
        None
    };
    Ok(Output {
        path,
        trashed: options.trash_original && warning.is_none(),
        warning,
    })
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
    fs::hard_link(from, to)
}
