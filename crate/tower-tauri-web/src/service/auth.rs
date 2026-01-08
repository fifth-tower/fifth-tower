use serde_json::json;
use serde_wasm_bindgen::to_value;
use tower_common::{
    user::{ChangePasswordReq, LoginReq, RegisterReq, UserInfoResp},
    ApiError,
};

use crate::ipc::{
    try_invoke_for_json, try_invoke_for_json_without_args, try_invoke_for_text_without_args,
};

pub async fn async_get_auth_user() -> Result<UserInfoResp, ApiError> {
    try_invoke_for_text_without_args("get_login_info").await
}

pub async fn async_login(req: LoginReq) -> Result<(), ApiError> {
    let args = to_value(&json!({"req":req})).unwrap();
    try_invoke_for_json("login", args).await
}

pub async fn async_register(req: RegisterReq) -> Result<(), ApiError> {
    let args = to_value(&json!({"req":req})).unwrap();
    try_invoke_for_json("register", args).await
}

pub async fn async_change_password(req: ChangePasswordReq) -> Result<(), ApiError> {
    let args = to_value(&json!({"req":req})).unwrap();
    try_invoke_for_json("change_password", args).await
}

pub async fn async_logout() -> Result<(), ApiError> {
    try_invoke_for_json_without_args("logout").await
}
