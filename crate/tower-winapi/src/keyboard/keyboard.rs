use windows::{
    core::Result,
    Win32::{
        Foundation::{HWND, LPARAM, WPARAM},
        UI::{
            Input::KeyboardAndMouse::{MAPVK_VK_TO_VSC_EX, SCANCODE_ALT, VIRTUAL_KEY, VK_MENU},
            WindowsAndMessaging::{WM_CHAR, WM_SYSCHAR, WM_SYSKEYDOWN, WM_SYSKEYUP},
        },
    },
};

use crate::{keyboard::translate_key, post_message, send_message};

pub struct Keyboarder {
    pub hwnd: HWND,
}

impl Keyboarder {
    pub fn new(pid: u32) -> Self {
        let hwnd =
            crate::get_hwnd_by_pid(pid).expect(&format!("Failed to get HWND by PID:{}", pid));
        Self { hwnd }
    }

    pub fn key_combi(
        &self,
        control_1: VIRTUAL_KEY,
        control_2: Option<VIRTUAL_KEY>,
        key: Option<VIRTUAL_KEY>,
    ) -> Result<()> {
        let keydown = |control: VIRTUAL_KEY, alt_down: bool| {
            let scan_code = translate_key(control.0, MAPVK_VK_TO_VSC_EX).unwrap();
            send_message(
                self.hwnd,
                WM_SYSKEYDOWN,
                WPARAM(control.0 as usize),
                lparam_from(scan_code as isize, if alt_down { 1 } else { 0 }, 0, 0),
            )
        };
        let keyup = |control: VIRTUAL_KEY, alt_down: bool| {
            let scan_code = translate_key(control.0, MAPVK_VK_TO_VSC_EX).unwrap();
            send_message(
                self.hwnd,
                WM_SYSKEYUP,
                WPARAM(control.0 as usize),
                lparam_from(scan_code as isize, if alt_down { 1 } else { 0 }, 1, 1),
            )
        };
        let mut alt_down = control_1 == VK_MENU;
        keydown(control_1, alt_down)?;

        if let Some(control) = control_2 {
            alt_down = alt_down || control == VK_MENU;
            keydown(control, alt_down)?;
        }
        if let Some(key) = key {
            keydown(key, alt_down)?;
            let scan_code = translate_key(key.0, MAPVK_VK_TO_VSC_EX).unwrap();
            send_message(
                self.hwnd,
                WM_SYSCHAR,
                WPARAM(key.0 as usize),
                lparam_from(scan_code as isize, 1, 0, 0),
            )
            .unwrap();
            keyup(key, alt_down)?;
        }

        if let Some(control) = control_2 {
            if control == VK_MENU {
                alt_down = false;
            }
            keyup(control, alt_down)?;
        }
        keyup(control_1, false)?;

        Ok(())
    }

    pub fn text(&self, text: String) -> Result<()> {
        let chars = text.chars();
        for c in chars {
            let scan_code = translate_key(c as u16, MAPVK_VK_TO_VSC_EX).unwrap();
            send_message(
                self.hwnd,
                WM_CHAR,
                WPARAM(c as usize),
                lparam_from(scan_code as isize, 0, 0, 0),
            )
            .unwrap();
        }
        Ok(())
    }
}

/// https://learn.microsoft.com/zh-cn/windows/win32/inputdev/wm-keydown
/// https://learn.microsoft.com/zh-cn/windows/win32/inputdev/about-keyboard-input#keystroke-message-flags<br/>
/// scan_code: 扫描代码。 该值取决于 OEM。[16,23]<br/>
/// context_code:The context code. The value is 1 if the ALT key is down while the key is pressed;
/// it is 0 if the WM_SYSKEYDOWN message is posted to the active window because no window has the keyboard focus.。[29]<br/>
/// previous_key_state:上一个键状态。 如果键在发送消息之前关闭，则值为 1;如果键已打开，则值为 0。[30]<br/>
/// transition_state:转换状态。 对于 WM_KEYDOWN 消息，该值始终为 0。[31]<br/>
pub fn lparam_from(
    scan_code: isize,
    context_code: isize,
    previous_key_state: isize,
    transition_state: isize,
) -> LPARAM {
    let mut lparam = 0;
    lparam |= 0x00000001; // Set the repeat count to 1
    lparam |= scan_code << 16; // Set the scan code to 0
    lparam |= 0x00000000; // Set the extended key flag to false
    lparam |= context_code << 29; // Set the context code
    lparam |= previous_key_state << 30; // Set the previous key state
    lparam |= transition_state << 31; // Set the transition state

    LPARAM(lparam)
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::{mouse::Mouser, tests::init_log};
    use windows::Win32::UI::Input::KeyboardAndMouse::*;

    #[test]
    fn test_mouse_click() {
        let pid = 19172; // Replace with your target PID
        let mouser = Mouser::new(pid, 45, 45);
        mouser.click().unwrap();
    }

    #[test]
    fn test_text() {
        init_log();

        let pid = 19072; // Replace with your target PID
                         // let mouser = Mouser::new(pid, 517, 135);
                         // mouser.click().unwrap();
        let keyboarder = Keyboarder::new(pid);
        keyboarder.text("ftes中t".to_string()).unwrap(); // Press 'A' key
    }

    #[test]
    fn test_key_combi() {
        init_log();

        let pid = 19072; // Replace with your target PID
        let keyboarder = Keyboarder::new(pid);
        // keyboarder.key_combi(VK_MENU, None, Some(VK_F)).unwrap(); // Press 'A' key
        keyboarder.key_combi(VK_ESCAPE, None, None).unwrap(); // Press 'A' key
    }
    #[test]
    fn test_lparam_from() {
        let a = 0x0100;
        println!("a: {:#010x}, {:#010x}", a & 0, 1 << 29);
        println!("a: {:#010x}, {:#010x}", 1 << 15, 1 << 16);
    }
    #[test]
    fn test_bit() {
        let a = 0x0100;
        println!("a: {:#010x}", VK_F.0);
        println!("a: {:#010x}", SCANCODE_ALT);
        println!("a: {:#010x}", 'f' as u32);
        println!();
        println!("a: {:#010x}", lparam_from(0x0038, 1, 0, 0).0); //left alt
        println!("a: {:#010x}", lparam_from(0x0021, 1, 0, 0).0); //f
        println!("a: {:#010x}", lparam_from(0x0021, 1, 0, 0).0); //f
        println!("a: {:#010x}", lparam_from(0x0021, 1, 1, 1).0); //left alt
        println!("a: {:#010x}", lparam_from(0x0038, 0, 1, 1).0); //left alt
    }
}
