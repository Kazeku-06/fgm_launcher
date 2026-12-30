//! Spawns fake game process.
//!
//! Path: %APPDATA%\fgm\games\<game_id>\<game.exe>
//!
//! Kalau file sedang dipakai (proses lama masih jalan), kill dulu lewat
//! taskkill sebelum copy ulang.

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
    pub fn start(game_name: &str, game_id: &str, exe_name: &str) -> Result<Self, String> {
        let helper = embed::helper_path()?;

        let appdata = std::env::var("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|_| std::env::temp_dir());

        let game_dir = appdata.join("fgm").join("games").join(game_id);
        std::fs::create_dir_all(&game_dir)
            .map_err(|e| format!("Cannot create game dir: {e}"))?;

        let binary_name = if exe_name.to_lowercase().ends_with(".exe") {
            exe_name.to_owned()
        } else {
            format!("{exe_name}.exe")
        };

        let game_exe_path = game_dir.join(&binary_name);

        // Kalau file ada dan terkunci, kill proses yang memakainya dulu
        if game_exe_path.exists() {
            if let Err(_) = std::fs::copy(&helper, &game_exe_path) {
                // File locked — kill proses dengan nama binary ini
                kill_by_name(&binary_name);
                // Tunggu sebentar lalu coba lagi
                std::thread::sleep(Duration::from_millis(500));
            }
        }

        // Copy (bisa jadi ini percobaan kedua setelah kill)
        std::fs::copy(&helper, &game_exe_path)
            .map_err(|e| format!("Cannot copy fake process: {e}"))?;

        log::info!("Spawning \"{}\" from {}", binary_name, game_exe_path.display());

        let child = Command::new(&game_exe_path)
            .arg(game_name)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to spawn \"{binary_name}\": {e}"))?;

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
        // Tunggu OS release file lock lalu hapus
        for _ in 0..10 {
            if std::fs::remove_file(&self.game_exe_path).is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        log::info!("Stopped: {}", self.game_name);
    }
}

impl Drop for FakeGame {
    fn drop(&mut self) {
        self.kill_inner();
    }
}

/// Kill semua proses dengan nama binary tertentu via taskkill.
fn kill_by_name(binary_name: &str) {
    log::info!("Killing existing process: {binary_name}");
    let _ = Command::new("taskkill")
        .args(["/F", "/IM", binary_name])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .and_then(|mut c| c.wait());
}
