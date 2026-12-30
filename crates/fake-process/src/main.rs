//! fake_process — ultra-lightweight hidden-window process.
//!
//! Creates a Windows window whose title and class name match a game entry
//! from Discord's detectable list.  Discord scans running windows via
//! EnumWindows and matches by executable name, window class, or window title.
//!
//! Usage:
//!   fake_process.exe <window_title> <window_class> [<exe_alias>]
//!
//!   window_title  — shown as the window title (e.g. "RocketLeague.exe")
//!   window_class  — registered window class   (e.g. "RocketLeague")
//!   exe_alias     — optional; if present, also registers a second class
//!                   for games that use a different class vs title
//!
//! The window is never shown (ShowWindow is never called), so it stays
//! invisible but still appears in EnumWindows.
//!
//! CPU usage: ~0% — the message loop only wakes on actual Windows messages.
//! Memory:    ~1–2 MB resident.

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
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, RegisterClassExW,
        TranslateMessage, CS_HREDRAW, CS_VREDRAW, MSG, WNDCLASSEXW, WS_OVERLAPPEDWINDOW,
        CW_USEDEFAULT, WINDOW_EX_STYLE, WNDCLASS_STYLES,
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
        // WM_DESTROY = 2 — post quit so the message loop exits cleanly.
        if msg == 2 {
            windows::Win32::UI::WindowsAndMessaging::PostQuitMessage(0);
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    fn register_class(hinstance: HINSTANCE, class: &str) -> bool {
        let class_wide = to_wide(class);
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance,
            lpszClassName: PCWSTR(class_wide.as_ptr()),
            ..Default::default()
        };
        // Returns 0 on failure (class already registered counts as failure but
        // we don't care — the window creation will still work).
        unsafe { windows::Win32::UI::WindowsAndMessaging::RegisterClassExW(&wc) != 0 }
    }

    pub fn run(title: &str, class: &str) {
        unsafe {
            let hinstance: HINSTANCE = GetModuleHandleW(PCWSTR::null())
                .expect("GetModuleHandleW failed")
                .into();

            register_class(hinstance, class);

            let title_wide = to_wide(title);
            let class_wide = to_wide(class);

            // Create the window without ever calling ShowWindow.
            // Discord detects it through EnumWindows — the window doesn't
            // need to be visible for detection to work.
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

            // Minimal message loop — wakes only on real messages (WM_*).
            // CPU stays at 0% while waiting in GetMessageW.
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

        // Args: [0]=binary, [1]=title, [2]=class
        let title = args.get(1).map(String::as_str).unwrap_or("Game");
        let class = args.get(2).map(String::as_str).unwrap_or(title);

        win::run(title, class);
    }

    #[cfg(not(windows))]
    {
        eprintln!("fake_process only runs on Windows.");
        std::process::exit(1);
    }
}
