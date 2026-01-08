use paste::paste;
use serde::{de::DeserializeOwned, Serialize};
use tokio::task;
use tokio::task::JoinHandle;
use tower_common::ApiError;
use tower_reqwest::*;

macro_rules! spawn_http {
    ($method:ident) => {
        paste! {

            ///Result<ApiResponse<T>, ApiError>  -> Result<T, ApiError>
            pub fn [<spawn_ $method _and>]<T,R>(url:String, req:T, token:Option<String>) -> JoinHandle<Result<R,ApiError>>
                where T:Serialize + Send + Sync + 'static, R: DeserializeOwned + Send + 'static{
                task::spawn(async move {
                      [<async_ $method _and>](&url, &req, token).await
                })
            }

            ///Result<ApiResponse<T>, ApiError>  -> Result<T, ApiError>
            pub fn [<spawn_ $method>]<T,R>(url:String, req:T, token:Option<String>) -> JoinHandle<Result<R,ApiError>>
                where T:Serialize + Send + Sync + 'static, R: DeserializeOwned + Send + 'static{
                task::spawn(async move {
                      [<async_ $method>](&url, &req, token).await
                })
            }
        }
    };
}

spawn_http!(get);
spawn_http!(post);
spawn_http!(put);
spawn_http!(delete);
spawn_http!(post_bin);
spawn_http!(put_bin);
spawn_http!(delete_bin);
