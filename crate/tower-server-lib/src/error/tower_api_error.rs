use actix_web::{Error, HttpResponse};
use serde::Serialize;
use tower_common::{ApiError, API_ERROR};
use tracing::error;

use crate::{success_resp, tip_resp};

use super::*;

pub type TowerApiError<T> = Result<T, ApiError>;

impl<T> TransferExt<T> for TowerApiError<T> {
    fn into_error(self) -> Result<T, Error> {
        match self {
            Ok(data) => Ok(data),
            Err(err) => match err {
                ApiError::Custom(msg) => Err(TowerError::new(&msg).into()),
                err => {
                    error!("error:{:?}", err);
                    Err(TowerError::api_err())
                }
            },
        }
    }

    fn into_resp(self) -> Result<HttpResponse, Error>
    where
        T: Serialize,
    {
        match self {
            Ok(data) => success_resp(data),
            Err(err) => match err {
                ApiError::Custom(msg) => tip_resp(&msg),
                _ => {
                    error!("DbErr:{:?}", err);
                    tip_resp(API_ERROR)
                }
            },
        }
    }

    fn into_resp_and<R, F>(self, f: F) -> Result<HttpResponse, Error>
    where
        F: Fn(T) -> R,
        R: Serialize,
    {
        self.map(f).into_resp()
    }
}
