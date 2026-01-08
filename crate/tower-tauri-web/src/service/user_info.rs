use tower_common::{ApiError, App};

use crate::ipc::try_invoke_for_text_without_args;

pub async fn async_get_user_apps() -> Result<Vec<App>, ApiError> {
    try_invoke_for_text_without_args("get_user_apps").await
}
