//! Manages the Discord RPC session for a fake game.
//!
//! Alur:
//!   1. Connect ke Discord IPC pipe
//!   2. Handshake dengan client_id game yang dipilih
//!   3. SET_ACTIVITY → Discord tampilkan game di profile
//!   4. Stop → clear activity dan tutup koneksi

use crate::rpc::DiscordRpc;
use std::time::{Duration, Instant};

pub struct FakeGame {
    rpc: DiscordRpc,
    pub game_name: String,
    pub started_at: Instant,
}

impl FakeGame {
    /// Mulai fake presence untuk game dengan client_id dan nama yang diberikan.
    /// `client_id` adalah Discord application ID dari game — ini yang membuat
    /// Discord menampilkan nama, icon, dan art game yang benar.
    pub fn start(game_name: &str, client_id: &str, exe_name: &str) -> Result<Self, String> {
        let mut rpc = DiscordRpc::connect(client_id)?;

        rpc.set_activity(game_name, exe_name)
            .map_err(|e| format!("SET_ACTIVITY failed: {e}"))?;

        log::info!("RPC active: {} (client_id: {})", game_name, client_id);

        Ok(Self {
            rpc,
            game_name: game_name.to_owned(),
            started_at: Instant::now(),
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
        let _ = self.rpc.clear_activity();
        self.rpc.close();
        log::info!("RPC stopped: {}", self.game_name);
    }
}
