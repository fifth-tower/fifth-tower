use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename = "pi")]
pub struct PasswordItem {
    #[serde(rename = "t")]
    pub title: String,
    #[serde(rename = "u")]
    pub username: String,
    #[serde(rename = "pw")]
    pub password: String,
    #[serde(rename = "r")]
    pub remark: String,
}
