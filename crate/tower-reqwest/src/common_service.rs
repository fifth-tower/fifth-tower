use crate::*;
use paste::paste;
use serde::{de::DeserializeOwned, Serialize};
use tower_common::ApiError;
use tracing::debug;

macro_rules! async_service {
    ($method:ident) => {
        paste! {
            pub async fn [<async_ $method>]<T,R>(url:&str, req:&T, token:Option<String>) -> Result<R, ApiError>
                where T:Serialize, R:DeserializeOwned {
                debug!("{} {}",stringify!($method), url);
                let resp = $method(&url, req, token).await;

                resp.transfer_bin().await
            }
            ///Result<ApiResponse<T>, ApiError>  -> Result<T, ApiError>
            pub async fn [<async_ $method _and>]<T,R>(url:&str, req:&T, token:Option<String>) -> Result<R, ApiError>
                where T:Serialize, R:DeserializeOwned {
                debug!("{} {}",stringify!($method), url);
                let resp = $method(&url, req, token).await;

                resp.transfer_bin_resp().await
            }

        }
    };
}

async_service!(get);
async_service!(post);
async_service!(put);
async_service!(delete);
async_service!(post_bin);
async_service!(put_bin);
async_service!(delete_bin);
