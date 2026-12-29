// Copyright (C) 2026 DimonFalkon. GPL-3.0-only. See NOTICE for the section 7(b) attribution term.
//! The folder index is part of the authenticated payload, including empty directories.
use super::*;
use serde::{Deserialize, Serialize};
use std::io::Cursor;
const LIMIT: usize = 32 * 1024 * 1024;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
struct Entry {
    path: String,
    size: Option<u64>,
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Tree {
    entries: Vec<Entry>,
    stamps: Vec<Option<SystemTime>>,
    header: Vec<u8>,
    pub size: u64,
}

fn valid(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= 4096
        && path.split('/').count() <= 128
        && path
            .split('/')
            .all(|c| !c.is_empty() && c != "." && c != ".." && clean(c, false) == c)
}
impl Tree {
    pub fn scan(root: &Path) -> Result<Self> {
        let mut t = Self {
            entries: vec![],
            stamps: vec![],
            header: vec![],
            size: 0,
        };
        t.walk(root, "")?;
        let data = serde_json::to_vec(&t.entries).map_err(|_| error("tree"))?;
        if data.len() > LIMIT {
            return Err(error("tree"));
        }
        t.header
            .extend_from_slice(&(data.len() as u32).to_le_bytes());
        t.header.extend(data);
        t.size = t
            .size
            .checked_add(t.header.len() as u64)
            .ok_or(error("tree"))?;
        Ok(t)
    }
    fn walk(&mut self, root: &Path, rel: &str) -> Result<()> {
        let mut files = fs::read_dir(root.join(rel))?.collect::<io::Result<Vec<_>>>()?;
        files.sort_by_key(|e| e.file_name());
        let mut names = std::collections::HashSet::new();
        for f in files {
            let name = f.file_name().into_string().map_err(|_| error("tree"))?;
            let path = if rel.is_empty() {
                name.clone()
            } else {
                format!("{rel}/{name}")
            };
            let md = f.path().symlink_metadata()?;
            if !valid(&path)
                || !names.insert(name.to_lowercase())
                || !(md.is_file() || md.is_dir())
                || self.entries.len() >= 250_000
            {
                return Err(Problem("tree", path));
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if md.file_attributes() & 0x400 != 0 {
                    return Err(Problem("tree", path));
                }
            }
            let size = md.is_file().then_some(md.len());
            self.size = self
                .size
                .checked_add(size.unwrap_or(0))
                .ok_or(error("tree"))?;
            self.entries.push(Entry {
                path: path.clone(),
                size,
            });
            self.stamps.push(md.modified().ok());
            if md.is_dir() {
                self.walk(root, &path)?
            }
        }
        Ok(())
    }
    pub fn input<'a>(&'a self, root: &'a Path) -> impl Read + 'a {
        let mut head = Cursor::new(&self.header);
        let mut entries = self.entries.iter();
        let mut current: Option<io::Take<File>> = None;
        struct Stream<F>(F);
        impl<F: FnMut(&mut [u8]) -> io::Result<usize>> Read for Stream<F> {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                (self.0)(buf)
            }
        }
        Stream(move |buf: &mut [u8]| {
            let n = head.read(buf)?;
            if n > 0 || buf.is_empty() {
                return Ok(n);
            }
            loop {
                if let Some(f) = &mut current
                    && f.limit() > 0
                {
                    let n = f.read(buf)?;
                    if n == 0 {
                        return Err(io::ErrorKind::UnexpectedEof.into());
                    }
                    return Ok(n);
                }
                let Some(e) = entries.next() else {
                    return Ok(0);
                };
                if let Some(len) = e.size {
                    let path = root.join(&e.path);
                    if !path.symlink_metadata()?.is_file() {
                        return Err(io::ErrorKind::InvalidData.into());
                    }
                    current = Some(File::open(path)?.take(len))
                }
            }
        })
    }
}

// Restore only under a newly created staging directory. Never create links or overwrite entries.
pub struct Sink {
    root: PathBuf,
    total: u64,
    header: Vec<u8>,
    need: usize,
    entries: Option<std::vec::IntoIter<Entry>>,
    file: Option<(File, u64)>,
}
fn bad() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "Invalid folder data")
}
impl Sink {
    pub fn new(root: PathBuf, total: u64) -> Result<Self> {
        fs::create_dir(&root)?;
        Ok(Self {
            root,
            total,
            header: vec![],
            need: 4,
            entries: None,
            file: None,
        })
    }
    fn advance(&mut self) -> io::Result<()> {
        if let Some((f, 0)) = &self.file {
            f.sync_all()?;
            self.file = None;
        }
        while self.file.is_none() {
            let Some(e) = self.entries.as_mut().ok_or_else(bad)?.next() else {
                break;
            };
            if !valid(&e.path) {
                return Err(bad());
            }
            let path = self.root.join(e.path);
            if let Some(len) = e.size {
                let f = File::create_new(path)?;
                if len > 0 {
                    self.file = Some((f, len))
                } else {
                    f.sync_all()?
                }
            } else {
                fs::create_dir(path)?
            }
        }
        Ok(())
    }
    pub fn finish(&mut self) -> io::Result<()> {
        self.advance()?;
        if self.file.is_some() {
            return Err(bad());
        }
        Ok(())
    }
}
impl Write for Sink {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.entries.is_none() {
            let n = buf.len().min(self.need - self.header.len());
            self.header.extend_from_slice(&buf[..n]);
            if self.header.len() == self.need {
                if self.need == 4 {
                    let len = u32::from_le_bytes(self.header[..4].try_into().unwrap()) as usize;
                    if !(2..=LIMIT).contains(&len) {
                        return Err(bad());
                    }
                    self.need += len;
                } else {
                    let entries: Vec<Entry> =
                        serde_json::from_slice(&self.header[4..]).map_err(|_| bad())?;
                    if entries.len() > 250_000
                        || entries.iter().try_fold(self.need as u64, |sum, e| {
                            sum.checked_add(e.size.unwrap_or(0))
                        }) != Some(self.total)
                    {
                        return Err(bad());
                    }
                    self.entries = Some(entries.into_iter());
                    self.header.clear();
                }
            }
            return Ok(n);
        }
        self.advance()?;
        let (file, left) = self.file.as_mut().ok_or_else(bad)?;
        let n = (*left).min(buf.len() as u64) as usize;
        file.write_all(&buf[..n])?;
        *left -= n as u64;
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
