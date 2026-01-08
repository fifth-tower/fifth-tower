use serde::{de::DeserializeOwned, Serialize};
use serde_json::json;
use serde_wasm_bindgen::to_value;
use tower_common::{bincode_encode, ApiError, ApiResponse, App};

use crate::ipc::try_invoke_for_text;
use paste::paste;

macro_rules! tauri_http {
    ($method:ident,$bin:expr) => {
        paste! {
            ///for bin param

            ///http请求 method: get, post, put, delete
            pub async fn [<async_ $method>]<T, R>(app: App, method: &str, url: &str, req: T) -> Result<R, ApiError>
            where
                T: Serialize,
                R: DeserializeOwned,
            {
                let req = if $bin {bincode_encode(&req)}else{ serde_json::to_string(&req).unwrap()};
                let args =
                    to_value(&json!({"appName":app.to_string(),"method": method, "url": url, "req": req}))
                        .unwrap();
                try_invoke_for_text(stringify!($method), args).await
            }


            ///http请求 method: get, post, put, delete
            pub async fn [<async_ $method _and>]<T, R>(app: App, method: &str, url: &str, req: T) -> Result<R, ApiError>
            where
                T: Serialize,
                R: DeserializeOwned,
            {
                let resp: Result<ApiResponse<R>, ApiError> = [<async_ $method>](app, method, url, req).await;
                match resp {
                    Ok(resp) => {
                        if resp.is_ok() {
                            Ok(resp.data.unwrap())
                        } else {
                            Err(ApiError::Custom(resp.message))
                        }
                    }
                    Err(err) => Err(err),
                }
            }
        }
    };
}

tauri_http!(http, false);
tauri_http!(http_without_token, false);
tauri_http!(http_bin, true);
tauri_http!(http_bin_without_token, true);
