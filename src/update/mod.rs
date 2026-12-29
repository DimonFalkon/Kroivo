// Copyright (C) 2026 DimonFalkon. GPL-3.0-only. See NOTICE for the section 7(b) attribution term.
use semver::Version;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, Cursor, Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};
use tempfile::NamedTempFile;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const LATEST: &str = "https://api.github.com/repos/DimonFalkon/Kroivo/releases/latest";
const DOWNLOAD: &str = "https://github.com/DimonFalkon/Kroivo/releases/download";
const MAX_ARCHIVE: u64 = 64 * 1024 * 1024;
const ASSET: &str = if cfg!(target_os = "macos") {
    "Kroivo-macOS.zip"
} else if cfg!(all(windows, target_arch = "x86_64")) {
    "Kroivo-Windows-x64.zip"
} else {
    ""
};

#[derive(Debug)]
pub struct Release {
    pub version: Version,
    tag: String,
    size: u64,
    sha256: String,
}

pub enum Outcome {
    Restart,
    Manual(PathBuf),
    Failed,
}

fn get(url: &str, seconds: u64, limit: u64) -> Result<Vec<u8>> {
    let agent = ureq::Agent::config_builder()
        .https_only(true)
        .user_agent(concat!("Kroivo/", env!("CARGO_PKG_VERSION")))
        .timeout_global(Some(Duration::from_secs(seconds)))
        .build()
        .new_agent();
    Ok(agent
        .get(url)
        .call()?
        .body_mut()
        .with_config()
        .limit(limit)
        .read_to_vec()?)
}

pub fn check() -> Option<Release> {
    if ASSET.is_empty() {
        return None;
    }
    let data = get(LATEST, 10, 1024 * 1024).ok()?;
    parse(
        &serde_json::from_slice(&data).ok()?,
        env!("CARGO_PKG_VERSION"),
        ASSET,
    )
}

fn parse(data: &Value, current: &str, asset: &str) -> Option<Release> {
    if data["draft"] != false || data["prerelease"] != false {
        return None;
    }
    let tag = data["tag_name"].as_str()?;
    let version = Version::parse(tag.strip_prefix('v').unwrap_or(tag)).ok()?;
    if !version.pre.is_empty()
        || !version
            .cmp_precedence(&Version::parse(current).ok()?)
            .is_gt()
    {
        return None;
    }
    let file = data["assets"]
        .as_array()?
        .iter()
        .find(|f| f["name"] == asset && f["state"] == "uploaded")?;
    let size = file["size"].as_u64()?;
    let digest = file["digest"].as_str()?.strip_prefix("sha256:")?;
    if !(1..=MAX_ARCHIVE).contains(&size)
        || digest.len() != 64
        || !digest.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return None;
    }
    Some(Release {
        version,
        tag: tag.to_owned(),
        size,
        sha256: digest.to_ascii_lowercase(),
    })
}

impl Release {
    pub fn download(&self) -> Result<Vec<u8>> {
        // Pin the tag and digest together even if another release appears during download.
        let bytes = get(
            &format!("{DOWNLOAD}/{}/{ASSET}", self.tag),
            90,
            self.size + 1,
        )?;
        if !self.matches(&bytes) {
            return Err("Update size or SHA-256 mismatch".into());
        }
        Ok(bytes)
    }

    fn matches(&self, bytes: &[u8]) -> bool {
        bytes.len() as u64 == self.size && format!("{:x}", Sha256::digest(bytes)) == self.sha256
    }

    pub fn apply(&self, bytes: &[u8]) -> Outcome {
        match self.install(bytes) {
            Ok(()) => Outcome::Restart,
            Err(_) => self
                .save_zip(bytes)
                .map(Outcome::Manual)
                .unwrap_or(Outcome::Failed),
        }
    }

    fn install(&self, bytes: &[u8]) -> Result<()> {
        let exe = std::env::current_exe()?;
        #[cfg(target_os = "macos")]
        return macos::install(&exe.canonicalize()?, bytes, &self.version);
        #[cfg(windows)]
        return windows::install(&exe, bytes);
        #[cfg(not(any(windows, target_os = "macos")))]
        Err("Unsupported platform".into())
    }

