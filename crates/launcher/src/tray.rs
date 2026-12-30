//! System tray icon + context menu (Windows only).

#[allow(dead_code)]
pub enum TrayEvent {
    Show,
    StopGame,
    Quit,
}

// ── Windows implementation ────────────────────────────────────────────────────

#[cfg(windows)]
mod imp {
    use super::TrayEvent;
    use tray_icon::{
        menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
        TrayIcon, TrayIconBuilder,
    };

    pub struct TrayHandle {
        _icon: TrayIcon,
        show_item_id: tray_icon::menu::MenuId,
        stop_item_id: tray_icon::menu::MenuId,
        quit_item_id: tray_icon::menu::MenuId,
    }

    impl TrayHandle {
        pub fn new() -> Result<Self, String> {
            let show_item = MenuItem::new("Show FGM Launcher", true, None);
            let stop_item = MenuItem::new("Stop game", true, None);
            let quit_item = MenuItem::new("Quit", true, None);

            let show_id = show_item.id().clone();
            let stop_id = stop_item.id().clone();
            let quit_id = quit_item.id().clone();

            let menu = Menu::new();
            menu.append(&show_item).map_err(|e| e.to_string())?;
            menu.append(&stop_item).map_err(|e| e.to_string())?;
            menu.append(&PredefinedMenuItem::separator()).map_err(|e| e.to_string())?;
            menu.append(&quit_item).map_err(|e| e.to_string())?;

            let icon = build_default_icon();

            let tray = TrayIconBuilder::new()
                .with_menu(Box::new(menu))
                .with_tooltip("FGM Launcher")
                .with_icon(icon)
                .build()
                .map_err(|e| format!("Tray error: {e}"))?;

            Ok(Self {
                _icon: tray,
                show_item_id: show_id,
                stop_item_id: stop_id,
                quit_item_id: quit_id,
            })
        }

        pub fn set_game_active(&self, _active: bool) {}

        pub fn poll(&self) -> Option<TrayEvent> {
            if let Ok(ev) = tray_icon::TrayIconEvent::receiver().try_recv() {
                use tray_icon::TrayIconEvent::*;
                if let DoubleClick { .. } = ev {
                    return Some(TrayEvent::Show);
                }
            }

            if let Ok(ev) = MenuEvent::receiver().try_recv() {
                if ev.id == self.show_item_id {
                    return Some(TrayEvent::Show);
                }
                if ev.id == self.stop_item_id {
                    return Some(TrayEvent::StopGame);
                }
                if ev.id == self.quit_item_id {
                    return Some(TrayEvent::Quit);
                }
            }

            None
        }
    }

    fn build_default_icon() -> tray_icon::Icon {
        const SIZE: usize = 16;
        let mut rgba = vec![0u8; SIZE * SIZE * 4];
        for pixel in rgba.chunks_exact_mut(4) {
            pixel[0] = 88;
            pixel[1] = 101;
            pixel[2] = 242;
            pixel[3] = 255;
        }
        tray_icon::Icon::from_rgba(rgba, SIZE as u32, SIZE as u32)
            .expect("Failed to build tray icon")
    }
}

// ── Stub for non-Windows (allows the crate to compile anywhere) ───────────────

#[cfg(not(windows))]
mod imp {
    use super::TrayEvent;

    pub struct TrayHandle;

    impl TrayHandle {
        pub fn new() -> Result<Self, String> {
            Err("Tray not supported on this platform".into())
        }
        pub fn set_game_active(&self, _active: bool) {}
        pub fn poll(&self) -> Option<TrayEvent> {
            None
        }
    }
}

// ── Re-export ─────────────────────────────────────────────────────────────────

pub use imp::TrayHandle;
