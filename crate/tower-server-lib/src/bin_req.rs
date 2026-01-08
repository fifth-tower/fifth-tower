use actix_web::{web, Error};
use serde::de::DeserializeOwned;
use tower_common::bincode_dec;

use crate::TowerError;

pub async fn bin_req<T>(body: web::Payload) -> Result<T, Error>
where
    T: DeserializeOwned,
{
    let body = body.to_bytes().await?;
    let body = String::from_utf8_lossy(&body).to_string();

    bincode_dec(&body).map_err(|_| TowerError::invalid_param())
}
