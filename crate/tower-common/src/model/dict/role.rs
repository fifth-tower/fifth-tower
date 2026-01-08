use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Serialize, Deserialize)]
pub enum Role {
    #[default]
    User,
    TowerAdmin,
}

impl ToString for Role {
    fn to_string(&self) -> String {
        format!("{:?}", self)
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub enum RoleItem {}

impl ToString for RoleItem {
    fn to_string(&self) -> String {
        format!("{:?}", self)
    }
}
