//! Spawns and manages the fake game process.
//!
//! Discord detects games by scanning running process names.
//! Strategy:
//!   1. Extract embedded fake_process.exe to same dir as fgm-launcher.exe
//!   2. Copy it to <same_dir>\<game_exe_name>
//!   3. Spawn the copy — it appears in Task Manager with the game's name
//!   4. On stop, kill it and delete the named copy

use crate::embed;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

pub struct FakeGame {
    child: Child,
    pub game_name: String,
    pub started_at: Instant,
    game_exe_path: PathBuf,
}

impl FakeGame {
    pub fn start(game_name: &str, exe_name: &str) -> Result<Self, String> {
        // Extract/locate the base helper binary.
        let helper = embed::helper_path()?;

        // Place the game-named copy in the same directory as fgm-launcher.exe.
        // This avoids %TEMP% which AV software often blocks for new executables.
        let launch_dir = std::env::current_exe()
            .map_err(|e| format!("Cannot resolve own path: {e}"))?
            .parent()
            .ok_or("Cannot resolve launcher directory")?
            .to_path_buf();

        let name = if exe_name.to_lowercase().ends_with(".exe") {
            exe_name.to_owned()
        } else {
            format!("{exe_name}.exe")
        };

        let game_exe_path = launch_dir.join(&name);

        // Copy helper → <game>.exe
        std::fs::copy(&helper, &game_exe_path)
            .map_err(|e| format!("Cannot copy to {}: {e}", game_exe_path.display()))?;

        let class = strip_exe_suffix(exe_name);

        log::info!(
            "Spawning \"{}\" (class: \"{class}\") from {}",
            exe_name,
            game_exe_path.display()
        );

        let child = Command::new(&game_exe_path)
            .arg(exe_name) // window title
            .arg(class)    // window class
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to spawn \"{exe_name}\": {e}"))?;

        Ok(Self {
            child,
            game_name: game_name.to_owned(),
            started_at: Instant::now(),
            game_exe_path,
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
        // Retry a few times — Windows holds the file briefly after process exits.
        for _ in 0..8 {
            if std::fs::remove_file(&self.game_exe_path).is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(150));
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
