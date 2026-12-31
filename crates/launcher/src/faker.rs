//! Spawns fake game process.
//!
//! Discord mendeteksi game dengan cara:
//! 1. Scan semua running processes setiap ~15 detik
//! 2. Ambil full path tiap process
//! 3. Match suffix path dengan database:
//!    - "game.exe"           → match last segment
//!    - "subdir/game.exe"    → match last two segments
//!
//! Jadi binary kita HARUS berada di path yang suffix-nya cocok dengan
//! entry di Discord database. Contoh:
//!   database entry: "apex/r5apex.exe"
//!   kita taruh di:  %APPDATA%\fgm\games\<id>\apex\r5apex.exe  ✓
//!
//! Memory note: window dibuat HIDDEN — Discord tidak butuh visible window
//! untuk deteksi, yang penting adalah process name + path.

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
    /// `exe_name` bisa berupa "game.exe" atau "subdir/game.exe" — keduanya ditangani.
    pub fn start(game_name: &str, game_id: &str, exe_name: &str) -> Result<Self, String> {
        let helper = embed::helper_path()?;

        let appdata = std::env::var("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|_| std::env::temp_dir());

        // Base dir untuk game ini
        let game_base = appdata.join("fgm").join("games").join(game_id);

        // exe_name bisa punya subfolder, misal "apex/r5apex.exe"
        // Normalize separator
        let exe_normalized = exe_name.replace('\\', "/");
        let exe_path_rel = PathBuf::from(exe_normalized.replace('/', &std::path::MAIN_SEPARATOR.to_string()));

        // Full path = base + relative path dari database
        let game_exe_path = game_base.join(&exe_path_rel);

        // Buat semua direktori yang dibutuhkan
        if let Some(parent) = game_exe_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Cannot create game dir: {e}"))?;
        }

        // Kalau file terkunci, kill proses lama dulu
        if game_exe_path.exists() {
            if std::fs::copy(&helper, &game_exe_path).is_err() {
                let binary_name = game_exe_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("game.exe");
                kill_by_name(binary_name);
                std::thread::sleep(Duration::from_millis(600));
            }
        }

        // Copy helper ke path yang benar
        std::fs::copy(&helper, &game_exe_path)
            .map_err(|e| format!("Cannot copy fake process to {}: {e}", game_exe_path.display()))?;

        log::info!(
            "Spawning fake process at \"{}\"",
            game_exe_path.display()
        );

        // Pass game_name sebagai arg — fake_process pakai ini untuk window title
        // Window dibuat HIDDEN jadi tidak muncul di taskbar dan tidak makan memory render
        let child = Command::new(&game_exe_path)
            .arg(game_name)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|e| {
                format!(
                    "Failed to spawn fake process \"{}\": {e}",
                    game_exe_path.display()
                )
            })?;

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

fn kill_by_name(binary_name: &str) {
    log::info!("Killing existing process: {binary_name}");
    let _ = Command::new("taskkill")
        .args(["/F", "/IM", binary_name])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .and_then(|mut c| c.wait());
}
