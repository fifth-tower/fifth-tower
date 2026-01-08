use serde::{Deserialize, Serialize};
use tower_common::{App, YesNo};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AddConfigReq {
    pub app_id: String,
    pub app_version: Option<String>,
    pub var_name: String,
    pub var_value: String,
    pub public: YesNo,
    pub remark: Option<String>,
    pub status: YesNo,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UpdateConfigReq {
    pub id: i32,
    pub app_id: String,
    pub app_version: Option<String>,
    pub var_name: String,
    pub var_value: String,
    pub public: YesNo,
    pub remark: Option<String>,
    pub status: YesNo,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ConfigListReq {
    pub app_id: String,
    pub var_name: String,
    pub status: Option<YesNo>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ConfigListItem {
    pub id: i32,
    pub app: App,
    pub var_name: String,
    pub var_value: String,
    pub app_version: Option<String>,
    pub public: YesNo,
    pub remark: Option<String>,
    pub status: YesNo,
    pub created: i64,
    pub updated: Option<i64>,
}
