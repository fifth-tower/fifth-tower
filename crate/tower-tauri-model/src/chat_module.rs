use tower_common::bincode_encode;

pub enum ChatModule {
    HotelRoom,
}

impl ChatModule {
    pub fn room(&self, key: &str) -> String {
        let str = format!("/{}_{}", self.to_string(), key);
        bincode_encode(str)
    }
}

impl ToString for ChatModule {
    fn to_string(&self) -> String {
        match self {
            Self::HotelRoom => "hr",
        }
        .into()
    }
}
