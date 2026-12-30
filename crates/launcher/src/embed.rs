//! Embed fake_process.exe pada compile time, extract ke %APPDATA% saat runtime.

use std::path::PathBuf;

static HELPER_BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/fake_process.exe"));

pub fn helper_path() -> Result<PathBuf, String> {
    if HELPER_BYTES.len() <= 1 {
        return side_by_side();
    }
    extract(HELPER_BYTES)
}

fn extract(bytes: &[u8]) -> Result<PathBuf, String> {
    let dest = std::env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir())
        .join("fgm")
        .join("fake_process.exe");

    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Cannot create dir: {e}"))?;
    }

    let needs_write = dest
        .metadata()
        .map(|m| m.len() != bytes.len() as u64)
        .unwrap_or(true);

    if needs_write {
        std::fs::write(&dest, bytes)
            .map_err(|e| format!("Cannot extract fake_process.exe: {e}"))?;
        log::info!("Extracted fake_process.exe to {}", dest.display());
    }

    Ok(dest)
}

fn side_by_side() -> Result<PathBuf, String> {
    let mut path = std::env::current_exe()
        .map_err(|e| format!("Cannot resolve own path: {e}"))?;
    path.set_file_name("fake_process.exe");

    if path.exists() {
        return Ok(path);
    }

    Err("fake_process.exe not found. Build fake-process first.".into())
}
