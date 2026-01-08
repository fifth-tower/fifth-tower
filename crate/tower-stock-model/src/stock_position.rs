use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use tower_common::YesNo;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SaveStockPositionReq {
    pub stock_id: i32,
    #[serde(with = "rust_decimal::serde::str")]
    pub full_price: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub empty_price: Decimal,
    pub layer: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LoadStockPositionResp {
    pub stock_id: i32,
    #[serde(with = "rust_decimal::serde::str")]
    pub full_price: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub empty_price: Decimal,
    pub layer: i64,
}
