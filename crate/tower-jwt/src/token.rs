use jsonwebtoken::{decode_header, get_current_timestamp};
use tower_common::bincode_dec;
use tracing::error;

use crate::{
    decode_token, encode_token, Principal, Secret, TokenAttr, TokenError, TOKEN_VALIDITY_SECONDS,
};

pub struct Token(pub String);
impl Token {
    pub fn new(token: String) -> Self {
        Token(token)
    }
    ///获取用户信息,不校验
    pub fn get_attrs(&self) -> Result<TokenAttr, TokenError> {
        let header = decode_header(&self.0).map_err(|f| {
            error!("decode_header error: {:?}", f);
            Into::<TokenError>::into(f)
        })?;
        let extras = header
            .extras
            .get(TokenAttr::JWT1)
            .cloned()
            .ok_or(TokenError::Invalid)?;
        bincode_dec(&extras).map_err(|err| {
            error!("bincode_dec error:{:?}", err);
            TokenError::Invalid
        })
    }

    pub fn refresh(&self) -> Result<Self, TokenError> {
        let attr = self.get_attrs()?;
        let user = Principal::from(attr);
        let token = Token::from(user);
        Ok(token)
    }

    ///校验并获取用户信息
    pub fn get_principal(&self) -> Result<Principal, TokenError> {
        let secret = Secret::Token.to_string();
        match decode_token(&self.0, &secret) {
            Ok(data) => {
                let attrs = data
                    .header
                    .extras
                    .get(TokenAttr::JWT1)
                    .cloned()
                    .unwrap_or_default();
                if attrs.is_empty() {
                    error!("非法Token:jwt1 is empty");
                    return Err(TokenError::Invalid);
                }
                let attr: TokenAttr = bincode_dec(&attrs).map_err(|err| {
                    error!("非法Token:bincode_dec error:{:?}", err);
                    return TokenError::Invalid;
                })?;
                Ok(attr.into())
            }
            Err(err) => {
                error!("Token decode error: {:?}", err);
                Err(Into::<TokenError>::into(err))
            }
        }
    }
}
impl ToString for Token {
    fn to_string(&self) -> String {
        self.0.clone()
    }
}
impl From<Principal> for Token {
    fn from(user: Principal) -> Self {
        let secret = Secret::Token.to_string();
        let sub = user.user_id.clone();
        let exp = get_current_timestamp() + TOKEN_VALIDITY_SECONDS; // Example expiration time (1 hour)
        let extras = TokenAttr::from(user).to_extra_map();

        let token = encode_token(&secret, &sub, exp, extras).expect("Failed to encode token");
        Token(token)
    }
}
