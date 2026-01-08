use std::mem;

use windows::{
    core::Result,
    Win32::{
        Foundation::{HWND, RECT},
        UI::WindowsAndMessaging::{GetWindowInfo, WINDOWINFO},
    },
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WindowInfo {
    pub window: Rect,
    pub client: Rect,
}

impl WindowInfo {
    pub fn client_location(&self) -> (i32, i32) {
        (self.client.left, self.client.top)
    }
}

impl From<WINDOWINFO> for WindowInfo {
    fn from(info: WINDOWINFO) -> Self {
        WindowInfo {
            window: Rect {
                left: info.rcWindow.left,
                top: info.rcWindow.top,
                right: info.rcWindow.right,
                bottom: info.rcWindow.bottom,
            },
            client: Rect {
                left: info.rcClient.left,
                top: info.rcClient.top,
                right: info.rcClient.right,
                bottom: info.rcClient.bottom,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl From<RECT> for Rect {
    fn from(rect: RECT) -> Self {
        Rect {
            left: rect.left,
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
        }
    }
}

pub fn get_window_info(hwnd: HWND) -> Result<WindowInfo> {
    let mut window_info = WINDOWINFO {
        cbSize: mem::size_of::<WINDOWINFO>() as u32,
        ..WINDOWINFO::default()
    };

    unsafe {
        GetWindowInfo(hwnd, &mut window_info)?;
    };

    Ok(window_info.into())
}
