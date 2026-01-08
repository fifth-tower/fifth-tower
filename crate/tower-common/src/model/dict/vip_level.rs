use serde::{Deserialize, Serialize};

use crate::{dict::DictData, ApiError, ConfigGetter};

#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum VipLevel {
    #[default]
    Vip0,
    Vip1,
    Vip2,
    Vip3,
    Vip4,
    Vip5,
    Vip6,
    Vip7,
    Vip8,
    Vip9,
}
impl VipLevel {
    pub fn all() -> Vec<VipLevel> {
        vec![
            Self::Vip0,
            Self::Vip1,
            Self::Vip2,
            Self::Vip3,
            Self::Vip4,
            Self::Vip5,
            Self::Vip6,
            Self::Vip7,
            Self::Vip8,
            Self::Vip9,
        ]
    }
}
impl ToString for VipLevel {
    fn to_string(&self) -> String {
        format!("{:?}", self)
    }
}

impl TryFrom<String> for VipLevel {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let vip = match value.as_str() {
            "Vip0" => Self::Vip0,
            "Vip1" => Self::Vip1,
            "Vip2" => Self::Vip2,
            "Vip3" => Self::Vip3,
            "Vip4" => Self::Vip4,
            "Vip5" => Self::Vip5,
            "Vip6" => Self::Vip6,
            "Vip7" => Self::Vip7,
            "Vip8" => Self::Vip8,
            "Vip9" => Self::Vip9,
            _ => Self::Vip0,
        };
        Ok(vip)
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub enum VipLevelItem {
    InstanceNum,
    RecordFlowNum,
    RoomPersonNum,
    WishingNum,
}

impl VipLevelItem {
    pub fn message<T>(&self, dict_val: T) -> String
    where
        T: ToString,
    {
        match self {
            VipLevelItem::InstanceNum => {
                format!(
                    "允许同时运行的最大实例数为{}。如需升级，请联系客服。",
                    dict_val.to_string()
                )
            }
            VipLevelItem::RecordFlowNum => format!(
                "允许创建的秘籍数为{}。如需升级，请联系客服。",
                dict_val.to_string()
            ),
            VipLevelItem::RoomPersonNum => format!(
                "允许进入人数为{}。如需升级，请联系客服。",
                dict_val.to_string()
            ),
            VipLevelItem::WishingNum => format!(
                "允许许愿个数为{}。如需升级，请联系客服。",
                dict_val.to_string()
            ),
        }
    }
    pub fn error<T>(&self, dict_val: T) -> ApiError
    where
        T: ToString,
    {
        let tip = self.message(dict_val);
        ApiError::Custom(tip)
    }
    pub fn val(&self, data: &DictData) -> usize {
        match self {
            VipLevelItem::InstanceNum => data.get_value_or(self.to_string(), 1),
            VipLevelItem::RecordFlowNum => data.get_value_or(self.to_string(), 6),
            VipLevelItem::RoomPersonNum => data.get_value_or(self.to_string(), 5),
            VipLevelItem::WishingNum => data.get_value_or(self.to_string(), 8),
        }
    }
}

impl ToString for VipLevelItem {
    fn to_string(&self) -> String {
        format!("{:?}", self)
    }
}
