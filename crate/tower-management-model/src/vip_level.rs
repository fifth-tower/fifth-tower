use serde::{Deserialize, Serialize};
use tower_common::{dict::VipLevel, YesNo};

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename = "svlr")]
pub struct SaveUserVipLevelReq {
    #[serde(rename = "u")]
    pub user_id: String,
    #[serde(rename = "l")]
    pub vip_level: VipLevel,
    #[serde(rename = "m")]
    pub months: u32,
    #[serde(rename = "d")]
    pub days: u64,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct GetUserVipLevelReq {
    pub user_id: String,
}
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct GetUserVipLevelResp {
    pub level_code: VipLevel,
    pub status: YesNo,
    pub expried: i64,
}
