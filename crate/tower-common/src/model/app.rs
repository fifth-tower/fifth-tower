use std::str::FromStr;

use serde::{Deserialize, Serialize};
use tower_web_model::Labelable;

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum App {
    TowerServer,
    TowerWebsite,
    TowerTauri,
    TowerChessWebsite,
    TowerBoxServer,
    TowerManagementWebsite,
    TowerStockWebsite,
    TowerStockServer,
    TowerScriptWebsite,
    TowerScriptServer,
    TowerProjectWebsite,
    TowerProjectServer,
}

impl Labelable for App {
    fn label(&self) -> String {
        self.to_string()
    }
}

impl App {
    pub fn all() -> Vec<Self> {
        vec![
            Self::TowerBoxServer,
            Self::TowerWebsite,
            Self::TowerChessWebsite,
            Self::TowerManagementWebsite,
            Self::TowerServer,
            Self::TowerTauri,
            Self::TowerStockWebsite,
            Self::TowerStockServer,
            Self::TowerScriptWebsite,
            Self::TowerScriptServer,
            Self::TowerProjectWebsite,
            Self::TowerProjectServer,
        ]
    }

    pub fn all_tauri() -> Vec<(Self, String)> {
        vec![
            (Self::TowerManagementWebsite, "系统管理".into()),
            (Self::TowerStockWebsite, "股票助手".into()),
            (Self::TowerScriptWebsite, "轻松脚本".into()),
            (Self::TowerProjectWebsite, "第五塔灵".into()),
        ]
    }
}

impl ToString for App {
    fn to_string(&self) -> String {
        format!("{:?}", self)
    }
}
impl FromStr for App {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "TowerServer" => Ok(Self::TowerServer),
            "TowerWebsite" => Ok(Self::TowerWebsite),
            "TowerTauri" => Ok(Self::TowerTauri),
            "TowerChessWebsite" => Ok(Self::TowerChessWebsite),
            "TowerBoxServer" => Ok(Self::TowerBoxServer),
            "TowerManagementWebsite" => Ok(Self::TowerManagementWebsite),
            "TowerStockWebsite" => Ok(Self::TowerStockWebsite),
            "TowerStockServer" => Ok(Self::TowerStockServer),
            "TowerScriptWebsite" => Ok(Self::TowerScriptWebsite),
            "TowerScriptServer" => Ok(Self::TowerScriptServer),
            "TowerProjectWebsite" => Ok(Self::TowerProjectWebsite),
            "TowerProjectServer" => Ok(Self::TowerProjectServer),
            _ => Err(format!("未知app:{}", s)),
        }
    }
}

impl TryFrom<String> for App {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        App::from_str(&value)
    }
}
