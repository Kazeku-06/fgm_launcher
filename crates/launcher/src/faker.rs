//! Spawns and manages the fake game process.
//!
//! Discord detects games by scanning running process names.
//! Strategy:
//!   1. Extract embedded fake_process.exe to %TEMP%\fgm\fake_process.exe
//!   2. Copy it to %TEMP%\fgm\<game_exe_name>
//!   3. Spawn the copy — it appears in Task Manager with the game's name
//!   4. On stop, kill it and delete the temp copy

use crate::embed;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

pub struct FakeGame {
    child: Child,
    pub game_name: String,
    pub started_at: Instant,
    temp_path: PathBuf,
}

impl FakeGame {
    pub fn start(game_name: &str, exe_name: &str) -> Result<Self, String> {
        // Get the base helper (extracted from embedded bytes or side-by-side).
        let helper = embed::helper_path()?;

        // Build the per-game temp path: %TEMP%\fgm\<exe_name>
        let name = if exe_name.to_lowercase().ends_with(".exe") {
            exe_name.to_owned()
        } else {
            format!("{exe_name}.exe")
        };

        let temp_path = std::env::temp_dir().join("fgm").join(&name);

        if let Some(parent) = temp_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Cannot create temp dir: {e}"))?;
        }

        // Copy helper → game-named temp binary.
        std::fs::copy(&helper, &temp_path)
            .map_err(|e| format!("Cannot create game process copy: {e}"))?;

        let class = strip_exe_suffix(exe_name);

        log::info!(
            "Spawning \"{}\" (class: \"{class}\") from {}",
            exe_name,
            temp_path.display()
        );

        let child = Command::new(&temp_path)
            .arg(exe_name) // window title
            .arg(class)    // window class
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to spawn process: {e}"))?;

        Ok(Self {
            child,
            game_name: game_name.to_owned(),
            started_at: Instant::now(),
            temp_path,
        })
    }

    pub fn elapsed(&self) -> Duration {
        self.started_at.elapsed()
    }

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

    pub fn stop(mut self) {
        self.kill_inner();
    }

    pub fn is_alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    fn kill_inner(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        // Retry delete a few times — Windows holds the file briefly after exit.
        for _ in 0..5 {
            if std::fs::remove_file(&self.temp_path).is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        log::info!("Stopped: {}", self.game_name);
    }
}

impl Drop for FakeGame {
    fn drop(&mut self) {
        self.kill_inner();
    }
}

fn strip_exe_suffix(name: &str) -> &str {
    name.strip_suffix(".exe")
        .or_else(|| name.strip_suffix(".EXE"))
        .unwrap_or(name)
}
