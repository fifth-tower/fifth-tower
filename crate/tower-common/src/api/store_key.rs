pub enum StoreKey {
    AccessToken,
    RefreshToken,
    Hotkey,
}

impl StoreKey {
    pub fn all() -> Vec<Self> {
        vec![Self::AccessToken, Self::RefreshToken, Self::Hotkey]
    }
}

impl ToString for StoreKey {
    fn to_string(&self) -> String {
        match self {
            Self::AccessToken => "access_token".to_string(),
            Self::RefreshToken => "refresh_token".to_string(),
            Self::Hotkey => "hotkey".to_string(),
        }
    }
}
