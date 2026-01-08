use serde::{Deserialize, Serialize};

use super::*;

#[derive(Debug, Serialize, Deserialize)]
pub struct LikeReq {
    pub target_id: String,
    pub target_type: i16,
}

impl LikeReq {
    pub fn new(target_type: TargetType, target_id: &str) -> Self {
        Self {
            target_id: target_id.to_owned(),
            target_type: target_type.into(),
        }
    }
}
