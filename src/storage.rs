use anyhow::{Context, Result, bail, ensure};
use serde::{Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    os::unix::fs::PermissionsExt,
    path::{Component, Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
pub const STATE: &str = ".proofloop/state/registry.json";
pub const CONFIG: &str = ".proofloop/config.toml";
pub const MANIFEST: &str = ".proofloop/state/manifest.json";
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
pub fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
pub fn safe(p: &str) -> Result<PathBuf> {
    let path = Path::new(p);
    ensure!(!p.is_empty(), "empty path");
    let mut acc = PathBuf::new();
    for c in path.components() {
        match c {
            Component::Normal(v) => acc.push(v),
            Component::CurDir => continue,
            _ => bail!("unsafe path {p}"),
        };
        match fs::symlink_metadata(&acc) {
            Ok(m) => ensure!(m.is_dir() || m.is_file(), "unsupported path {p}"),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
    }
    Ok(path.to_owned())
}
pub fn read(p: &str) -> Result<String> {
    fs::read_to_string(safe(p)?).with_context(|| format!("read {p}"))
}
pub fn write(p: &str, bytes: &[u8]) -> Result<()> {
    let path = safe(p)?;
    let dir = path
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(bytes)?;
    if let Ok(m) = fs::metadata(&path) {
        tmp.as_file().set_permissions(m.permissions())?;
    }
    tmp.as_file().sync_all()?;
    tmp.persist(&path)?;
    fs::File::open(dir)?.sync_all()?;
    Ok(())
}
pub fn load<T: DeserializeOwned>(p: &str) -> Result<T> {
    serde_json::from_str(&read(p)?).with_context(|| format!("invalid JSON in {p}"))
}
pub fn save<T: Serialize>(p: &str, v: &T) -> Result<()> {
    write(p, &serde_json::to_vec_pretty(v)?)
}
pub fn lock() -> Result<fs::File> {
    let f = fs::File::open(".")?;
    f.try_lock()
        .context("repository busy, retry after current operation")?;
    Ok(f)
}
pub fn id(s: &str) -> Result<()> {
    ensure!(
        !s.is_empty()
            && s.len() <= 64
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'),
        "invalid ID {s}"
    );
    Ok(())
}
pub fn fingerprint() -> Result<String> {
    let mut h = Sha256::new();
    let mut buf = [0u8; 65536];
    for entry in walkdir::WalkDir::new(".")
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|e| {
            !matches!(
                e.path().to_str(),
                Some("./.git" | "./target" | "./.proofloop/state" | "./.proofloop/results")
            )
        })
    {
        let e = entry?;
        if e.file_type().is_dir() {
            continue;
        }
        ensure!(
            e.file_type().is_file(),
            "unsupported fingerprint input {}",
            e.path().display()
        );
        let name = e.path().as_os_str().as_encoded_bytes();
        h.update(name.len().to_le_bytes());
        h.update(name);
        let mut f = fs::File::open(e.path())?;
        let m = f.metadata()?;
        h.update(m.permissions().mode().to_le_bytes());
        let mut content = Sha256::new();
        loop {
            let n = f.read(&mut buf)?;
            if n == 0 {
                break;
            }
            content.update(&buf[..n]);
        }
        h.update(content.finalize());
    }
    Ok(format!("{:x}", h.finalize()))
}
