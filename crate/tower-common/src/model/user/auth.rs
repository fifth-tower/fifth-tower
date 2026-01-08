use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename = "rr")]
pub struct RegisterReq {
    #[serde(rename = "u")]
    pub username: String,
    #[serde(rename = "p")]
    pub password: String,
    #[serde(rename = "n")]
    pub nickname: String,
    #[serde(rename = "a")]
    pub avatar: i16,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename = "lr")]
pub struct LoginReq {
    #[serde(rename = "u")]
    pub username: String,
    #[serde(rename = "p")]
    pub password: String,
    #[serde(rename = "d")]
    pub device_code: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename = "lrp")]
pub struct LoginResp {
    #[serde(rename = "a")]
    pub access: String,
    #[serde(rename = "r")]
    pub refresh: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename = "rfr")]
pub struct RefreshReq {
    #[serde(rename = "a")]
    pub access: String,
    #[serde(rename = "r")]
    pub refresh: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename = "cpr")]
pub struct ChangePasswordReq {
    #[serde(rename = "p")]
    pub password: String,
    #[serde(rename = "np")]
    pub new_password: String,
}
