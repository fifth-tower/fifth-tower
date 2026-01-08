use std::fmt::Display;

#[derive(Debug, PartialEq)]
pub enum TowerBase64DecodeError<Err> {
    DecodeBase64(base64::DecodeError),
    Decoder(Err),
}

impl<Err> From<base64::DecodeError> for TowerBase64DecodeError<Err> {
    fn from(value: base64::DecodeError) -> Self {
        TowerBase64DecodeError::DecodeBase64(value)
    }
}

impl<Err> ToString for TowerBase64DecodeError<Err>
where
    Err: Display,
{
    fn to_string(&self) -> String {
        match self {
            Self::DecodeBase64(decode_error) => {
                format!("failed to decode base64: {}", decode_error)
            }
            Self::Decoder(err) => format!("failed to decode: {}", err),
        }
    }
}
