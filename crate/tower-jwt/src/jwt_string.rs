use std::{collections::HashMap, ops::Deref, time::Duration};

use jsonwebtoken::get_current_timestamp;
use tracing::error;

use crate::{decode_token, encode_token, Secret, TokenError};

///self.0为原始字符串
pub struct JwtString(pub String);

impl JwtString {
    pub fn signature(&self, dur: Duration) -> String {
        let secret = Secret::JwtString.to_string();
        let exp = get_current_timestamp() + dur.as_secs() as u64;
        encode_token(&secret, &self.0, exp, HashMap::new()).unwrap()
    }
}

impl Deref for JwtString {
    type Target = String;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl TryFrom<String> for JwtString {
    type Error = TokenError;

    /// 反签名 self.0为原始字符串
    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.is_empty() {
            Err(TokenError::Invalid)
        } else {
            let secret = Secret::JwtString.to_string();
            match decode_token(&value, &secret) {
                Ok(data) => Ok(Self(data.claims.sub)),
                Err(err) => {
                    error!("decode jwtstring error:{:?}", err);
                    Err(err.into())
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tower_common::bincode_encode;
    use tracing::info;

    use crate::{jwt_string, tests::init_log, JwtString};

    #[test]
    fn it_works() {
        init_log();

        let password = "test1!";
        let jwt_string = JwtString(bincode_encode(password));
        info!("jwt_string:{:?}", jwt_string.0);

        let sign_string = jwt_string.signature(Duration::from_secs(2));
        info!("sign_string:{}", sign_string);

        let unsign_jwt_string: JwtString = sign_string.try_into().unwrap();
        info!("unsign_jwt_string:{:?}", unsign_jwt_string.0);
    }
}
