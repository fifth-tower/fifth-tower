use actix_web::{Error, HttpResponse};
use sea_orm::DbErr;
use serde::Serialize;
use tower_common::{bincode_encode, ApiResponse};

use crate::TransferExt;

pub fn success_resp<T>(data: T) -> Result<HttpResponse, Error>
where
    T: Serialize,
{
    let res = bincode_encode(&ApiResponse::success(data));
    Ok(HttpResponse::Ok().body(res))
}

///向web返回提示信息时使用
pub fn tip_resp(message: &str) -> Result<HttpResponse, Error> {
    let res = bincode_encode(&ApiResponse::<()>::error(message));
    Ok(HttpResponse::Ok().body(res))
}

pub fn no_permission_resp() -> Result<HttpResponse, Error> {
    tip_resp("没有权限")
}

pub fn error_resp(message: &str) -> Result<HttpResponse, Error> {
    Ok(HttpResponse::InternalServerError().body(message.to_string()))
}

pub fn to_resp<T>(result: Result<T, DbErr>) -> Result<HttpResponse, Error>
where
    T: Serialize,
{
    result.into_resp()
}
