use super::*;

pub(crate) struct BytesFuser;
impl Fuser for BytesFuser {
    type Target = Vec<u8>;

    fn fuse(data: Self::Target) -> Self::Target {
        if data.len() <= POS {
            return data;
        }
        OrderFuser::fuse(data)
    }

    fn unfuse(data: Self::Target) -> Self::Target {
        let len = data.len();
        if len <= POS {
            return data;
        }
        OrderFuser::unfuse(data)
    }
}
