// Copyright (C) 2026 DimonFalkon. GPL-3.0-only. See NOTICE for the section 7(b) attribution term.
use super::*;
use std::io::{Seek, SeekFrom};
use std::sync::Arc;
use tempfile::{NamedTempFile, tempdir_in};
use zeroize::Zeroizing;

#[derive(Default)]
pub struct Extras {
    pub password: Zeroizing<String>,
    pub recovery: bool,
    pub count: u64,
    pub remaining: Vec<(PathBuf, u64)>,
    pub pause: Arc<AtomicBool>,
    pub suspend: Arc<AtomicBool>,
    // The journal is local to this user. It never travels with the outgoing folder.
    pub journal: Option<PathBuf>,
    pub resume: Option<Pending>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Pending {
    pub source: PathBuf,
    pub dir: PathBuf,
    pub size: u64,
    pub chunk: u64,
    pub options: Options,
    pub recovery: bool,
    pub count: u64,
    pub remaining: Vec<(PathBuf, u64)>,
    pub salt: Option<[u8; 16]>,
    modified: Option<SystemTime>,
}
impl Pending {
    pub fn load(path: &Path) -> Result<Self> {
        let entry: Self = serde_json::from_reader(File::open(path)?.take(16 * 1024 * 1024))
            .map_err(|_| error("invalid"))?;
        if entry.chunk == 0
            || entry.size == 0
            || entry.count > MAX_PARTS
            || entry.count > entry.size
            || entry.remaining.iter().any(|(_, n)| *n == 0)
            || entry.size.div_ceil(entry.chunk) > MAX_PARTS
            || !entry.dir.symlink_metadata()?.is_dir()
        {
            return Err(error("invalid"));
        }
        Ok(entry)
    }
    pub fn existing(&self) -> u64 {
        (1..=self.count.max(self.size.div_ceil(self.chunk)))
            .map_while(|i| {
                self.dir
                    .join(part(i))
                    .symlink_metadata()
                    .ok()
                    .filter(|m| m.is_file())
                    .map(|m| m.len())
            })
            .fold(0, u64::saturating_add)
    }
}
pub fn job_space(
    src: &Source,
    base: &Path,
    chunk: u64,
    options: Options,
    encrypted: bool,
    recovery: bool,
    resume: Option<&Pending>,
) -> io::Result<Space> {
    let mut disk = space(src, base, chunk, options)?;
    if let Some(p) = &src.parts {
        if p.can_repair {
            disk.required = disk.required.saturating_add(p.bytes(src.size, 1))
        }
    } else if chunk > 0 {
        let count = src.size.div_ceil(chunk);
        let mut extra = count.saturating_mul(76);
        if encrypted {
            extra = extra.saturating_add(
                28u64.saturating_mul(src.size.div_ceil(BLOCK).saturating_add(count)),
            )
        }
        if recovery {
            extra = extra.saturating_add(wire_len(chunk.min(src.size), encrypted))
        }
        disk.required = disk
            .required
            .saturating_add(extra)
            .saturating_sub(resume.map_or(0, Pending::existing));
    }
    Ok(disk)
}
struct Meter<'a, F> {
    cancel: &'a AtomicBool,
    extras: &'a Extras,
    emit: F,
    started: Instant,
    last: Instant,
    stage: &'static str,
    total: u64,
    done: u64,
}
impl<F: FnMut(Report)> Meter<'_, F> {
    fn check(&mut self) -> Result<()> {
        let before = Instant::now();
        while self.extras.pause.load(Ordering::Relaxed)
            && !self.cancel.load(Ordering::Relaxed)
            && !self.extras.suspend.load(Ordering::Relaxed)
        {
            std::thread::sleep(Duration::from_millis(80))
        }
        self.started += before.elapsed();
        if self.cancel.load(Ordering::Relaxed) {
            return Err(error("cancelled"));
        }
        if self.extras.suspend.load(Ordering::Relaxed) {
            return Err(error("suspended"));
        }
        Ok(())
    }
    fn stage(&mut self, stage: &'static str, total: u64) {
        self.total = total;
        self.stage = stage;
        self.started = Instant::now();
        self.done = 0
    }
    fn add(&mut self, index: u64, n: u64) {
        self.done += n;
        if self.done == n || self.last.elapsed() >= Duration::from_millis(100) {
            self.last = Instant::now();
            (self.emit)(Report {
                done: self.done,
                index,
                seconds: self.started.elapsed().as_secs_f64(),
                stage: self.stage,
                total: self.total,
                verifying: self.stage == "verifying",
            })
        }
    }
}

