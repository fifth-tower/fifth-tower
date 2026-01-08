use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct AddFeedBackReq {
    pub app_id: String,
    pub module: String,
    pub content: String,
    pub contact: String,
}
