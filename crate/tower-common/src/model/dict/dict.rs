#[derive(Debug, Clone)]
pub enum Dict {
    VipLevel,
    Sync,
    SyncDict,
    SyncConfig,
}

impl ToString for Dict {
    fn to_string(&self) -> String {
        format!("{:?}", self)
    }
}

impl Into<String> for Dict {
    fn into(self) -> String {
        self.to_string()
    }
}
