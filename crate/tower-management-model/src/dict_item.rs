use serde::{Deserialize, Serialize};
use tower_common::YesNo;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AddDictItemReq {
    pub dict_code: String,
    pub item_name: String,
    pub item_value: String,
    pub public: YesNo,
    pub remark: Option<String>,
    pub status: YesNo,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UpdateDictItemReq {
    pub id: i32,
    pub item_name: String,
    pub item_value: String,
    pub public: YesNo,
    pub remark: Option<String>,
    pub status: YesNo,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DictItemListReq {
    pub dict_code: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DictItemListItem {
    pub id: i32,
    pub dict_code: String,
    pub item_name: String,
    pub item_value: String,
    pub public: YesNo,
    pub remark: Option<String>,
    pub status: YesNo,
    pub created: i64,
    pub updated: Option<i64>,
}
