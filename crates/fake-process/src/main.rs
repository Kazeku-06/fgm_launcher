//! fake_process — visible GUI window process untuk Discord game detection.
//!
//! Discord mensyaratkan DUA hal:
//!   1. Process name cocok dengan database (.exe name)
//!   2. Visible GUI window dari process tersebut (PE subsystem = 2)
//!
//! Window ditampilkan (ShowWindow) agar Discord bisa detect.
//! Window kecil dan minimized supaya tidak ganggu user.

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
        CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, MSG, SW_SHOWMINNOACTIVE,
        WINDOW_EX_STYLE, WNDCLASSEXW, WS_OVERLAPPEDWINDOW,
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
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                HWND::default(),
                None,
                hinstance,
                None,
            )
            .expect("CreateWindowExW failed");

            // Tampilkan window minimized — Discord scan via EnumWindows,
            // window harus visible agar terdeteksi. SW_SHOWMINNOACTIVE
            // membuka window di taskbar tanpa steal focus.
            ShowWindow(hwnd, SW_SHOWMINNOACTIVE);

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
