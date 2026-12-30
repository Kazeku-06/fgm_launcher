# FGM Launcher

A minimal Windows desktop app that makes Discord show any game as "currently playing" — without actually installing or running the game.

---

## How it works

Discord detects games by scanning all running windows via `EnumWindows`. It matches each window's **class name** and **title** against its internal database of known game executables.

FGM Launcher exploits this:

1. It fetches Discord's public detectable-games list from `discord.com/api/v9/applications/detectable`.
2. When you pick a game and hit **Play**, it spawns a tiny helper process (`fake_process.exe`) that creates a hidden window with the matching class name and title.
3. Discord sees the window and starts showing the game on your profile.
4. When you hit **Stop**, the helper is killed and Discord stops detecting it.

`fake_process.exe` uses ~1–2 MB RAM and 0% CPU — it just sits in a Windows message loop.

---

## Features

- **Full game list** — sourced directly from Discord's API (~2 000+ games)
- **Fuzzy search** — find any game instantly
- **Cover art** — loaded from Discord's CDN, cached in memory
- **Elapsed timer** — shows how long the session has been running
- **Persistent cache** — game list is cached for 6 hours so it doesn't re-fetch every launch
- **System tray** — minimises to tray, double-click to restore
- **Startup option** — optional Windows registry startup entry
- **Settings panel** — toggle display options and startup behaviour

---

## Project structure

```
fgm-launcher/
├── Cargo.toml                        ← Cargo workspace
├── README.md
└── crates/
    ├── launcher/                     ← Main UI binary
    │   ├── Cargo.toml
    │   ├── build.rs                  ← Windows manifest (DPI awareness)
    │   └── src/
    │       ├── main.rs               ← App state + eframe entry point
    │       ├── discord.rs            ← Fetch + disk-cache game list
    │       ├── faker.rs              ← Spawn/kill fake_process child
    │       ├── cover.rs              ← Async cover art loader
    │       ├── settings.rs           ← Persistent settings + registry
    │       ├── tray.rs               ← System tray icon + menu
    │       └── ui/
    │           ├── mod.rs
    │           ├── theme.rs          ← Colour palette + egui visuals
    │           ├── widgets.rs        ← Reusable widget helpers
    │           ├── game_list.rs      ← Virtualised game list
    │           └── settings_panel.rs ← Settings drawer
    └── fake-process/                 ← Tiny helper binary
        ├── Cargo.toml
        └── src/
            └── main.rs               ← Creates hidden window + message loop
```

---

## Build

Requires Rust 1.78+ and a Windows target.

```powershell
# Debug (fast compile, console window visible)
cargo build

# Release (optimised, no console window)
cargo build --release
```

Both binaries must be in the **same folder** when running:

```
fgm-launcher.exe
fake_process.exe
```

### Cross-compile from Linux/macOS

```bash
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

---

## Cache & settings paths

| File | Path |
|------|------|
| Game list cache | `%APPDATA%\fgm-launcher\cache\games_cache.json` |
| Settings | `%APPDATA%\fgm-launcher\config\settings.json` |

---

## Notes

- This only affects your own Discord profile — nobody else's.
- Discord's game detection only triggers when "Display current activity as a status message" is enabled in Discord → Settings → Activity Privacy.
- The app needs internet access on first launch (or after the 6-hour cache expires) to fetch the game list.
