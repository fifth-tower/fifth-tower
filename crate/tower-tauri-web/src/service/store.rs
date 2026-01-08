use serde::de::DeserializeOwned;
use serde_json::json;
use serde_wasm_bindgen::to_value;
use tower_tauri_model::{StoreFile, StoreRootData, StoreType};
use tower_common::{bincode_decode, bincode_encode, ApiError, ApiResult};

use crate::ipc::{try_invoke_for_json, try_invoke_for_text};

pub async fn async_load_stores(store_type: StoreType) -> Result<StoreRootData, ApiError> {
    let args = to_value(&json!({"storeType":store_type})).unwrap();
    try_invoke_for_text("load_stores", args).await
}

pub async fn async_set_store_extra_info(
    store_type: StoreType,
    extra_info: Option<String>,
) -> Result<(), ApiError> {
    let args =
        to_value(&json!({"storeType":store_type,"extraInfo":bincode_encode(extra_info)})).unwrap();
    try_invoke_for_json("set_store_extra_info", args).await
}

pub async fn async_get_store_extra_info<T>(store_type: StoreType) -> Result<Option<T>, ApiError>
where
    T: DeserializeOwned,
{
    let args = to_value(&json!({"storeType":store_type})).unwrap();
    let ret: ApiResult<Option<String>> = try_invoke_for_text("get_store_extra_info", args).await;
    ret.map(|a| a.map(|b| bincode_decode(&b)))
}

pub async fn async_load_store(store_type: StoreType, file_id: &str) -> Result<StoreFile, ApiError> {
    let args = to_value(&json!({"storeType":store_type,"fileId":file_id})).unwrap();
    try_invoke_for_text("load_store", args).await
}

pub async fn async_create_store(store_type: StoreType, label: &str) -> Result<(), ApiError> {
    let args = to_value(&json!({"storeType":store_type,"label":label})).unwrap();
    try_invoke_for_json("create_store", args).await
}

pub async fn async_delete_store(store_type: StoreType, file_id: &str) -> Result<(), ApiError> {
    let args = to_value(&json!({"storeType":store_type,"fileId":file_id})).unwrap();
    try_invoke_for_json("delete_store", args).await
}

pub async fn async_save_store(
    store_type: StoreType,
    file_id: &str,
    content_str: &str,
) -> Result<(), ApiError> {
    let args = to_value(&json!({"storeType":store_type,"fileId":file_id,"contentStr":content_str}))
        .unwrap();
    try_invoke_for_json("save_store", args).await
}
