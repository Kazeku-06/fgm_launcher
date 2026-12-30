//! fake_process — dummy game window process.
//!
//! Meniru approach dari discord-fake-game-launcher:
//! - Binary ini di-copy ke %APPDATA%\fgm\games\<GameID>\<game.exe>
//! - Spawn dengan nama game → Discord detect lewat process name + visible window
//! - Window VISIBLE (tidak hidden) supaya Discord bisa detect via EnumWindows
//!
//! Usage: fake_process.exe <window_title>

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod win {
    use std::ffi::OsStr;
    use std::iter::once;
    use std::os::windows::ffi::OsStrExt;

    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW,
        RegisterClassExW, ShowWindow, TranslateMessage,
        CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, MSG,
        SW_SHOW, WINDOW_EX_STYLE, WNDCLASSEXW, WS_OVERLAPPEDWINDOW,
    };

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(once(0)).collect()
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        // WM_DESTROY = 2
        if msg == 2 {
            windows::Win32::UI::WindowsAndMessaging::PostQuitMessage(0);
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    pub fn run(title: &str) {
        unsafe {
            let hinstance: HINSTANCE = GetModuleHandleW(PCWSTR::null())
                .expect("GetModuleHandleW failed")
                .into();

            // Class name = title (same as project reference)
            let class_wide = to_wide(title);
            let title_wide = to_wide(title);

            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(wnd_proc),
                hInstance: hinstance,
                lpszClassName: PCWSTR(class_wide.as_ptr()),
                ..Default::default()
            };

            RegisterClassExW(&wc);

            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                PCWSTR(class_wide.as_ptr()),
                PCWSTR(title_wide.as_ptr()),
                WS_OVERLAPPEDWINDOW,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                480,
                200,
                HWND::default(),
                None,
                hinstance,
                None,
            )
            .expect("CreateWindowExW failed");

            // VISIBLE window — same as reference project (DummyGame shows a form)
            // Discord scans visible windows via EnumWindows
            ShowWindow(hwnd, SW_SHOW);

            let mut msg = MSG::default();
            loop {
                let ret = GetMessageW(&mut msg, HWND::default(), 0, 0);
                if ret.0 == 0 || ret.0 == -1 {
                    break;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

fn main() {
    #[cfg(windows)]
    {
        let args: Vec<String> = std::env::args().collect();
        let title = args.get(1).map(String::as_str).unwrap_or("Game");
        win::run(title);
    }

    #[cfg(not(windows))]
    {
        eprintln!("fake_process only runs on Windows.");
        std::process::exit(1);
    }
}
