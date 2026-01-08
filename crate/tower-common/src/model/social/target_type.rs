use serde::{Deserialize, Serialize};
#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
pub enum TargetType {
    AssitantZip = 1,
}

impl TryFrom<i16> for TargetType {
    type Error = String;

    fn try_from(value: i16) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::AssitantZip),
            _ => Err(format!("未知的target_type:{}", value)),
        }
    }
}

impl Into<i16> for TargetType {
    fn into(self) -> i16 {
        self as i16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {}
}
