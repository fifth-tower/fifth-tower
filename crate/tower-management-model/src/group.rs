use serde::{Deserialize, Serialize};
use tower_common::YesNo;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AddGroupReq {
    pub group_id: String,
    pub group_name: String,
    pub remark: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GroupListItem {
    pub group_id: String,
    pub group_name: String,
    pub remark: Option<String>,
    pub status: YesNo,
}
