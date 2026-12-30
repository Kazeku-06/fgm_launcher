//! Embeds fake_process.exe at compile time and extracts it to a temp path.
//!
//! build.rs copies fake_process.exe into OUT_DIR before compilation,
//! so include_bytes! can reference it via a fixed relative path.

use std::path::PathBuf;

/// The embedded fake_process.exe bytes — baked in at compile time.
static HELPER_BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/fake_process.exe"));

/// Returns a path to a usable fake_process.exe.
///
/// Extracts embedded bytes to %TEMP%\fgm\fake_process.exe on first call,
/// then reuses the cached file.
pub fn helper_path() -> Result<PathBuf, String> {
    // If the embedded binary is the 1-byte dummy (clean build without
    // fake-process compiled yet), fall back to side-by-side lookup.
    if HELPER_BYTES.len() <= 1 {
        return side_by_side();
    }

    extract(HELPER_BYTES)
}

fn extract(bytes: &[u8]) -> Result<PathBuf, String> {
    let dest = std::env::temp_dir().join("fgm").join("fake_process.exe");

    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Cannot create temp dir: {e}"))?;
    }

    // Only write if missing or size differs.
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
        log::info!("Using side-by-side fake_process.exe at {}", path.display());
        return Ok(path);
    }

    Err(
        "fake_process.exe not found.\n\
         Build fake-process first:\n\
         cargo build --release --target x86_64-pc-windows-gnu -p fake-process\n\
         then rebuild the launcher."
            .into(),
    )
}
