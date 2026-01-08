use std::collections::HashMap;

use jsonwebtoken::{decode, Algorithm, DecodingKey, TokenData, Validation};
use jsonwebtoken::{encode, EncodingKey, Header};

pub(crate) fn encode_token(
    secret: &str,
    sub: &str,
    exp: u64,
    extras: HashMap<String, String>,
) -> Result<String, jsonwebtoken::errors::Error> {
    let claims = crate::Claims {
        sub: sub.to_string(),
        exp,
    };

    let header = Header {
        alg: Algorithm::HS512,
        extras,
        ..Default::default()
    };

    let encoding_key = EncodingKey::from_secret(secret.as_ref());
    encode(&header, &claims, &encoding_key)
}
pub(crate) fn decode_token(
    token: &str,
    secret: &str,
) -> Result<TokenData<crate::Claims>, jsonwebtoken::errors::Error> {
    let decoding_key = DecodingKey::from_secret(secret.as_ref());
    let validation = Validation::new(Algorithm::HS512);
    decode::<crate::Claims>(token, &decoding_key, &validation)
}