pub fn run_job(
    src: &Source,
    base: &Path,
    chunk: u64,
    options: Options,
    extra: &Extras,
    cancel: &AtomicBool,
    emit: impl FnMut(Report),
) -> Result<Output> {
    if !base.is_dir() {
        return Err(error("directory"));
    }
    if src.parts.is_none() && (chunk == 0 || src.size.div_ceil(chunk) > MAX_PARTS) {
        return Err(error("tooMany"));
    }
    if src.parts.is_none()
        && extra.count > 0
        && (extra.count > MAX_PARTS
            || extra.count > src.size
            || chunk != src.size.div_ceil(extra.count))
    {
        return Err(error("badCount"));
    }
    if src.tree.is_some() && base.canonicalize()?.starts_with(src.path.canonicalize()?) {
        return Err(error("nested"));
    }
    if let Some(p) = &src.parts {
        p.check()?;
        // Catch a changed set between selection and start before creating output.
        let mut store = Store::open(&src.path)?;
        if !p.can_repair {
            for i in 1..=p.count {
                if store.len(&part(i)) != Some(p.bytes(src.size, i)) {
                    return Err(damaged(i));
                }
            }
        }
    }
    match job_space(
        src,
        base,
        chunk,
        options,
        !extra.password.is_empty(),
        extra.recovery,
        extra.resume.as_ref(),
    ) {
        Ok(d) if d.required > d.available => return Err(error("space")),
        Err(_) if options.reserve > 0 => return Err(error("spaceUnknown")),
        _ => {}
    }
    let mut meter = Meter {
        cancel,
        extras: extra,
        emit,
        started: Instant::now(),
        last: Instant::now(),
        stage: "splitting",
        total: src.size,
        done: 0,
    };
    meter.check()?;
    if let Some(p) = &src.parts {
        return join(src, base, p, &mut meter);
    }
    split(src, base, chunk, options, &mut meter)
}

