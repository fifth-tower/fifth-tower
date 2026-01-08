use actix_web::{Error, HttpResponse};
use serde::Serialize;
use tower_common::{API_ERROR, DB_ERROR, INVALID_REQUEST};

#[derive(Debug, Clone)]
pub struct TowerError(String);

impl TowerError {
    pub fn new(msg: &str) -> Self {
        Self(msg.into())
    }

    pub fn into_error(msg: &str) -> Error {
        TowerError::new(msg).into()
    }

    pub fn invalid_param() -> Error {
        TowerError::new(INVALID_REQUEST).into()
    }
    pub fn db_err() -> Error {
        TowerError::new(DB_ERROR).into()
    }
    pub fn api_err() -> Error {
        TowerError::new(API_ERROR).into()
    }
}

impl actix_web::ResponseError for TowerError {}

impl std::fmt::Display for TowerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", &self.0)
    }
}

pub trait TransferExt<T> {
    ///不负责DBErr::Custom->tip_resp
    fn into_error(self) -> Result<T, Error>;

    fn into_resp(self) -> Result<HttpResponse, Error>
    where
        T: Serialize;

    fn into_resp_and<R, F>(self, f: F) -> Result<HttpResponse, Error>
    where
        F: Fn(T) -> R,
        R: Serialize;
}
