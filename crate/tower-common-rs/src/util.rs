use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fs_extra::file::read_to_string;
use serde::de::DeserializeOwned;
use tower_common::{bincode_decode, bincode_encode, ApiError};
use tracing::error;

/// returns the number of non-leap seconds since the start of 1970 UTC
pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

///将time转为加密字符串
pub fn time_encryt<T>(prefix: T, time: SystemTime) -> String
where
    T: ToString,
{
    let time = time
        .checked_add(Duration::from_secs(36 * 24 * 60 * 60))
        .unwrap();
    let time = format!(
        "{}:{}",
        prefix.to_string(),
        time.duration_since(UNIX_EPOCH).unwrap().as_secs()
    );
    bincode_encode(&Some(time))
}

pub fn read_bin_file<T>(path: &str) -> Result<T, ApiError>
where
    T: DeserializeOwned,
{
    read_to_string(path)
        .as_ref()
        .map(|content| bincode_decode(content))
        .map_err(|err| {
            error!("Failed to decode content: {:?}", err);
            ApiError::Custom("Failed to load content".to_string())
        })
}

pub fn read_file_to_str(path: &str) -> Result<String, ApiError> {
    read_to_string(path).map_err(|err| {
        error!("Failed to decode content: {:?}", err);
        ApiError::Custom("Failed to load content".to_string())
    })
}