fn split(
    src: &Source,
    base: &Path,
    chunk: u64,
    mut options: Options,
    meter: &mut Meter<impl FnMut(Report)>,
) -> Result<Output> {
    let extra = meter.extras;
    let encrypted = !extra.password.is_empty();
    if src.folder() || encrypted {
        options.omit_scripts = true
    }
    if src.folder() || extra.resume.is_some() {
        options.trash_original = false
    }
    let original = if src.tree.is_none() {
        Some(File::open(&src.path)?)
    } else {
        None
    };
    let before = match &original {
        Some(f) => f.metadata()?,
        None => src.path.metadata()?,
    };
    if before.modified().ok() != src.modified || (original.is_some() && before.len() != src.size) {
        return Err(error("changed"));
    }
    let mut scratch;
    let salt;
    if let Some(ref r) = extra.resume {
        if r.source != src.path
            || r.size != src.size
            || r.modified != src.modified
            || r.chunk != chunk
            || r.count != extra.count
            || r.salt.is_some() != encrypted
            || r.recovery != extra.recovery
            || r.dir.parent() != Some(base)
            || !r.dir.symlink_metadata()?.is_dir()
        {
            return Err(error("changed"));
        }
        scratch = Scratch {
            dir: r.dir.clone(),
            written: 0,
            extra: Vec::new(),
        };
        salt = r.salt;
    } else {
        salt = encrypted.then(codec::salt).transpose()?;
        scratch = Scratch::new(base, &format!("{}.parts", src.name))?;
    }
    let dir = scratch.dir.clone();
    if let Some(ticket) = &extra.journal
        && extra.resume.is_none()
    {
        let pending = Pending {
            source: src.path.clone(),
            dir: dir.clone(),
            size: src.size,
            chunk,
            options: Options {
                trash_original: false,
                ..options
            },
            recovery: extra.recovery,
            count: extra.count,
            remaining: extra.remaining.clone(),
            salt,
            modified: src.modified,
        };
        let mut file = File::create_new(ticket)?;
        file.write_all(&serde_json::to_vec(&pending).map_err(|_| error("invalid"))?)?;
        file.sync_all()?;
    }
    let _lock = if let Some(ticket) = &extra.journal {
        let lock = File::options().read(true).write(true).open(ticket)?;
        fs2::FileExt::try_lock_exclusive(&lock).map_err(|_| error("inUse"))?;
        Some(lock)
    } else {
        None
    };
    let result = (|| -> Result<()> {
        let mut p = Parts {
            chunk,
            count: extra.count.max(src.size.div_ceil(chunk)),
            balanced: extra.count > 0,
            sha: String::new(),
            hashes: vec![],
            tree: src.folder(),
            salt,
            recovery: None,
            missing: vec![],
            can_repair: false,
        };
        let cipher = Cipher::new(&extra.password, src, &p)?;
        let mut input: Box<dyn Read + '_> = match &src.tree {
            Some(tree) => Box::new(tree.input(&src.path)),
            None => Box::new(original.as_ref().unwrap()),
        };
        let mut all = Sha256::new();
        let mut stamps = Vec::new();
        let mut buf = Vec::new();
        let mut prior = Vec::new();
        for i in 1..=p.count {
            meter.check()?;
            let path = dir.join(part(i));
            let mut len = 0;
            let mut file = if extra.resume.is_some() && path.try_exists()? {
                let meta = path.symlink_metadata()?;
                if !meta.is_file() || meta.len() > p.bytes(src.size, i) {
                    return Err(error("changed"));
                }
                #[cfg(unix)]
                {
                    use std::os::unix::fs::MetadataExt;
                    if meta.nlink() != 1 {
                        return Err(error("changed"));
                    }
                }
                if same_file::is_same_file(&path, &src.path)? {
                    return Err(error("changed"));
                }
                len = meta.len();
                let f = File::options().read(true).write(true).open(&path)?;
                if fs2::FileExt::try_lock_exclusive(&f).is_err() {
                    return Err(error("inUse"));
                }
                f
            } else {
                File::create_new(&path)?
            };
            scratch.written = i;
            let mut hash = Sha256::new();
            let mut left = p.payload(src.size, i);
            while left > 0 {
                meter.check()?;
                let n = left.min(BLOCK);
                buf.resize(n as usize, 0);
                input.read_exact(&mut buf)?;
                let stored = wire_len(n, encrypted);
                if len >= stored {
                    prior.resize(stored as usize, 0);
                    file.read_exact(&mut prior)?;
                    hash.update(&prior);
                    all.update(&prior);
                    if cipher.decode(&mut prior, meter.done)? != buf.as_slice() {
                        return Err(Problem("damaged", part(i)));
                    }
                    len -= stored;
                } else {
                    if len > 0 {
                        // Discard only the incomplete trailing record of the interrupted write.
                        let pos = file.stream_position()?;
                        file.set_len(pos)?;
                        len = 0;
                    }
                    cipher.encode(&mut buf, meter.done)?;
                    file.write_all(&buf)?;
                    hash.update(&buf);
                    all.update(&buf);
                }
                left -= n;
                meter.add(i, n);
            }
            file.sync_all()?;
            drop(file);
            if options.trash_original {
                stamps.push(path.symlink_metadata()?.modified()?)
            }
            p.hashes.push(format!("{:x}", hash.finalize()));
        }
        drop(input);
        if let Some(tree) = &src.tree {
            if tree::Tree::scan(&src.path)? != **tree {
                return Err(error("changed"));
            }
        } else {
            let after = original.as_ref().unwrap().metadata()?;
            if after.len() != src.size || after.modified().ok() != src.modified {
                return Err(error("changed"));
            }
        }
        p.sha = format!("{:x}", all.finalize());
        meter.check()?;
        if extra.recovery {
            meter.stage("parity", p.total_bytes(src.size));
            let mut file = NamedTempFile::new_in(&dir)?;
            let mut store = Store::Dir(dir.clone());
            for i in 1..=p.count {
                let mut r = store.reader(&part(i))?;
                let digest = xor_into(
                    &mut r,
                    file.as_file_mut(),
                    p.bytes(src.size, i),
                    i == 1,
                    i,
                    meter,
                )?;
                if digest != p.hashes[(i - 1) as usize] {
                    return Err(Problem("damaged", part(i)));
                }
            }
            file.as_file().sync_all()?;
            file.as_file_mut().rewind()?;
            meter.stage("checkRecovery", p.bytes(src.size, 1));
            p.recovery = Some(hash_reader(
                1,
                file.as_file_mut(),
                p.bytes(src.size, 1),
                meter,
            )?);
            let path = dir.join(RECOVERY);
            if extra.resume.is_some() && path.try_exists()? {
                meter.stage("checkRecovery", p.bytes(src.size, 1));
                if store.len(RECOVERY) != Some(p.bytes(src.size, 1))
                    || hash_reader(1, store.reader(RECOVERY)?, p.bytes(src.size, 1), meter)?
                        != *p.recovery.as_ref().unwrap()
                {
                    return Err(error("changed"));
                }
            } else {
                file.persist_noclobber(path).map_err(|e| e.error)?;
                scratch.extra.push(RECOVERY);
            }
        }
        let version = if encrypted || p.tree || p.count > 90 || p.balanced {
            2
        } else {
            1
        };
        let manifest = serde_json::to_string(&json!({
            "version": version, "name":src.name, "size":src.size, "chunk":chunk,
            "count":p.count, "balanced":p.balanced, "sha256":p.sha, "hashes":p.hashes, "salt":salt,
            "folder":p.tree, "recovery":p.recovery
        }))
        .unwrap();
        let mut save = |name: &'static str, text: &str| -> Result<()> {
            let path = dir.join(name);
            if extra.resume.is_some() && path.try_exists()? {
                let md = path.symlink_metadata()?;
                if !md.is_file()
                    || md.len() != text.len() as u64
                    || fs::read(path)? != text.as_bytes()
                {
                    return Err(error("changed"));
                }
                return Ok(());
            }
            let mut f = scratch.create(name)?;
            f.write_all(text.as_bytes())?;
            f.sync_all()?;
            Ok(())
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
        save(MANIFEST, &manifest)?;
        meter.check()?;
        if options.verify || options.trash_original {
            meter.stage("verifying", src.size);
            let mut store = Store::Dir(dir.clone());
            read_parts(&mut store, src, &p, &cipher, None, &mut io::sink(), meter)?;
            for (index, stamp) in stamps.into_iter().enumerate() {
                meter.check()?;
                let i = index as u64 + 1;
                if !dir.join(part(i)).symlink_metadata().is_ok_and(|m| {
                    m.is_file()
                        && m.len() == p.bytes(src.size, i)
                        && m.modified().ok() == Some(stamp)
                }) {
                    return Err(error("verifyFailed"));
                }
            }
            if store.len(MANIFEST) != Some(manifest.len() as u64)
                || fs::read_to_string(dir.join(MANIFEST))? != manifest
            {
                return Err(error("verifyFailed"));
            }
        }
        meter.check()
    })();
    drop(_lock);
    let keep = result
        .as_ref()
        .is_err_and(|e| e.0 == "suspended" || extra.resume.is_some());
    if keep || result.is_ok() {
        scratch.dir.clear()
    }
    if !keep && let Some(path) = &extra.journal {
        let _ = fs::remove_file(path);
    }
    result?;
    let warning = if options.trash_original {
        recycle(src, original.unwrap(), meter.cancel).err()
    } else {
        None
    };
    Ok(Output {
        path: dir,
        trashed: options.trash_original && warning.is_none(),
        warning,
        repaired: None,
    })
}

