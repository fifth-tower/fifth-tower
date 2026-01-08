use super::*;

pub(crate) struct StringFuser;
impl Fuser for StringFuser {
    type Target = String;

    fn fuse(data: Self::Target) -> Self::Target {
        let bytes = data.as_bytes().to_vec();
        String::from_utf8_lossy(BytesFuser::fuse(bytes).as_slice()).to_string()
    }

    fn unfuse(data: Self::Target) -> Self::Target {
        let bytes = data.as_bytes().to_vec();
        String::from_utf8_lossy(BytesFuser::unfuse(bytes).as_slice()).to_string()
    }
}
