use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use tower_common::YesNo;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AddKhSecuritiesReq {
    pub kh_code: String,
    pub kh_name: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub commission: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub stamp_duty: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub transfer_fee: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub other_fee: Decimal,
    pub remark: Option<String>,
    pub status: YesNo,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UpdateKhSecuritiesReq {
    pub id: i32,
    #[serde(rename = "c")]
    pub user_id: String,
    pub kh_name: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub commission: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub stamp_duty: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub transfer_fee: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub other_fee: Decimal,
    pub remark: Option<String>,
    pub status: YesNo,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct KhSecuritiesListItem {
    pub id: i32,
    #[serde(rename = "c")]
    pub user_id: String,
    pub kh_code: String,
    pub kh_name: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub commission: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub stamp_duty: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub transfer_fee: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub other_fee: Decimal,
    pub remark: Option<String>,
    pub status: YesNo,
    pub created: i64,
    pub updated: Option<i64>,
}
