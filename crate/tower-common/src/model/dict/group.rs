use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Serialize, Deserialize)]
pub enum Group {
    #[default]
    User,
    TowerManagementWebsite,
}

impl ToString for Group {
    fn to_string(&self) -> String {
        format!("{:?}", self)
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub enum GroupItem {}

impl ToString for GroupItem {
    fn to_string(&self) -> String {
        format!("{:?}", self)
    }
}
