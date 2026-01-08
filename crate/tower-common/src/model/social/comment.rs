use serde::{Deserialize, Serialize};

use super::*;

#[derive(Debug, Serialize, Deserialize)]
pub struct CommentReq {
    pub target_id: String,
    pub target_type: i16,
    pub content: String,
    pub parent_id: Option<String>,
}

impl CommentReq {
    pub fn new(
        target_type: TargetType,
        target_id: &str,
        content: &str,
        parent_id: Option<&str>,
    ) -> Self {
        Self {
            target_id: target_id.to_owned(),
            target_type: target_type.into(),
            content: content.to_owned(),
            parent_id: parent_id.map(|s| s.to_owned()),
        }
    }
}
