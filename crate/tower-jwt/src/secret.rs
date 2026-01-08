use tower_common::bincode_encode;

#[derive(Debug, Clone)]
pub enum Secret {
    Token = 1,
    JwtString = 2,
}

impl Secret {
    pub fn to_u8(&self) -> u8 {
        self.clone() as u8
    }
}

impl ToString for Secret {
    fn to_string(&self) -> String {
        let head = "1@9#";
        let data = format!("{:?}", self);
        let tail = self.to_u8();
        let data = (head, data, tail);
        bincode_encode(data)
    }
}
