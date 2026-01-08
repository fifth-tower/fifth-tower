use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicAsset {
    pub app_dir: String,
    pub box_server: String,
    pub current_version: String,
    pub customer_email: String,
    pub customer_wx: String,
}
