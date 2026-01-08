use tracing::{error, warn};
use windows::{
    core::{Error, Result, HRESULT},
    Win32::UI::{
        Input::KeyboardAndMouse::{GetKeyboardLayout, MapVirtualKeyExW, HKL, MAP_VIRTUAL_KEY_TYPE},
        WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId},
    },
};

pub(crate) fn get_keyboard_layout() -> HKL {
    let current_window_thread_id = unsafe { GetWindowThreadProcessId(GetForegroundWindow(), None) };
    unsafe { GetKeyboardLayout(current_window_thread_id) }
}

/// Generic function to translate between virtual keys and scan codes
pub(crate) fn translate_key(input: u16, map_type: MAP_VIRTUAL_KEY_TYPE) -> Result<u16> {
    let layout = get_keyboard_layout();

    // Call MapVirtualKeyExW using the provided map_type and input
    match unsafe { MapVirtualKeyExW(input.into(), map_type, layout) }.try_into() {
        Ok(output) => {
            if output == 0 {
                warn!("The result for the input {:?} is zero. This usually means there was no mapping", input);
            }
            Ok(output)
        }
        Err(e) => {
            error!("{e:?}");
            Err(Error::new(HRESULT(-99999), "result did not fit into u16"))
        }
    }
}

#[cfg(test)]
mod tests {

    use windows::Win32::UI::Input::KeyboardAndMouse::{
        MapVirtualKeyA, MAPVK_VK_TO_CHAR, MAPVK_VK_TO_VSC_EX, MAPVK_VSC_TO_VK_EX, VIRTUAL_KEY, VK_F,
    };

    use crate::tests::init_log;

    use super::*;

    #[test]
    fn test_mouse_click() {
        init_log();

        println!("char : {:?}", 'F' as u16);
        let vk = VK_F;
        println!("Virtual Key: {:?}", vk);
        let char = translate_key(vk.0, MAPVK_VK_TO_CHAR).unwrap();
        println!("Character: {:?}", char);
        let char = unsafe { MapVirtualKeyA(vk.0.into(), MAPVK_VK_TO_CHAR) };
        if char == 0 {
            println!("No character mapping found for virtual key {:?}", vk);
        } else {
            println!("Character mapping: {:?}", char);
        }
        let scan = translate_key(vk.0, MAPVK_VK_TO_VSC_EX).unwrap();
        println!("Scan Code: {:?}", scan);
        let vk = VIRTUAL_KEY(translate_key(scan, MAPVK_VSC_TO_VK_EX).unwrap());
        println!("Virtual Key: {:?}", vk);
    }
}
