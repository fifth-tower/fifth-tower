use codee::{binary::BincodeSerdeCodec, string::FromToStringCodec};
use leptos::prelude::*;
use leptos_use::storage::use_local_storage;
use serde::Serialize;
use tower_common::{TowerBase64, ACCESS_TOKEN, TARGET};

pub fn to_href(path: &str) {
    location().set_href(path).unwrap();
}

pub fn get_token() -> Option<String> {
    let (read, ..) = use_local_storage::<String, FromToStringCodec>(ACCESS_TOKEN);
    let token = read.get_untracked();
    if token.len() > 0 {
        Some(token)
    } else {
        None
    }
}

pub fn set_local_bin(key: &str, value: &str) {
    let (_, write, ..) = use_local_storage::<String, TowerBase64<BincodeSerdeCodec>>(key);
    write.set(value.to_string());
}
pub fn set_local(key: &str, value: &str) {
    let (_, write, ..) = use_local_storage::<String, FromToStringCodec>(key);
    write.set(value.to_owned());
}

use serde::de::DeserializeOwned;

pub fn get_local_bin<T>(key: &str) -> T
where
    T: Serialize + DeserializeOwned + Clone + Default + PartialEq + Send + Sync + 'static,
{
    let (read, ..) = use_local_storage::<T, TowerBase64<BincodeSerdeCodec>>(key);
    read.get()
}
pub fn get_local(key: &str) -> String {
    let (read, ..) = use_local_storage::<String, FromToStringCodec>(key);
    read.get()
}

pub fn init_local_target() {
    set_local(TARGET, &location().href().unwrap_or_default());
}

pub fn get_local_target() -> String {
    get_local(TARGET)
}
