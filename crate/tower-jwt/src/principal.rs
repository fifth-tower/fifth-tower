use serde::{Deserialize, Serialize};
use tower_common::{dict::Role, App};

use crate::{Token, TokenAttr, TokenError};

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename = "p")]
pub struct Principal {
    #[serde(rename = "ui")]
    pub user_id: String,
    #[serde(rename = "nn")]
    pub nickname: String,
    #[serde(rename = "av")]
    pub avatar: i16,
    #[serde(rename = "vl")]
    pub vip_level: String,
    #[serde(rename = "rs")]
    pub roles: Vec<String>,
    #[serde(rename = "gs")]
    pub groups: Option<String>,
    #[serde(rename = "as")]
    pub apps: Vec<String>,
}

impl TryFrom<Token> for Principal {
    type Error = TokenError;

    ///不校验
    fn try_from(token: Token) -> Result<Self, Self::Error> {
        let attr = token.get_attrs()?;
        Ok(attr.into())
    }
}

impl From<TokenAttr> for Principal {
    fn from(value: TokenAttr) -> Self {
        Self {
            user_id: value.user_id,
            nickname: value.nickname,
            avatar: value.avatar,
            vip_level: value.vip_level,
            roles: value.roles,
            groups: value.groups,
            apps: value.apps,
        }
    }
}

#[cfg(test)]
mod tests {}
