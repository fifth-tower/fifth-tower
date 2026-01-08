use crate::{success_resp, tip_resp};

use super::*;
use actix_web::{Error, HttpResponse};
use sea_orm::DbErr;
use serde::Serialize;
use tower_common::DB_ERROR;
use tracing::error;

pub type TowerDbError<T> = Result<T, DbErr>;

impl<T> TransferExt<T> for TowerDbError<T> {
    fn into_error(self) -> Result<T, Error> {
        match self {
            Ok(data) => Ok(data),
            Err(err) => match err {
                DbErr::Custom(msg) => Err(TowerError::new(&msg).into()),
                err => {
                    error!("error:{:?}", err);
                    Err(TowerError::db_err())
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
                DbErr::Custom(msg) => tip_resp(&msg),
                _ => {
                    error!("DbErr:{:?}", err);
                    tip_resp(DB_ERROR)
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
