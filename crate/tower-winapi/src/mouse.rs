use windows::{
    core::{Error, Result, HRESULT},
    Win32::{
        Foundation::{HWND, LPARAM, WPARAM},
        UI::WindowsAndMessaging::{
            WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEHWHEEL, WM_MOUSEMOVE, WM_MOUSEWHEEL,
            WM_RBUTTONDOWN, WM_RBUTTONUP,
        },
    },
};

use crate::{get_window_info, send_message, GET_X_LPARAM, GET_Y_LPARAM, MAKE_LPARAM, MAKE_WPARAM};

pub struct Mouser {
    pub hwnd: HWND,
    pub lparam: LPARAM,
    pub wparam: WPARAM,
}

impl Mouser {
    pub fn new(pid: u32, x: i32, y: i32) -> Self {
        let hwnd =
            crate::get_hwnd_by_pid(pid).expect(&format!("Failed to get HWND by PID:{}", pid));
        let lparam = MAKE_LPARAM(x as i16, y as i16);
        let wparam = MAKE_WPARAM(0, 0); // No additional parameters for the click
        Self {
            hwnd,
            lparam,
            wparam,
        }
    }
    pub fn click(&self) -> Result<()> {
        send_message(self.hwnd, WM_LBUTTONDOWN, self.wparam, self.lparam)?;
        send_message(self.hwnd, WM_LBUTTONUP, self.wparam, self.lparam)?;
        Ok(())
    }
    pub fn lbutton_up(&self) -> Result<()> {
        send_message(self.hwnd, WM_LBUTTONUP, self.wparam, self.lparam)?;
        Ok(())
    }
    pub fn lbutton_down(&self) -> Result<()> {
        send_message(self.hwnd, WM_LBUTTONDOWN, self.wparam, self.lparam)?;
        Ok(())
    }
    pub fn rbutton_up(&self) -> Result<()> {
        send_message(self.hwnd, WM_RBUTTONUP, self.wparam, self.lparam)?;
        Ok(())
    }
    pub fn rbutton_down(&self) -> Result<()> {
        send_message(self.hwnd, WM_RBUTTONDOWN, self.wparam, self.lparam)?;
        Ok(())
    }

    pub fn move_to(&mut self, x: i32, y: i32) -> Result<()> {
        self.lparam = LPARAM((y as isize) << 16 | (x as isize));
        self.wparam = WPARAM(0);
        send_message(self.hwnd, WM_MOUSEMOVE, self.wparam, self.lparam)?;
        Ok(())
    }

    ///length positive for up/right, negative for down/left
    pub fn scroll_vertical(&self, length: i16) -> Result<()> {
        self.scroll(WM_MOUSEWHEEL, length)
    }

    ///length positive for up/right, negative for down/left
    pub fn scroll_horizontal(&self, length: i16) -> Result<()> {
        self.scroll(WM_MOUSEHWHEEL, length)
    }

    ///length positive for up/right, negative for down/left
    fn scroll(&self, scroll_type: u32, length: i16) -> Result<()> {
        let Ok(window_info) = get_window_info(self.hwnd) else {
            return Err(Error::new(HRESULT(-99998), "Failed to get window info"));
        };
        let (client_x, client_y) = window_info.client_location();
        let (x, y) = (GET_X_LPARAM(self.lparam), GET_Y_LPARAM(self.lparam));

        let lparam = MAKE_LPARAM(client_x as i16 + x, client_y as i16 + y);
        let wparam = MAKE_WPARAM(0, length * 120);
        send_message(self.hwnd, scroll_type, wparam, lparam)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {

    use crate::tests::init_log;

    use super::*;

    #[test]
    fn test_mouse_scroll() {
        init_log();

        let pid = 24224; // Replace with your target PID
        let mouser = Mouser::new(pid, 380, 237);
        // mouser.click().unwrap();
        mouser.scroll_vertical(-6).unwrap();
    }
}
