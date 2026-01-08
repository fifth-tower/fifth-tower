pub const ACCESS_TOKEN: &str = "access_token";
pub const TARGET: &str = "target";
pub const COMMON_TITLE: &str = "第五塔，来找属于你的秘籍吧";
pub const INVALID_REQUEST: &str = "大侠，您好。";
pub const DB_ERROR: &str = "数据处理异常";
pub const API_ERROR: &str = "API异常";

#[cfg(not(feature = "dev"))]
pub const DEV_MODE: bool = false;

#[cfg(feature = "dev")]
pub const DEV_MODE: bool = true;
