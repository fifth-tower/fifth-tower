use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename = "uir")]
pub struct UserInfoResp {
    #[serde(rename = "ui")]
    pub user_id: String,
    #[serde(rename = "un")]
    pub nickname: String,
    #[serde(rename = "a")]
    pub avatar: i16,
}
