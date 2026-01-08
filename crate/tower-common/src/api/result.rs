use crate::{ApiError, ApiResponse};

pub type ApiResult<R> = Result<R, ApiError>;

pub type ApiResponseResult<R> = Result<ApiResponse<R>, ApiError>;