    fn save_zip(&self, bytes: &[u8]) -> Result<PathBuf> {
        let dir = dirs::download_dir().ok_or("Missing Downloads folder")?;
        let mut file = NamedTempFile::new_in(&dir)?;
        file.write_all(bytes)?;
        let name = format!("{}-{}", ASSET.trim_end_matches(".zip"), self.version);
        for i in 0..100 {
            let suffix = if i == 0 {
                String::new()
            } else {
                format!(" ({i})")
            };
            let path = dir.join(format!("{name}{suffix}.zip"));
            match file.persist_noclobber(&path) {
                Ok(_) => return Ok(path),
                Err(e) if e.error.kind() == io::ErrorKind::AlreadyExists => file = e.file,
                Err(e) => return Err(e.into()),
            }
        }
        Err("No free filename".into())
    }
}

// Only materialize the known package files, never paths provided by the ZIP.
fn unpack(bytes: &[u8], dir: &Path, files: &[&str]) -> Result<()> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes))?;
    let mut remaining = 128 * 1024 * 1024;
    for name in files {
        let entry = zip.by_name(name)?;
        let len = entry.size();
        if !entry.is_file() || len == 0 || len > remaining {
            return Err("Invalid update entry".into());
        }
        remaining -= len;
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap())?;
        let mut out = File::create_new(path)?;
        if io::copy(&mut entry.take(len + 1), &mut out)? != len {
            return Err("Invalid update length".into());
        }
        out.sync_all()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const MAC: &str = "Kroivo-macOS.zip";
    const WIN: &str = "Kroivo-Windows-x64.zip";

    fn metadata() -> Value {
        json!({
            "tag_name":"v1.10.0", "prerelease":false, "draft":false,
            "assets":[
                {"name":WIN,"state":"uploaded","size":8,"digest":format!("sha256:{:x}", Sha256::digest(b"windows!"))},
                {"name":MAC,"state":"uploaded","size":3,"digest":format!("sha256:{:x}", Sha256::digest(b"mac"))}
            ]
        })
    }

    #[test]
    fn only_newer_stable_versions() {
        let mut data = metadata();
        let check = |data: &Value| parse(data, "1.9.0", MAC);
        assert!(check(&data).is_some());
        for tag in [
            "v1.9.0",
            "1.9.0+build",
            "1.8.0",
            "v2.0.0-beta.1",
            "v2.0.0/path",
        ] {
            data["tag_name"] = json!(tag);
            assert!(check(&data).is_none());
        }
        data["tag_name"] = json!("2.0.0");
        assert!(check(&data).is_some());
        for key in ["draft", "prerelease"] {
            data[key] = json!(true);
            assert!(check(&data).is_none());
            data[key] = json!(false);
        }
    }

    #[test]
    fn require_uploaded_platform_asset_and_matching_digest() {
        let mut data = metadata();
        assert!(parse(&data, "1.0.0", WIN).unwrap().matches(b"windows!"));
        let mac = parse(&data, "1.0.0", MAC).unwrap();
        assert!(mac.matches(b"mac"));
        assert!(!mac.matches(b"ma"));
        assert!(!mac.matches(b"mAc"));
        assert!(parse(&data, "1.0.0", "other.zip").is_none());
        for (key, value) in [
            ("size", json!(MAX_ARCHIVE + 1)),
            ("digest", Value::Null),
            ("state", json!("starter")),
        ] {
            data["assets"][1][key] = value;
            assert!(parse(&data, "1.0.0", MAC).is_none());
            data = metadata();
        }
    }

    #[test]
    fn unpack_only_expected_files() -> Result<()> {
        let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for name in ["../escape", "Kroivo-Windows/Kroivo.exe"] {
            archive.start_file(name, zip::write::SimpleFileOptions::default())?;
            archive.write_all(b"example")?;
        }
        let bytes = archive.finish()?.into_inner();
        let root = tempfile::tempdir()?;
        let dir = root.path().join("stage");
        let files = ["Kroivo-Windows/Kroivo.exe"];
        unpack(&bytes, &dir, &files)?;
        assert_eq!(fs::read(dir.join(files[0]))?, b"example");
        assert!(!root.path().join("escape").exists());
        assert!(unpack(&bytes, &dir, &["Kroivo-Windows/WebView2Loader.dll"]).is_err());
        assert!(unpack(&bytes, &dir, &files).is_err());
        Ok(())
    }
}
