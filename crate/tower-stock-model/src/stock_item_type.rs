use serde::{Deserialize, Serialize};

///指标类型
#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum StockItemType {
    SupportPrice365,
    PressurePrice365,
}
