use serde::{Deserialize, Serialize};

use super::*;

#[derive(Debug, Serialize, Deserialize)]
pub struct InitReportReq {
    pub target_id: String,
    pub target_type: i16,
}

impl InitReportReq {
    pub fn new(target_type: TargetType, target_id: &str) -> Self {
        Self {
            target_id: target_id.to_owned(),
            target_type: target_type.into(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GetReportsByIdsReq {
    pub target_ids: Vec<String>,
    pub target_type: i16,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GetReportsByIdsResp {
    #[serde(rename = "ti")]
    pub target_id: String,
    #[serde(rename = "tt")]
    pub target_type: i16,
    #[serde(rename = "lc")]
    pub like_count: i64,
    #[serde(rename = "fc")]
    pub follow_count: i64,
    #[serde(rename = "fa")]
    pub favorite_count: i64,
    #[serde(rename = "cc")]
    pub comment_count: i64,
    #[serde(rename = "sc")]
    pub score_count: i64,
    #[serde(rename = "st")]
    pub score_total: i64,
}

impl GetReportsByIdsResp {
    pub fn avarage_score(&self) -> i64 {
        if self.score_count == 0 {
            return 0;
        }
        self.score_total / self.score_count
    }
}
