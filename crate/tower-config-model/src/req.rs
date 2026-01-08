use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct GetConfigsQuery {
    pub app_name: String,
}
#[derive(Serialize, Deserialize)]
pub struct GetConfigByKeyQuery {
    pub app_name: String,
    pub config_key: String,
}
