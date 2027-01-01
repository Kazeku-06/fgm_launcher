# FGM Launcher

A minimal Windows desktop app that makes Discord show any game as "currently playing" — without actually installing or running the game.

---

## How it works

Discord detects games by scanning all running windows via `EnumWindows`. It matches each window's **executable name** and **window title** against its internal database of known games.

FGM Launcher exploits this:

1. It fetches Discord's public detectable-games list from `discord.com/api/v9/applications/detectable`.
2. When you pick a game and hit **Play**, it copies a tiny helper executable (`fake_process.exe`) into a folder structure that matches the game's database entry, then spawns it with the game's display name as an argument.
3. The helper creates a hidden window with the matching title and sits in a Windows message loop (~1–2 MB RAM, 0% CPU).
4. Discord sees the window and starts showing the game on your profile.
5. When you hit **Stop**, the helper is killed and the planted file is removed.

---

## Features

- **Full game list** — sourced directly from Discord's API (2 000+ games)
- **Fuzzy search** — find any game instantly
- **Cover art** — loaded from Discord's CDN
- **Elapsed timer** — shows how long the session has been running
- **Persistent cache** — game list cached for 6 hours, stale-cache fallback when offline
- **Custom titlebar** — frameless window with minimize/close controls

---

## Project structure

```
fgm-launcher/
├── Cargo.toml                        ← Cargo workspace
├── README.md
└── crates/
    ├── app/                          ← Main Tauri app (Rust backend)
    │   ├── Cargo.toml
    │   ├── tauri.conf.json
    │   ├── build.rs                  ← Embeds fake_process.exe at compile time
    │   └── src/
    │       ├── main.rs               ← App state + Tauri commands
    │       ├── discord.rs            ← Fetch + disk-cache game list
    │       ├── faker.rs              ← Spawn/kill fake_process child
    │       └── embed.rs              ← Extract embedded helper to disk
    ├── app-ui/                       ← Frontend (Vite + vanilla JS)
    │   ├── package.json
    │   ├── vite.config.js
    │   ├── index.html
    │   └── src/
    │       ├── main.js               ← UI rendering + Tauri invoke calls
    │       └── style.css
    └── fake-process/                 ← Tiny helper binary
        ├── Cargo.toml
        └── src/
            └── main.rs               ← Creates visible window + message loop
```

---

## Build

> **Note:** the app only targets Windows and is built via GitHub Actions. Local builds require additional setup (see below).

### Requirements

- Rust 1.78+ with the `x86_64-pc-windows-msvc` toolchain
- Node.js 22+
- Tauri CLI v2: `npm install -g @tauri-apps/cli@2`

### Steps

```powershell
# 1. Build the helper binary first (embed step depends on it)
cargo build --release -p fake-process

# 2. Install frontend dependencies
cd crates/app-ui
npm install

# 3. Build the frontend
npm run build
cd ../..

# 4. Build the Tauri app
cd crates/app
tauri build --no-bundle
```

The output binary is `target/release/fgm-app.exe`. Rename it to `fgm-launcher.exe` before distributing.

---

## Cache path

| File | Path |
|------|------|
| Game list cache | `%APPDATA%\com.fgm.launcher\cache\games_cache.json` |

---

## Notes

- This only affects your own Discord profile — nobody else's.
- Discord's game detection only triggers when "Display current activity as a status message" is enabled in Discord → Settings → Activity Privacy.
- The app needs internet access on first launch (or after the 6-hour cache expires) to fetch the game list.
- The distributed `.exe` is unsigned, so Windows SmartScreen may show a warning on first run. Click "More info → Run anyway" to proceed.
