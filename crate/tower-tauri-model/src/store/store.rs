use serde::{Deserialize, Serialize};
use tower_common::bincode_encode;

pub const STORE_ROOT_ID: &str = "_root";

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename = "rnd")]
pub struct StoreRoot {
    #[serde(rename = "fs")]
    pub files: Vec<String>,
    #[serde(rename = "ui")]
    pub user_id: String,
    pub extra_info: Option<String>,
}
impl StoreRoot {
    pub fn new(user_id: &str) -> Self {
        Self {
            files: vec![],
            user_id: user_id.to_string(),
            extra_info: None,
        }
    }
    pub fn add_file(&mut self, file: &str) {
        self.files.push(file.to_string());
    }
    pub fn remove_file(&mut self, file: &str) {
        self.files.retain(|f| f.ne(file));
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename = "rnd")]
pub struct StoreRootData {
    #[serde(rename = "fs")]
    pub files: Vec<StoreFile>,
    #[serde(rename = "ui")]
    pub user_id: String,
}
impl StoreRootData {
    pub fn new(user_id: &str) -> Self {
        Self {
            files: vec![],
            user_id: user_id.to_string(),
        }
    }
    pub fn add_file(&mut self, file: StoreFile) {
        self.files.push(file);
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename = "rnd")]
pub struct StoreFile {
    #[serde(rename = "c")]
    pub content: String,
    #[serde(rename = "b")]
    pub label: String,
    #[serde(rename = "fi")]
    pub file_id: String,
    #[serde(rename = "fs")]
    pub file_size: u64,
    #[serde(rename = "ui")]
    pub user_id: String,
}

impl StoreFile {
    pub fn new(file_id: &str, label: &str, user_id: &str) -> Self {
        Self {
            file_id: file_id.to_string(),
            content: bincode_encode::<Vec<String>>(vec![]),
            label: label.to_string(),
            file_size: 0,
            user_id: user_id.to_string(),
        }
    }
}
