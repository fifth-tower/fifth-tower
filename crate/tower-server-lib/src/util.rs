use actix_web::{
    error::{ErrorForbidden, ErrorUnauthorized},
    http::header::AUTHORIZATION,
    Error,
};
use chrono::Utc;
use sea_orm::DbErr;
use tokio::task::JoinError;
use tracing::error;

///Returns the number of non-leap-milliseconds since January 1, 1970 UTC
pub fn utc_millis() -> i64 {
    Utc::now().timestamp_millis()
}

///Returns the number of non-leap-seconds since January 1, 1970 UTC
pub fn utc_secs() -> i64 {
    Utc::now().timestamp()
}

pub fn unauthorized_error() -> Error {
    ErrorUnauthorized("Unauthorized")
}

pub fn forbidden_error() -> Error {
    ErrorForbidden("forbidden")
}

pub fn join_result<T>(joined: Result<Result<T, DbErr>, JoinError>) -> Result<T, DbErr> {
    match joined {
        Ok(r) => r,
        Err(err) => {
            error!("join_result:{:?}", err);
            Err(DbErr::Custom("join error".into()))
        }
    }
}

pub fn get_bearer_auth_from_header(req: &actix_web::HttpRequest) -> Option<String> {
    let header_value = req.headers().get(AUTHORIZATION).cloned();
    header_value.map(|value| {
        let (_, access_token) = value
            .to_str()
            .unwrap_or_default()
            .split_once("Bearer ")
            .unwrap_or_default();

        access_token.to_string()
    })
}
