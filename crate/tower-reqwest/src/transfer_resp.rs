use bytes::Bytes;
use reqwest::{Error, Response, StatusCode};
use serde::de::DeserializeOwned;
use tower_common::{bincode_dec, ApiError, ApiResponse};
use tracing::error;

pub trait TransferResponse {
    ///flatern ApiResponse
    async fn transfer_bin_resp<T: DeserializeOwned>(self) -> Result<T, ApiError>;

    async fn transfer_bin<T: DeserializeOwned>(self) -> Result<T, ApiError>;

    async fn transfer_text(self) -> Result<String, ApiError>;

    async fn transfer_bytes(self) -> Result<Bytes, ApiError>;
}

pub type TowerResponse = Result<Response, Error>;

impl TransferResponse for TowerResponse {
    async fn transfer_bin_resp<T: DeserializeOwned>(self) -> Result<T, ApiError> {
        let resp: Result<ApiResponse<T>, ApiError> = self.transfer_bin().await;
        match resp {
            Ok(ret) => {
                if ret.is_ok() {
                    Ok(ret.data.unwrap())
                } else {
                    Err(ApiError::Custom(ret.message))
                }
            }
            Err(err) => Err(err),
        }
    }
    async fn transfer_bin<T: DeserializeOwned>(self) -> Result<T, ApiError> {
        self.transfer_text().await.and_then(|f| {
            bincode_dec(&f).map_err(|_| {
                error!("解码时发生异常,body={}", f);
                ApiError::Decoded
            })
        })
    }

    async fn transfer_text(self) -> Result<String, ApiError> {
        self.transfer_bytes().await.and_then(|f| {
            let text = String::from_utf8_lossy(&f);
            Ok(text.to_string())
        })
    }
    async fn transfer_bytes(self) -> Result<Bytes, ApiError> {
        match self {
            Ok(resp) => match resp.status() {
                StatusCode::UNAUTHORIZED => Err(ApiError::UnAuthorite),
                StatusCode::FORBIDDEN => Err(ApiError::Forbidden),
                StatusCode::OK => {
                    let body = resp.bytes().await.unwrap();
                    Ok(body)
                }
                _ => {
                    let status = resp.status();
                    let body = resp.text().await.unwrap();
                    error!("服务端发生异常,body={:?},status={:?}", body, status);
                    Err(ApiError::ServerError)
                }
            },
            Err(err) => {
                error!("web请求时发生异常，err={:?}", err);
                Err(ApiError::BadClient)
            }
        }
    }
}