fn hash_reader(
    index: u64,
    mut reader: impl Read,
    mut left: u64,
    meter: &mut Meter<impl FnMut(Report)>,
) -> Result<String> {
    let mut digest = Sha256::new();
    let mut buf = vec![0; BLOCK.min(left) as usize];
    while left > 0 {
        meter.check()?;
        let n = left.min(BLOCK) as usize;
        reader.read_exact(&mut buf[..n])?;
        digest.update(&buf[..n]);
        meter.add(index, n as u64);
        left -= n as u64;
    }
    if reader.read(&mut [0])? > 0 {
        return Err(error("invalid"));
    }
    Ok(format!("{:x}", digest.finalize()))
}

// XOR is applied to stored bytes, so recovery works before password decryption as well.
fn xor_into(
    reader: &mut impl Read,
    file: &mut File,
    mut left: u64,
    first: bool,
    index: u64,
    meter: &mut Meter<impl FnMut(Report)>,
) -> Result<String> {
    file.rewind()?;
    let mut digest = Sha256::new();
    let mut buf = vec![0; BLOCK.min(left) as usize];
    let mut other = vec![0; buf.len()];
    while left > 0 {
        meter.check()?;
        let n = left.min(BLOCK) as usize;
        let block = &mut buf[..n];
        reader.read_exact(block)?;
        digest.update(&*block);
        if !first {
            file.read_exact(&mut other[..n])?;
            file.seek(SeekFrom::Current(-(n as i64)))?;
            for (a, b) in block.iter_mut().zip(&other) {
                *a ^= *b
            }
        }
        file.write_all(block)?;
        left -= n as u64;
        meter.add(index, n as u64)
    }
    Ok(format!("{:x}", digest.finalize()))
}
fn damaged(i: u64) -> Problem {
    Problem("damaged", part(i))
}

