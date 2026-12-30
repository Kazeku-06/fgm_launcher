//! Spawns and kills the `fake_process` child binary.

use std::process::{Child, Command};

pub struct FakeGame {
    child: Child,
    pub game_name: String,
}

impl FakeGame {
    /// Spawns `fake_process.exe` next to the launcher binary.
    /// `exe_name` — e.g. `"RocketLeague.exe"` — becomes both the window
    /// title and class name that Discord scans for.
    pub fn start(game_name: &str, exe_name: &str) -> Result<Self, String> {
        // Resolve fake_process.exe relative to our own executable.
        let mut helper = std::env::current_exe()
            .map_err(|e| format!("Cannot find own path: {e}"))?;
        helper.set_file_name("fake_process.exe");

        if !helper.exists() {
            return Err(format!(
                "fake_process.exe not found at {}",
                helper.display()
            ));
        }

        // Strip .exe suffix for the window class — some games register
        // their class without the extension.
        let class = exe_name
            .strip_suffix(".exe")
            .or_else(|| exe_name.strip_suffix(".EXE"))
            .unwrap_or(exe_name);

        let child = Command::new(&helper)
            .arg(exe_name)   // window title  = full exe name
            .arg(class)      // window class  = name without .exe
            .spawn()
            .map_err(|e| format!("Failed to spawn fake_process: {e}"))?;

        Ok(Self {
            child,
            game_name: game_name.to_owned(),
        })
    }

    /// Kills the child process cleanly.
    pub fn stop(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for FakeGame {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
