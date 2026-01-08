use windows::{
    core::Result,
    Win32::{
        Foundation::LPARAM,
        UI::WindowsAndMessaging::{EnumWindows, MoveWindow},
    },
};

use crate::{enum_windows_proc, WindowSearch};

pub fn set_window_size_by_pid(pid: u32, x: i32, y: i32, width: i32, height: i32) -> Result<()> {
    let mut search = WindowSearch { pid, hwnd: None };
    unsafe {
        let _ = EnumWindows(
            Some(enum_windows_proc),
            LPARAM(&mut search as *mut _ as isize),
        );
        if let Some(hwnd) = search.hwnd {
            MoveWindow(hwnd, x, y, width, height, true)
        } else {
            Err(windows::core::Error::from_win32())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_window_size_by_pid() {
        let pid = 30136; // Replace with your target PID
        if let Err(e) = set_window_size_by_pid(pid, 50, 50, 1008, 756) {
            eprintln!("Failed to set window size: {:?}", e);
        }
    }
}
