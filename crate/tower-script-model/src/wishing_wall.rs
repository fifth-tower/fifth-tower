use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddWishingReq {
    pub wishing: String,
    pub bg_color: String,
    pub color: String,
    pub shape: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WishingItemData {
    pub wishing: String,
    pub bg_color: String,
    pub color: String,
    pub shape: String,
}
