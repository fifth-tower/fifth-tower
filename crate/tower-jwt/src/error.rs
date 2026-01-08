use jsonwebtoken::errors::{Error, ErrorKind};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub enum TokenError {
    Invalid,
    Expired,
}

impl From<Error> for TokenError {
    fn from(value: Error) -> Self {
        match value.into_kind() {
            ErrorKind::ExpiredSignature => TokenError::Expired,
            _ => TokenError::Invalid,
        }
    }
}
