use tracing::debug;
use windows::{
    core::Result,
    Win32::{
        Foundation::{BOOL, HWND, LPARAM, WPARAM},
        UI::WindowsAndMessaging::{
            EnumWindows, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, SendMessageW,
        },
    },
};

pub(crate) struct WindowSearch {
    pub pid: u32,
    pub hwnd: Option<HWND>,
}

pub(crate) unsafe extern "system" fn enum_windows_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let search = &mut *(lparam.0 as *mut WindowSearch);
    if IsWindowVisible(hwnd).as_bool() {
        let mut window_pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut window_pid));
        if window_pid == search.pid {
            search.hwnd = Some(hwnd);
            return BOOL(0); // Stop enumeration
        }
    }
    BOOL(1) // Continue enumeration
}

pub fn get_hwnd_by_pid(pid: u32) -> Result<HWND> {
    let mut search = WindowSearch { pid, hwnd: None };
    unsafe {
        let _ = EnumWindows(
            Some(enum_windows_proc),
            LPARAM(&mut search as *mut _ as isize),
        );
        if let Some(hwnd) = search.hwnd {
            Ok(hwnd)
        } else {
            Err(windows::core::Error::from_win32())
        }
    }
}

///https://learn.microsoft.com/zh-cn/windows/win32/api/winuser/nf-winuser-sendmessagew
pub fn send_message(hwnd: HWND, msg_type: u32, wparam: WPARAM, lparam: LPARAM) -> Result<()> {
    debug!(
        "Sending message: hwnd: {:?}, msg_type: {:#010x}, wparam: {:#010x}, lparam: {:#010x}",
        hwnd, msg_type, wparam.0, lparam.0
    );
    unsafe {
        SendMessageW(hwnd, msg_type, wparam, lparam);
    }
    Ok(())
}

///https://learn.microsoft.com/zh-cn/windows/win32/api/winuser/nf-winuser-sendmessagew
pub fn post_message(hwnd: HWND, msg_type: u32, wparam: WPARAM, lparam: LPARAM) -> Result<()> {
    unsafe {
        PostMessageW(hwnd, msg_type, wparam, lparam).unwrap();
    }
    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn testget_hwnd_by_pid() {
        let pid = 24240; // Replace with your target PID
        println!("hwnd: {:?}", get_hwnd_by_pid(pid));
    }
}
