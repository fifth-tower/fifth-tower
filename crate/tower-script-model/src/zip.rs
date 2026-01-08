use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ScriptUploadReq {
    pub app_id: String,
    pub app_name: String,
    pub zip_name: String,
    pub user_id: Option<String>,
    pub user_name: Option<String>,
    pub version: String,
    pub description: String,
    pub fee: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ZipListReq {
    pub search: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZipListResp {
    pub zips: Vec<ZipData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZipData {
    pub zip_id: String,
    pub zip_name: String,
    pub version: String,
    pub description: String,
    pub app_id: String,
    pub app_name: String,
    pub user_id: String,
    pub user_name: String,
    pub org_id: Option<String>,
    pub score: i64,
    pub favorited: bool,
    pub latest_zip_id: String,
    pub latest_version: String,
    pub fee: i64,
    pub status: i16,
    pub created: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ZipDownloadReq {
    pub zip_id: String,
}
