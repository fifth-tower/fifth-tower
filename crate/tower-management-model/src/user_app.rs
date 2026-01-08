use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SetUserAppsReq {
    pub user_id: String,
    pub app_ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetUserAppsReq {
    pub user_id: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetUserAppsResp {
    pub app_id: String,
    pub app_name: String,
    pub checked: bool,
}
