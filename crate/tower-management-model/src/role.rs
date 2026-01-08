use serde::{Deserialize, Serialize};
use tower_common::YesNo;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AddRoleReq {
    pub role_id: String,
    pub role_name: String,
    pub remark: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RoleListItem {
    pub role_id: String,
    pub role_name: String,
    pub remark: Option<String>,
    pub status: YesNo,
}
