use crate::{ipc::convertFileSrc, AppState};
use leptos::prelude::*;
use tower_common::{bincode_dec, ApiResult};

///将图片路径转为asset路径
pub fn to_asset(image_path: &str) -> String {
    let app_state = expect_context::<AppState>();
    let public_asset = app_state.public_asset();

    convertFileSrc(&format!("{}{}", public_asset.app_dir, image_path,))
        .as_string()
        .unwrap_or_default()
}

pub fn to_avatar(avatar: i16) -> String {
    // let avatar = format!("/asset/avatar/{}.webp", avatar);
    // to_asset(&avatar)
    format!("/public/avatar/{}.webp", avatar)
}

pub fn to_room_url(room_key: &str) -> ApiResult<String> {
    let app_state = expect_context::<AppState>();
    let public_asset = app_state.public_asset();

    bincode_dec(room_key).map(|room_key: String| format!("{}{}", public_asset.box_server, room_key))
}
