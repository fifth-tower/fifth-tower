use serde::{Deserialize, Serialize};

use super::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FavoriteReq {
    pub target_id: String,
    pub target_type: i16,
}

impl FavoriteReq {
    pub fn new(target_type: TargetType, target_id: &str) -> Self {
        Self {
            target_id: target_id.to_owned(),
            target_type: target_type.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MyFavoritesReq {
    pub target_type: i16,
}
