//! Spawns fake game process for Discord detection.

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

        let game_base = appdata.join("fgm").join("games").join(game_id);
        let exe_normalized = exe_name.replace('\\', "/");
        let exe_path_rel = PathBuf::from(
            exe_normalized.replace('/', &std::path::MAIN_SEPARATOR.to_string())
        );
        let game_exe_path = game_base.join(&exe_path_rel);

        if let Some(parent) = game_exe_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Cannot create dir: {e}"))?;
        }

        if game_exe_path.exists() && std::fs::copy(&helper, &game_exe_path).is_err() {
            let name = game_exe_path.file_name().and_then(|n| n.to_str()).unwrap_or("game.exe");
            kill_by_name(name);
            std::thread::sleep(Duration::from_millis(600));
        }

        std::fs::copy(&helper, &game_exe_path)
            .map_err(|e| format!("Cannot copy: {e}"))?;

        let work_dir = game_exe_path.parent()
            .ok_or("Cannot resolve game directory")?
            .to_path_buf();

        let child = Command::new(&game_exe_path)
            .arg(game_name)
            .current_dir(&work_dir)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to spawn: {e}"))?;

        Ok(Self { child, game_name: game_name.to_owned(), started_at: Instant::now(), game_exe_path })
    }

    pub fn elapsed_str(&self) -> String {
        let secs = self.started_at.elapsed().as_secs();
        let h = secs / 3600;
        let m = (secs % 3600) / 60;
        let s = secs % 60;
        if h > 0 { format!("{h}h {m:02}m {s:02}s") } else { format!("{m:02}m {s:02}s") }
    }

    pub fn is_alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    pub fn stop(mut self) { self.kill_inner(); }

    fn kill_inner(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        for _ in 0..10 {
            if std::fs::remove_file(&self.game_exe_path).is_ok() { break; }
            std::thread::sleep(Duration::from_millis(200));
        }
    }
}

impl Drop for FakeGame {
    fn drop(&mut self) { self.kill_inner(); }
}

fn kill_by_name(name: &str) {
    let _ = Command::new("taskkill")
        .args(["/F", "/IM", name])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn().and_then(|mut c| c.wait());
}
