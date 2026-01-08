use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SetUserGroupsReq {
    pub user_id: String,
    pub group_ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetUserGroupsReq {
    pub user_id: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetUserGroupsResp {
    pub group_code: String,
    pub group_name: String,
    pub checked: bool,
}
