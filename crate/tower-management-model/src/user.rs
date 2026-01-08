use serde::{Deserialize, Serialize};
use tower_common::YesNo;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UserListReq {
    pub username: String,
    pub nickname: String,
    pub status: Option<YesNo>,
}

impl UserListReq {
    pub fn new() -> Self {
        Self {
            username: "".into(),
            nickname: "".into(),
            status: None,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UserListResp {
    pub user_id: String,
    pub username: String,
    pub nickname: String,
    pub status: i16,
    pub created: i64,
    pub updated: Option<i64>,
    pub avatar: i16,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AddUserReq {
    pub username: String,
    pub nickname: String,
    pub avatar: i16,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ResetPasswordReq {
    pub user_id: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SetStatusReq {
    pub user_id: String,
    pub status: i16,
}
