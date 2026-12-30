//! fake_process — a minimal Windows program that creates a hidden window
//! whose *class name* and *title* match a real game executable that Discord
//! can detect.
//!
//! Usage:
//!   fake_process.exe <window_title> <class_name>
//!
//! Both arguments come from the game's entry in Discord's detectable-games
//! list.  The launcher spawns this process and kills it when the user stops.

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
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, RegisterClassW,
        TranslateMessage, CS_HREDRAW, CS_VREDRAW, MSG, WNDCLASSW, WS_OVERLAPPEDWINDOW,
        CW_USEDEFAULT, WINDOW_EX_STYLE,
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
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    pub fn run(title: &str, class: &str) {
        unsafe {
            let hinstance: HINSTANCE = GetModuleHandleW(PCWSTR::null())
                .expect("GetModuleHandleW failed")
                .into();

            let class_wide = to_wide(class);
            let title_wide = to_wide(title);

            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(wnd_proc),
                hInstance: hinstance,
                lpszClassName: PCWSTR(class_wide.as_ptr()),
                ..Default::default()
            };

            RegisterClassW(&wc);

            // Create the window hidden — WS_OVERLAPPEDWINDOW but never shown.
            // Discord still detects it via EnumWindows.
            let _hwnd = CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                PCWSTR(class_wide.as_ptr()),
                PCWSTR(title_wide.as_ptr()),
                WS_OVERLAPPEDWINDOW,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                HWND::default(),
                None,
                hinstance,
                None,
            )
            .expect("CreateWindowExW failed");

            // Never call ShowWindow — the window stays hidden.
            // Run a minimal message loop so the window stays alive.
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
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
        let title = args.get(1).map(|s| s.as_str()).unwrap_or("Game");
        let class = args.get(2).map(|s| s.as_str()).unwrap_or("Game");
        win::run(title, class);
    }

    #[cfg(not(windows))]
    {
        eprintln!("fake_process only works on Windows.");
    }
}
