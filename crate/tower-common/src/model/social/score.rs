use serde::{Deserialize, Serialize};

use super::*;

#[derive(Debug, Serialize, Deserialize)]
pub struct ScoreReq {
    pub target_id: String,
    pub target_type: i16,
    pub score: i64,
    pub comment: Option<String>,
}

impl ScoreReq {
    pub fn new(
        target_type: TargetType,
        target_id: &str,
        score: i64,
        comment: Option<&str>,
    ) -> Self {
        Self {
            target_id: target_id.to_owned(),
            target_type: target_type.into(),
            score,
            comment: comment.map(|f| f.to_owned()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MyScoresReq {
    pub target_type: i16,
}
