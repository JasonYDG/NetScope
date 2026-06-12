use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

pub static WINDOW_HWND: AtomicIsize = AtomicIsize::new(0);
pub static TRAY_SHOW_REQUEST: AtomicBool = AtomicBool::new(false);

pub fn store_window_handle(handle: isize) {
    WINDOW_HWND.store(handle, Ordering::SeqCst);
}

pub fn show_main_window() {
    #[cfg(windows)]
    {
        let hwnd = WINDOW_HWND.load(Ordering::SeqCst);
        if hwnd == 0 {
            return;
        }
        unsafe {
            use windows::Win32::Foundation::HWND;
            use windows::Win32::UI::WindowsAndMessaging::{
                SetForegroundWindow, ShowWindow, SW_RESTORE,
            };
            let hwnd = HWND(hwnd as *mut _);
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
        }
    }
}

/// 强制退出进程（托盘菜单等后台线程可安全调用）。
pub fn quit_application() {
    std::process::exit(0);
}

pub fn hide_main_window() {
    #[cfg(windows)]
    {
        let hwnd = WINDOW_HWND.load(Ordering::SeqCst);
        if hwnd == 0 {
            return;
        }
        unsafe {
            use windows::Win32::Foundation::HWND;
            use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
            let _ = ShowWindow(HWND(hwnd as *mut _), SW_HIDE);
        }
    }
}

pub fn activate_existing_instance() -> bool {
    #[cfg(windows)]
    {
        use std::ffi::OsString;
        use std::os::windows::ffi::OsStringExt;
        use windows::Win32::Foundation::{HWND, LPARAM, TRUE};
        use windows::Win32::UI::WindowsAndMessaging::{
            EnumWindows, GetWindowTextLengthW, GetWindowTextW, IsWindowVisible,
            SetForegroundWindow, ShowWindow, SW_RESTORE,
        };

        struct Search {
            found: HWND,
        }

        unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> windows::core::BOOL {
            let search = &mut *(lparam.0 as *mut Search);
            if hwnd.0.is_null() {
                return TRUE;
            }
            let len = GetWindowTextLengthW(hwnd);
            if len == 0 {
                return TRUE;
            }
            let mut buf = vec![0u16; (len + 1) as usize];
            let read = GetWindowTextW(hwnd, &mut buf);
            if read == 0 {
                return TRUE;
            }
            let title = OsString::from_wide(&buf[..read as usize])
                .to_string_lossy()
                .to_string();
            if title.starts_with("NetScope") {
                search.found = hwnd;
                return windows::core::BOOL(0);
            }
            TRUE
        }

        let mut search = Search {
            found: HWND(std::ptr::null_mut()),
        };
        unsafe {
            let _ = EnumWindows(Some(enum_proc), LPARAM(&mut search as *mut Search as isize));
            if search.found.0.is_null() {
                return false;
            }
            let _ = ShowWindow(search.found, SW_RESTORE);
            let _ = SetForegroundWindow(search.found);
            let _ = IsWindowVisible(search.found);
        }
        true
    }
    #[cfg(not(windows))]
    {
        false
    }
}

pub fn capture_window_handle_from_cc(cc: &eframe::CreationContext<'_>) {
    #[cfg(windows)]
    {
        use raw_window_handle::HasWindowHandle;
        if let Ok(handle) = cc.window_handle() {
            capture_window_handle(&handle.as_raw());
        }
    }
}

/// 窗口外框物理像素尺寸（含标题栏），用于跨显示器 DPI 切换时锁定大小。
pub fn get_window_outer_size() -> Option<(i32, i32)> {
    #[cfg(windows)]
    {
        let hwnd = WINDOW_HWND.load(Ordering::SeqCst);
        if hwnd == 0 {
            return None;
        }
        unsafe {
            use windows::Win32::Foundation::{HWND, RECT};
            use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;
            let mut rect = RECT::default();
            if GetWindowRect(HWND(hwnd as *mut _), &mut rect).is_err() {
                return None;
            }
            let w = rect.right - rect.left;
            let h = rect.bottom - rect.top;
            if w > 0 && h > 0 {
                Some((w, h))
            } else {
                None
            }
        }
    }
    #[cfg(not(windows))]
    {
        None
    }
}

pub fn set_window_outer_size(width: i32, height: i32) -> bool {
    #[cfg(windows)]
    {
        let hwnd = WINDOW_HWND.load(Ordering::SeqCst);
        if hwnd == 0 || width <= 0 || height <= 0 {
            return false;
        }
        unsafe {
            use windows::Win32::Foundation::HWND;
            use windows::Win32::UI::WindowsAndMessaging::{
                SetWindowPos, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOZORDER,
            };
            SetWindowPos(
                HWND(hwnd as *mut _),
                None,
                0,
                0,
                width,
                height,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            )
            .is_ok()
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (width, height);
        false
    }
}

pub fn capture_window_handle(raw: &raw_window_handle::RawWindowHandle) {
    #[cfg(windows)]
    {
        if let raw_window_handle::RawWindowHandle::Win32(handle) = raw {
            store_window_handle(handle.hwnd.get() as isize);
        }
    }
    #[cfg(not(windows))]
    {
        let _ = raw;
    }
}
