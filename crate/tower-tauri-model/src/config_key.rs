#[derive(Debug)]
pub enum AssitantConfigKey {
    FetchWishingNumber,
    LatestVersion,
    CustomerEmail,
    CustomerWx,
}

impl ToString for AssitantConfigKey {
    fn to_string(&self) -> String {
        format!("{:?}", self)
    }
}
