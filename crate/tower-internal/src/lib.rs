pub mod prelude;

#[cfg(feature = "tauri-model")]
pub use tower_tauri_model as tauri_model;

#[cfg(feature = "script-model")]
pub use tower_script_model as script_model;

#[cfg(feature = "project-model")]
pub use tower_project_model as project_model;

#[cfg(feature = "common")]
pub use tower_common as common;

#[cfg(feature = "common-rs")]
pub use tower_common_rs as common_rs;

#[cfg(feature = "config-model")]
pub use tower_config_model as config_model;

#[cfg(feature = "config-client")]
pub use tower_config_client as config_client;

#[cfg(feature = "server-lib")]
pub use tower_server_lib as server_lib;

#[cfg(feature = "server-model")]
pub use tower_server_model as server_model;

#[cfg(feature = "server-client")]
pub use tower_server_client as server_model;

#[cfg(feature = "reqwest")]
pub use tower_reqwest as reqwest;

#[cfg(feature = "jwt")]
pub use tower_jwt as jwt;

#[cfg(feature = "web")]
pub use tower_web as web;

#[cfg(feature = "web-hotkey")]
pub use tower_web_hotkey as web_hotkey;

#[cfg(feature = "web-model")]
pub use tower_web_model as web_model;

#[cfg(feature = "tauri-web")]
pub use tower_tauri_web as tauri_web;

#[cfg(feature = "management-model")]
pub use tower_management_model as management_model;

#[cfg(feature = "winapi")]
pub use tower_winapi as winapi;

#[cfg(feature = "enigo")]
pub use tower_enigo as enigo;

#[cfg(feature = "stock-model")]
pub use tower_stock_model as stock_model;

#[cfg(feature = "math")]
pub use tower_math as math;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {}
}
