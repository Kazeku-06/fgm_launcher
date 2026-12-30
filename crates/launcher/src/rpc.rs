//! Discord IPC Rich Presence client.
//!
//! Discord membuka named pipe di:
//!   \\.\pipe\discord-ipc-0  (sampai discord-ipc-9)
//!
//! Protocol:
//!   - Setiap frame: [opcode: u32 LE][length: u32 LE][json payload]
//!   - Handshake dulu (opcode 0), lalu SET_ACTIVITY (opcode 1)
//!   - Discord reply dengan opcode 1 (FRAME) berisi response JSON

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(windows)]
use std::fs::OpenOptions;

// Discord IPC opcodes
const OP_HANDSHAKE: u32 = 0;
const OP_FRAME: u32     = 1;
const OP_CLOSE: u32     = 2;

pub struct DiscordRpc {
    #[cfg(windows)]
    pipe: std::fs::File,
    #[cfg(not(windows))]
    pipe: std::os::unix::net::UnixStream,
    client_id: String,
    nonce: u64,
}

impl DiscordRpc {
    /// Buka koneksi ke Discord dan lakukan handshake.
    pub fn connect(client_id: &str) -> Result<Self, String> {
        let pipe = open_pipe()?;
        let mut rpc = Self {
            pipe,
            client_id: client_id.to_owned(),
            nonce: 1,
        };
        rpc.handshake()?;
        Ok(rpc)
    }

    /// Set activity (rich presence) untuk game yang dipilih.
    pub fn set_activity(&mut self, game_name: &str, exe_name: &str) -> Result<(), String> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let nonce = self.next_nonce();

        let payload = json!({
            "cmd": "SET_ACTIVITY",
            "nonce": nonce,
            "args": {
                "pid": std::process::id(),
                "activity": {
                    "details": game_name,
                    "timestamps": {
                        "start": now
                    },
                    "assets": {},
                    "flags": 1
                }
            }
        });

        self.send_frame(OP_FRAME, &payload)?;
        // Read and discard the response
        let _ = self.read_frame();
        Ok(())
    }

    /// Clear activity (stop showing game).
    pub fn clear_activity(&mut self) -> Result<(), String> {
        let nonce = self.next_nonce();
        let payload = json!({
            "cmd": "SET_ACTIVITY",
            "nonce": nonce,
            "args": {
                "pid": std::process::id(),
                "activity": null
            }
        });
        self.send_frame(OP_FRAME, &payload)?;
        let _ = self.read_frame();
        Ok(())
    }

    /// Tutup koneksi.
    pub fn close(mut self) {
        let _ = self.send_frame(OP_CLOSE, &json!({}));
    }

    // ── Internal ──────────────────────────────────────────────────────────────

    fn handshake(&mut self) -> Result<(), String> {
        let payload = json!({
            "v": 1,
            "client_id": self.client_id
        });
        self.send_frame(OP_HANDSHAKE, &payload)?;
        let (op, body) = self.read_frame()?;
        log::debug!("Handshake response op={op}: {body}");
        // op 1 = FRAME, body should contain "evt":"READY"
        Ok(())
    }

    fn send_frame(&mut self, opcode: u32, payload: &Value) -> Result<(), String> {
        let data = serde_json::to_vec(payload)
            .map_err(|e| format!("JSON encode error: {e}"))?;

        let mut frame = Vec::with_capacity(8 + data.len());
        frame.extend_from_slice(&opcode.to_le_bytes());
        frame.extend_from_slice(&(data.len() as u32).to_le_bytes());
        frame.extend_from_slice(&data);

        self.pipe.write_all(&frame)
            .map_err(|e| format!("Pipe write error: {e}"))?;
        self.pipe.flush()
            .map_err(|e| format!("Pipe flush error: {e}"))?;
        Ok(())
    }

    fn read_frame(&mut self) -> Result<(u32, String), String> {
        let mut header = [0u8; 8];
        self.pipe.read_exact(&mut header)
            .map_err(|e| format!("Pipe read error: {e}"))?;

        let opcode = u32::from_le_bytes(header[0..4].try_into().unwrap());
        let length = u32::from_le_bytes(header[4..8].try_into().unwrap());

        let mut body = vec![0u8; length as usize];
        self.pipe.read_exact(&mut body)
            .map_err(|e| format!("Pipe read body error: {e}"))?;

        let body_str = String::from_utf8_lossy(&body).into_owned();
        Ok((opcode, body_str))
    }

    fn next_nonce(&mut self) -> String {
        let n = self.nonce;
        self.nonce += 1;
        n.to_string()
    }
}

// ── Platform-specific pipe open ───────────────────────────────────────────────

#[cfg(windows)]
fn open_pipe() -> Result<std::fs::File, String> {
    for i in 0..10 {
        let path = format!(r"\\.\pipe\discord-ipc-{i}");
        match OpenOptions::new().read(true).write(true).open(&path) {
            Ok(f) => {
                log::info!("Connected to Discord IPC at {path}");
                return Ok(f);
            }
            Err(_) => continue,
        }
    }
    Err("Discord IPC pipe not found. Make sure Discord is running.".into())
}

#[cfg(not(windows))]
fn open_pipe() -> Result<std::os::unix::net::UnixStream, String> {
    // On Linux/macOS Discord uses a Unix socket in $XDG_RUNTIME_DIR or /tmp
    let candidates = unix_socket_paths();
    for path in &candidates {
        match std::os::unix::net::UnixStream::connect(path) {
            Ok(s) => {
                log::info!("Connected to Discord IPC at {}", path.display());
                return Ok(s);
            }
            Err(_) => continue,
        }
    }
    Err(format!(
        "Discord IPC socket not found. Tried: {:?}",
        candidates
    ))
}

#[cfg(not(windows))]
fn unix_socket_paths() -> Vec<std::path::PathBuf> {
    let mut paths = Vec::new();
    let bases: Vec<std::path::PathBuf> = [
        std::env::var("XDG_RUNTIME_DIR").ok(),
        std::env::var("TMPDIR").ok(),
        std::env::var("TMP").ok(),
        std::env::var("TEMP").ok(),
        Some("/tmp".into()),
    ]
    .into_iter()
    .flatten()
    .map(std::path::PathBuf::from)
    .collect();

    for base in bases {
        for i in 0..10 {
            paths.push(base.join(format!("discord-ipc-{i}")));
        }
    }
    paths
}
