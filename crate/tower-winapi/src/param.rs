use windows::Win32::Foundation::{LPARAM, WPARAM};
///TODO待完善
#[allow(non_snake_case)]
#[inline]
pub fn GET_Y_LPARAM(lp: LPARAM) -> i16 {
    (lp.0 >> 16) as i16
}

#[allow(non_snake_case)]
#[inline]
pub fn GET_X_LPARAM(lparam: LPARAM) -> i16 {
    (lparam.0 & 0xFFFF) as i16
}

#[allow(non_snake_case)]
#[inline]
pub fn MAKE_LPARAM(low: i16, high: i16) -> LPARAM {
    LPARAM((high as isize) << 16 | low as isize)
}

#[allow(non_snake_case)]
#[inline]
pub fn MAKE_WPARAM(low: i16, high: i16) -> WPARAM {
    WPARAM((high as usize) << 16 | (low as usize))
}

#[cfg(test)]
mod tests {

    use crate::tests::init_log;

    use super::*;

    #[test]
    fn test_move() {
        init_log();

        let x = -1;
        println!("x: {:#010x}", x << 1);
    }
    #[test]
    fn test_get_param() {
        init_log();

        let x = 450;
        let y = 337;
        let lparam = LPARAM((y as isize) << 16 | (x as isize));
        assert_eq!(GET_X_LPARAM(lparam), x);
        assert_eq!(GET_Y_LPARAM(lparam), y);
    }
    #[test]
    fn test_get_param_1() {
        init_log();

        let x = 10;
        let y = -337;
        let lparam = MAKE_LPARAM(x, y);
        assert_eq!(GET_X_LPARAM(lparam), x);
        assert_eq!(GET_Y_LPARAM(lparam), y);
    }
    #[test]
    fn test_get_param_2() {
        init_log();

        let x = 580;
        let y = 337;
        let lparam = LPARAM(0x01510244);
        assert_eq!(GET_X_LPARAM(lparam), x);
        assert_eq!(GET_Y_LPARAM(lparam), y);
    }

    #[test]
    fn test_make_param() {
        init_log();

        let x = 450;
        let y = 337;
        let lparam = MAKE_LPARAM(x, y);
        assert_eq!(GET_X_LPARAM(lparam), x);
        assert_eq!(GET_Y_LPARAM(lparam), y);
    }
}
