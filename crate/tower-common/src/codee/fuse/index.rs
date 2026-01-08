pub(crate) trait Fuser {
    type Target;

    fn fuse(data: Self::Target) -> Self::Target;

    fn unfuse(data: Self::Target) -> Self::Target;
}
pub(crate) const POS: usize = 5;
