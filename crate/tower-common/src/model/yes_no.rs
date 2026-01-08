use serde::{Deserialize, Serialize};
use tower_web_model::Labelable;

#[derive(Default, Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum YesNo {
    Yes = 0,
    #[default]
    No = 1,
}

impl Labelable for YesNo {
    fn label(&self) -> String {
        match self {
            Self::Yes => "是",
            Self::No => "否",
        }
        .into()
    }
}

impl YesNo {
    pub fn is(&self, val: i16) -> bool {
        Into::<i16>::into(*self) == val
    }
    pub fn val(self) -> i16 {
        self.into()
    }
    pub fn all() -> Vec<Self> {
        vec![Self::Yes, Self::No]
    }
}

impl Into<i16> for YesNo {
    fn into(self) -> i16 {
        self as i16
    }
}

impl TryFrom<i16> for YesNo {
    type Error = String;

    fn try_from(v: i16) -> Result<Self, Self::Error> {
        match v {
            0 => Ok(Self::Yes),
            1 => Ok(Self::No),
            _ => Err(format!("未知value={}", v)),
        }
    }
}

impl ToString for YesNo {
    fn to_string(&self) -> String {
        format!("{:?}", self)
    }
}

impl TryFrom<String> for YesNo {
    type Error = String;

    fn try_from(v: String) -> Result<Self, Self::Error> {
        match v.as_str() {
            "Yes" => Ok(Self::Yes),
            "No" => Ok(Self::No),
            _ => Err(format!("未知value={}", v)),
        }
    }
}
