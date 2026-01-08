use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum StoreType {
    Note,
    Password,
}

impl ToString for StoreType {
    fn to_string(&self) -> String {
        format!("{:?}", self)
    }
}
