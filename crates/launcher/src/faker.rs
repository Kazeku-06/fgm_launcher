//! Spawns and manages the `fake_process` child binary.
//!
//! fake_process.exe sits next to fgm-launcher.exe and accepts:
//!   fake_process.exe <window_title> <window_class>
//!
//! It creates a hidden window and runs a message loop until killed.

use std::process::{Child, Command};
use std::time::{Duration, Instant};

pub struct FakeGame {
    child: Child,
    pub game_name: String,
    #[allow(dead_code)]
    pub exe_name: String,
    pub started_at: Instant,
}

impl FakeGame {
    /// Spawn fake_process.exe with the given exe/class name.
    pub fn start(game_name: &str, exe_name: &str) -> Result<Self, String> {
        let helper = resolve_helper()?;

        // Strip .exe suffix → window class name.
        let class = strip_exe_suffix(exe_name);

        log::info!(
            "Spawning fake_process — title: \"{exe_name}\"  class: \"{class}\""
        );

        let child = Command::new(&helper)
            .arg(exe_name) // window title  (Discord matches this)
            .arg(class)    // window class  (Discord also checks this)
            // Suppress any console output from the child.
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to spawn fake_process: {e}"))?;

        Ok(Self {
            child,
            game_name: game_name.to_owned(),
            exe_name: exe_name.to_owned(),
            started_at: Instant::now(),
        })
    }

    /// How long this fake game has been "running".
    pub fn elapsed(&self) -> Duration {
        self.started_at.elapsed()
    }

    /// Formatted elapsed time — "1h 23m 45s".
    pub fn elapsed_str(&self) -> String {
        let secs = self.elapsed().as_secs();
        let h = secs / 3600;
        let m = (secs % 3600) / 60;
        let s = secs % 60;
        if h > 0 {
            format!("{h}h {m:02}m {s:02}s")
        } else {
            format!("{m:02}m {s:02}s")
        }
    }

    /// Kill the child and wait for it to exit cleanly.
    pub fn stop(mut self) {
        self.kill_inner();
    }

    fn kill_inner(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        log::info!("Stopped fake game: {}", self.game_name);
    }

    /// Returns true if the child is still alive.
    pub fn is_alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }
}

impl Drop for FakeGame {
    fn drop(&mut self) {
        self.kill_inner();
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn resolve_helper() -> Result<std::path::PathBuf, String> {
    let mut path = std::env::current_exe()
        .map_err(|e| format!("Cannot resolve own path: {e}"))?;
    path.set_file_name("fake_process.exe");

    if path.exists() {
        return Ok(path);
    }

    // During development cargo puts binaries in target/debug or target/release.
    // Both binaries end up in the same directory, so this should always work.
    Err(format!(
        "fake_process.exe not found at {}\n\
         Make sure both binaries are in the same folder.",
        path.display()
    ))
}

fn strip_exe_suffix(name: &str) -> &str {
    name.strip_suffix(".exe")
        .or_else(|| name.strip_suffix(".EXE"))
        .unwrap_or(name)
}
