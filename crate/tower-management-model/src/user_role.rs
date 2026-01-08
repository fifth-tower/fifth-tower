use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SetUserRolesReq {
    pub user_id: String,
    pub role_ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetUserRolesReq {
    pub user_id: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetUserRolesResp {
    pub role_code: String,
    pub role_name: String,
    pub checked: bool,
}
