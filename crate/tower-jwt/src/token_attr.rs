use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use tower_common::bincode_encode;

use crate::Principal;

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename = "ta")]
pub struct TokenAttr {
    #[serde(rename = "ui")]
    pub user_id: String,
    #[serde(rename = "nn")]
    pub nickname: String,
    #[serde(rename = "av")]
    pub avatar: i16,
    #[serde(rename = "vl")]
    pub vip_level: String,
    pub roles: Vec<String>,
    #[serde(rename = "gs")]
    pub groups: Option<String>,
    #[serde(rename = "as")]
    pub apps: Vec<String>,
}

impl TokenAttr {
    pub(crate) const JWT1: &str = "jwt1";

    pub fn to_extra_map(&self) -> HashMap<String, String> {
        let mut map = HashMap::new();

        let attrs = bincode_encode(&self);
        map.insert(Self::JWT1.to_string(), attrs);
        map
    }
}

impl From<Principal> for TokenAttr {
    fn from(value: Principal) -> Self {
        TokenAttr {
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