fn read_parts(
    store: &mut Store,
    src: &Source,
    p: &Parts,
    cipher: &Cipher,
    mut recovered: Option<(u64, &mut File)>,
    output: &mut impl Write,
    meter: &mut Meter<impl FnMut(Report)>,
) -> Result<()> {
    let mut all = Sha256::new();
    let mut buf = vec![];
    for i in 1..=p.count {
        meter.check()?;
        let name = part(i);
        let mut input: Box<dyn Read + '_> = if let Some((id, file)) = &mut recovered
            && *id == i
        {
            file.rewind()?;
            Box::new(&mut **file)
        } else {
            if store.len(&name) != Some(p.bytes(src.size, i)) {
                return Err(damaged(i));
            }
            store.reader(&name)?
        };
        let mut hash = Sha256::new();
        let mut left = p.payload(src.size, i);
        while left > 0 {
            meter.check()?;
            let n = left.min(BLOCK);
            buf.resize(wire_len(n, p.salt.is_some()) as usize, 0);
            input.read_exact(&mut buf).map_err(|_| damaged(i))?;
            all.update(&buf);
            hash.update(&buf);
            let plain = cipher
                .decode(&mut buf, meter.done)
                .map_err(|e| if meter.done > 0 { damaged(i) } else { e })?;
            output.write_all(plain)?;
            left -= n;
            meter.add(i, n)
        }
        if input.read(&mut [0]).map_err(|_| damaged(i))? > 0 {
            return Err(damaged(i));
        }
        if let Some(expected) = p.hashes.get((i - 1) as usize)
            && *expected != format!("{:x}", hash.finalize())
        {
            return Err(Problem(
                if meter.stage == "verifying" {
                    "verifyFailed"
                } else {
                    "checksum"
                },
                name,
            ));
        }
    }
    meter.check()?;
    if format!("{:x}", all.finalize()) != p.sha {
        return Err(error(if meter.stage == "verifying" {
            "verifyFailed"
        } else {
            "checksum"
        }));
    }
    Ok(())
}

