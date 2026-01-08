use tower_common::{dict::DictData, hashmap, ApiError, ApiMethod, TowerResource, Urlable};
use tower_config_model::Config;
use tower_reqwest::async_get_and;
use tracing::debug;

///get all configs
pub async fn get_configs(config_server_url: &str, app_name: &str) -> Result<Config, ApiError> {
    let path = TowerResource::Config.url(config_server_url, "/internal");
    debug!("get_configs: (path:{}, app_name:{})", path, app_name);

    // let map = hashmap! {"app_name"=> app_name};
    let map = [("app_name", app_name)];
    async_get_and(&path, &map, None).await
}

///get all configs
pub async fn get_public_configs(
    config_server_url: &str,
    app_name: &str,
) -> Result<Config, ApiError> {
    let path = TowerResource::Config.url(config_server_url, "/public");
    debug!("get_configs: (path:{}, app_name:{})", path, app_name);

    // let map = hashmap! {"app_name"=> app_name};
    let map = [("app_name", app_name)];
    async_get_and(&path, &map, None).await
}

///get dicts by codes
pub async fn get_dict(config_server_url: &str, code: String) -> Result<DictData, ApiError> {
    let path = TowerResource::Dict.url(config_server_url, ApiMethod::List);
    debug!("get_configs: (path:{}, code:{:?})", path, code);

    let map = hashmap! {"dict_code"=> code};
    async_get_and(&path, &map, None).await
}
