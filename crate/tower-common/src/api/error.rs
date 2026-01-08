use std::fmt::Debug;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ApiError {
    ///未认证
    UnAuthorite,
    ///403
    Forbidden,
    ///请求时发生异常
    BadClient,
    ///服务器异常
    ServerError,
    ///tauri 解码错误
    Decoded,
    //自定义异常
    Custom(String),
}
impl ApiError {
    pub fn is_unauthorite(&self) -> bool {
        matches!(self, Self::UnAuthorite)
    }

    pub fn is_forbidden(&self) -> bool {
        matches!(self, Self::Forbidden)
    }

    ///谨慎使用
    pub fn from<T: Debug>(err: T) -> Self {
        ApiError::Custom(format!("{:?}", err))
    }
}
impl ToString for ApiError {
    fn to_string(&self) -> String {
        match self {
            Self::UnAuthorite => "您还没有登陆。".into(),
            Self::Forbidden => "您没有权限访问。".into(),
            Self::BadClient => "请求异常，请检查网络".into(),
            Self::ServerError => "服务器异常了~，请稍后再试".into(),
            Self::Decoded => "程序解码异常。".into(),
            Self::Custom(msg) => msg.to_owned(),
        }
    }
}