fn repair(
    store: &mut Store,
    src: &Source,
    p: &Parts,
    base: &Path,
    meter: &mut Meter<impl FnMut(Report)>,
) -> Result<Option<(u64, File)>> {
    if !p.can_repair {
        return Ok(None);
    }
    let mut bad = p.missing.clone();
    meter.stage("checkingParts", p.total_bytes(src.size));
    for i in 1..=p.count {
        let len = p.bytes(src.size, i);
        if !p.missing.contains(&i) {
            let digest = hash_reader(i, store.reader(&part(i))?, len, meter);
            match digest {
                Err(e) if e.0 != "io" => return Err(e),
                Ok(hash) if p.hashes.get((i - 1) as usize) == Some(&hash) => {}
                _ => bad.push(i),
            }
        } else {
            meter.add(i, len);
        }
    }
    if bad.is_empty() {
        return Ok(None);
    }
    if bad.len() > 1 {
        return Err(Problem(
            "damaged",
            bad.iter()
                .take(6)
                .map(|i| part(*i))
                .collect::<Vec<_>>()
                .join(", "),
        ));
    }
    let index = bad[0];
    meter.stage(
        "repairing",
        p.total_bytes(src.size) - p.bytes(src.size, index) + p.bytes(src.size, 1),
    );
    let mut file = tempfile::tempfile_in(base)?;
    let digest = xor_into(
        &mut store.reader(RECOVERY)?,
        &mut file,
        p.bytes(src.size, 1),
        true,
        index,
        meter,
    )?;
    if Some(digest) != p.recovery {
        return Err(Problem("damaged", RECOVERY.into()));
    }
    for i in 1..=p.count {
        if i != index {
            xor_into(
                &mut store.reader(&part(i))?,
                &mut file,
                p.bytes(src.size, i),
                false,
                i,
                meter,
            )?;
        }
    }
    file.set_len(p.bytes(src.size, index))?;
    file.rewind()?;
    meter.stage("checkRecovery", p.bytes(src.size, index));
    if hash_reader(index, &mut file, p.bytes(src.size, index), meter)?
        != p.hashes[(index - 1) as usize]
    {
        return Err(damaged(index));
    }
    Ok(Some((index, file)))
}
fn join(
    src: &Source,
    base: &Path,
    p: &Parts,
    meter: &mut Meter<impl FnMut(Report)>,
) -> Result<Output> {
    let dest = base.join(&src.name);
    if dest.try_exists()? {
        return Err(error("exists"));
    }
    let mut store = Store::open(&src.path)?;
    let cipher = Cipher::new(&meter.extras.password, src, p)?;
    let mut recovered = repair(&mut store, src, p, base, meter)?;
    let stage = tempdir_in(base)?;
    let path = stage.path().join("partial");
    meter.stage("joining", src.size);
    let recovered_file = recovered.as_mut().map(|(i, f)| (*i, f));
    if p.tree {
        let mut output = tree::Sink::new(path.clone(), src.size)?;
        read_parts(
            &mut store,
            src,
            p,
            &cipher,
            recovered_file,
            &mut output,
            meter,
        )?;
        output.finish()?;
    } else {
        let mut output = File::create_new(&path)?;
        read_parts(
            &mut store,
            src,
            p,
            &cipher,
            recovered_file,
            &mut output,
            meter,
        )?;
        output.sync_all()?;
    }
    meter.check()?;
    publish(&path, &dest)?;
    Ok(Output {
        path: dest,
        trashed: false,
        warning: None,
        repaired: recovered.map(|(i, _)| i),
    })
}
