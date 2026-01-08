use serde::{Deserialize, Serialize};
use tower_common::YesNo;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StockItemReq {
    pub stock_code: String,
    pub item_code: String,
    pub item_value: String,
    pub remark: Option<String>,
    pub status: YesNo,
}
