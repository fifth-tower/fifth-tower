use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use tower_common::YesNo;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AddStockReq {
    pub stock_code: String,
    pub stock_name: String,
    pub kh_code: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub cost: Decimal,
    pub num: i64,
    pub remark: Option<String>,
    pub status: YesNo,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UpdateStockReq {
    pub stock_id: i32,
    #[serde(rename = "c")]
    pub user_id: String,
    pub stock_name: String,
    pub kh_code: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub cost: Decimal,
    pub num: i64,
    pub remark: Option<String>,
    pub status: YesNo,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StockListReq {
    pub kh_code: String,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StockListItem {
    pub stock_id: i32,
    #[serde(rename = "c")]
    pub user_id: String,
    pub stock_code: String,
    pub stock_name: String,
    pub kh_code: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub cost: Decimal,
    pub num: i64,
    pub remark: Option<String>,
    pub status: YesNo,
    pub created: i64,
    pub updated: Option<i64>,
}
