use leptos::prelude::*;
use serde::de::DeserializeOwned;
use serde_wasm_bindgen::from_value;
use tower_common::{bincode_dec, ApiError};
use wasm_bindgen::JsValue;

use super::{try_invoke, try_invoke_without_args};

pub async fn try_invoke_for_text<T>(method: &str, args: JsValue) -> Result<T, ApiError>
where
    T: DeserializeOwned,
{
    let ret = try_invoke(method, args).await;
    text_to_value(ret)
}
pub async fn try_invoke_for_text_without_args<T>(method: &str) -> Result<T, ApiError>
where
    T: DeserializeOwned,
{
    let ret = try_invoke_without_args(method).await;
    text_to_value(ret)
}

pub fn text_to_value<T>(ret: Result<JsValue, JsValue>) -> Result<T, ApiError>
where
    T: DeserializeOwned,
{
    match ret {
        Ok(str) => bincode_dec(&str.as_string().unwrap()).map_err(|_| ApiError::Decoded),
        Err(str) => Err(from_value::<ApiError>(str).unwrap()),
    }
}

pub async fn try_invoke_for_json<T>(method: &str, args: JsValue) -> Result<T, ApiError>
where
    T: DeserializeOwned,
{
    let ret = try_invoke(method, args).await;
    json_to_value(ret)
}
pub async fn try_invoke_for_json_without_args<T>(method: &str) -> Result<T, ApiError>
where
    T: DeserializeOwned,
{
    let ret = try_invoke_without_args(method).await;
    json_to_value(ret)
}

pub fn json_to_value<T>(ret: Result<JsValue, JsValue>) -> Result<T, ApiError>
where
    T: DeserializeOwned,
{
    match ret {
        Ok(str) => Ok(from_value::<T>(str).unwrap()),
        Err(str) => Err(from_value::<ApiError>(str).unwrap()),
    }
}
