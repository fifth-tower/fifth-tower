use serde_json::json;
use serde_wasm_bindgen::to_value;
use tower_common::ApiError;
use tower_tauri_model::PublicAsset;

use crate::ipc::{invoke, try_invoke_for_text_without_args};

///获取PublicAsset
pub async fn async_get_asset() -> Result<PublicAsset, ApiError> {
    try_invoke_for_text_without_args("get_public_asset").await
}

pub async fn async_open_tower_url_by_brower<T: ToString>(app_name: T, path: &str) {
    let args = to_value(&json!({"appName":app_name.to_string(),"path":path})).unwrap();
    invoke("open_url_by_brower", args).await;
}

pub async fn async_open_tower_url<T: ToString>(app_name: T, path: &str) {
    let args = to_value(&json!({"appName":app_name.to_string(),"path":path})).unwrap();
    invoke("open_url", args).await;
}
