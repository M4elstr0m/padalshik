use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Cursor, Read},
    path::Path,
};

const LIMIT: u64 = 200 * 1024 * 1024;

pub fn read_all(mut source: impl Read) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    (&mut source)
        .take(LIMIT)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    Ok(bytes)
}

pub fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn expected_checksum<'a>(checksums: &'a str, asset: &str) -> Option<&'a str> {
    checksums.lines().find_map(|line| {
        let (hash, name) = line.split_once(char::is_whitespace)?;
        (name.trim().trim_start_matches('*') == asset).then_some(hash)
    })
}

pub fn extract(archive: &[u8], asset: &str, binary: &str) -> Result<Vec<u8>, String> {
    let mut found = None;
    if asset.ends_with(".zip") {
        let mut zip = zip::ZipArchive::new(Cursor::new(archive)).map_err(|e| e.to_string())?;
        for index in 0..zip.len() {
            let entry = zip.by_index(index).map_err(|e| e.to_string())?;
            let name = entry.name().map_err(|e| e.to_string())?.to_string();
            if name.rsplit('/').next() == Some(binary) {
                found = Some(read_all(entry)?);
                break;
            }
        }
    } else {
        let decoder = flate2::read::GzDecoder::new(archive);
        for entry in tar::Archive::new(decoder)
            .entries()
            .map_err(|e| e.to_string())?
        {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path().map_err(|e| e.to_string())?;
            if path.file_name().is_some_and(|name| name == binary) {
                found = Some(read_all(entry)?);
                break;
            }
        }
    }
    found.ok_or_else(|| format!("{binary} is not in {asset}"))
}

pub fn replace(current: &Path, new: &[u8]) -> io::Result<()> {
    let directory = current.parent().unwrap_or(Path::new("."));
    let staged = directory.join(".padalshik.new");
    fs::write(&staged, new)?;
    let done = set_executable(&staged).and_then(|()| swap(&staged, current));
    if done.is_err() {
        let _ = fs::remove_file(&staged);
    }
    done
}

#[cfg(unix)]
fn set_executable(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
}

#[cfg(not(unix))]
fn set_executable(_: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(unix)]
fn swap(staged: &Path, current: &Path) -> io::Result<()> {
    fs::rename(staged, current)
}

#[cfg(not(unix))]
fn swap(staged: &Path, current: &Path) -> io::Result<()> {
    let old = current.with_extension("old");
    let _ = fs::remove_file(&old);
    fs::rename(current, &old)?;
    fs::rename(staged, current).inspect_err(|_| {
        let _ = fs::rename(&old, current);
    })
}

#[cfg(test)]
mod tests;
