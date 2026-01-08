use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ApiResponse<T> {
    pub code: i32,
    pub message: String,
    pub data: Option<T>,
}

const SUCCESS_CODE: i32 = 0;

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        ApiResponse {
            code: SUCCESS_CODE,
            message: "success".to_string(),
            data: Some(data),
        }
    }

    pub fn error_with_code(code: i32, message: &str) -> Self {
        ApiResponse {
            code,
            message: message.to_string(),
            data: None,
        }
    }
    pub fn error(message: &str) -> Self {
        ApiResponse {
            code: 1,
            message: message.to_string(),
            data: None,
        }
    }

    pub fn is_ok(&self) -> bool {
        self.code == SUCCESS_CODE
    }
    pub fn is_error(&self) -> bool {
        self.code != SUCCESS_CODE
    }
}
