// Copyright (C) 2026 DimonFalkon. GPL-3.0-only. See NOTICE for the section 7(b) attribution term.
use super::*;
use zip::ZipArchive;

pub(crate) enum Store {
    Dir(PathBuf),
    Zip(ZipArchive<File>, String),
}
impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        if path.is_dir() {
            return Ok(Self::Dir(path.into()));
        }
        let zip = ZipArchive::new(File::open(path)?).map_err(|_| error("invalid"))?;
        let mut found = zip
            .file_names()
            .filter(|n| !n.starts_with("__MACOSX/"))
            .filter_map(|n| {
                let (prefix, name) = n.split_at(n.rfind('/').map_or(0, |i| i + 1));
                matches!(name, MANIFEST | "splitly.json").then_some(prefix.to_owned())
            });
        let prefix = found.next().ok_or(error("invalid"))?;
        if found.next().is_some() {
            return Err(error("manyZip"));
        }
        drop(found);
        Ok(Self::Zip(zip, prefix))
    }
    pub fn len(&mut self, name: &str) -> Option<u64> {
        match self {
            Self::Dir(p) => p
                .join(name)
                .symlink_metadata()
                .ok()
                .filter(|m| m.is_file())
                .map(|m| m.len()),
            Self::Zip(z, p) => {
                let item = z.by_name(&format!("{p}{name}")).ok()?;
                (item.is_file() && !item.is_symlink()).then(|| item.size())
            }
        }
    }
    pub fn reader(&mut self, name: &str) -> Result<Box<dyn Read + '_>> {
        match self {
            Self::Dir(p) => {
                let path = p.join(name);
                if !path.symlink_metadata()?.is_file() {
                    return Err(error("invalid"));
                }
                Ok(Box::new(File::open(path)?))
            }
            Self::Zip(z, p) => Ok(Box::new(
                z.by_name(&format!("{p}{name}"))
                    .map_err(|_| Problem("damaged", name.into()))?,
            )),
        }
    }
    pub fn inspect(&mut self, path: PathBuf) -> Result<Source> {
        let invalid = || error("invalid");
        let name = if self.len(MANIFEST).is_some() {
            MANIFEST
        } else {
            "splitly.json"
        };
        let len = self
            .len(name)
            .filter(|n| *n <= 80_000_000)
            .ok_or_else(invalid)?;
        let mut bytes = Vec::new();
        self.reader(name)?.take(len + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 != len {
            return Err(invalid());
        }
        let data: Value = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
        let number = |key: &str| data[key].as_u64().filter(|n| *n > 0).ok_or_else(invalid);
        let name = data["name"].as_str().ok_or_else(invalid)?;
        let size = number("size")?;
        let chunk = number("chunk")?;
        let count = number("count")?;
        let digest = |v: &Value| {
            v.as_str()
                .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
                .map(str::to_ascii_lowercase)
                .ok_or_else(invalid)
        };
        let sha = digest(&data["sha256"])?;
        let hashes = match &data["hashes"] {
            Value::Null if data["version"] == 1 => vec![],
            Value::Array(h) if h.len() as u64 == count => {
                h.iter().map(digest).collect::<Result<Vec<_>>>()?
            }
            _ => return Err(invalid()),
        };
        let recovery = (!data["recovery"].is_null())
            .then(|| digest(&data["recovery"]))
            .transpose()?;
        let tree = data["folder"] == true;
        let balanced = data["balanced"] == true;
        let salt: Option<[u8; 16]> =
            serde_json::from_value(data["salt"].clone()).map_err(|_| invalid())?;
        if (recovery.is_some() && hashes.is_empty())
            || (data["version"] != 1 && data["version"] != 2)
            || ((tree || salt.is_some()) && data["version"] != 2)
            || (name != portable(name)
                && !["splitly.json", RECOVERY]
                    .iter()
                    .any(|x| name.eq_ignore_ascii_case(x)))
            || count > MAX_PARTS
            || (balanced && (count > size || chunk != size.div_ceil(count)))
            || (!balanced && count != size.div_ceil(chunk))
            || size > i64::MAX as u64
            || chunk > i64::MAX as u64
        {
            return Err(invalid());
        }
        let mut parts = Parts {
            chunk,
            count,
            balanced,
            sha,
            hashes,
            recovery,
            tree,
            salt,
            missing: vec![],
            can_repair: false,
        };
        parts.scan(self, size);
        Ok(Source {
            path,
            name: name.into(),
            size,
            parts: Some(parts),
            tree: None,
            modified: None,
        })
    }
}
impl Parts {
    pub(crate) fn payload(&self, size: u64, index: u64) -> u64 {
        if self.balanced {
            size / self.count + u64::from(index <= size % self.count)
        } else {
            self.chunk.min(size - (index - 1) * self.chunk)
        }
    }
    pub(crate) fn total_bytes(&self, size: u64) -> u64 {
        let bigger = if self.balanced {
            size % self.count
        } else {
            self.count - 1
        };
        self.bytes(size, 1).saturating_mul(bigger).saturating_add(
            self.bytes(size, self.count)
                .saturating_mul(self.count - bigger),
        )
    }
    pub fn bytes(&self, size: u64, index: u64) -> u64 {
        wire_len(self.payload(size, index), self.salt.is_some())
    }
    fn scan(&mut self, store: &mut Store, size: u64) {
        self.missing = (1..=self.count)
            .filter(|&i| store.len(&part(i)) != Some(self.bytes(size, i)))
            .collect();
        self.can_repair =
            self.recovery.is_some() && store.len(RECOVERY) == Some(self.bytes(size, 1));
    }
    pub fn check(&self) -> Result<()> {
        if self.missing.len() > usize::from(self.can_repair) {
            return Err(Problem(
                "damaged",
                self.missing
                    .iter()
                    .take(6)
                    .map(|i| part(*i))
                    .collect::<Vec<_>>()
                    .join(", "),
            ));
        }
        Ok(())
    }
}
pub fn detect(path: PathBuf, mode: Option<bool>) -> Result<Source> {
    if mode == Some(false) {
        return inspect(path, false);
    }
    if path.is_dir() {
        let join = mode == Some(true)
            || path.join(MANIFEST).is_file()
            || path.join("splitly.json").is_file()
            || path.join("part-000001.bin").is_file();
        return inspect(path, join);
    }
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    if name == MANIFEST
        || name == "splitly.json"
        || name == RECOVERY
        || (name.starts_with("part-")
            && name.ends_with(".bin")
            && name.len() == 15
            && name.as_bytes()[5..11].iter().all(u8::is_ascii_digit))
    {
        return inspect(path.parent().ok_or(error("invalid"))?.into(), true);
    }
    if mode == Some(true) {
        return inspect(path, true);
    }
    if name.ends_with(".zip") {
        match Store::open(&path) {
            Ok(mut z) => return z.inspect(path),
            Err(e) if e.0 == "manyZip" => return Err(e),
            _ => {}
        }
    }
    inspect(path, false)
}
