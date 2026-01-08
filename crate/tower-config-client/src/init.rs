use clap::Parser;
use tower_common::{bincode_decode, dict::DictData, ApiError, App, TowerArgs};
use tower_config_model::Config;

use crate::{get_configs, get_dict, get_public_configs};

///获取配置信息
pub async fn get_config(app: &App) -> Result<Config, ApiError> {
    let args = TowerArgs::parse();
    let tower_server_url: String = bincode_decode(&args.config);
    get_configs(&tower_server_url, &app.to_string()).await
}
///获取公共配置信息
pub async fn get_public_config(app: &App) -> Result<Config, ApiError> {
    let args = TowerArgs::parse();
    let tower_server_url: String = bincode_decode(&args.config);
    get_public_configs(&tower_server_url, &app.to_string()).await
}

///获取配置信息
pub async fn get_dict_data<T>(code: T) -> Result<DictData, ApiError>
where
    T: Into<String>,
{
    let args = TowerArgs::parse();
    let tower_server_url: String = bincode_decode(&args.config);
    get_dict(&tower_server_url, code.into()).await
}

#[cfg(test)]
mod tests {
    use tower_common::App;

    use crate::{get_config, tests::init_log};

    #[tokio::test]
    async fn it_works() {
        init_log();
        println!("{:?}", get_config(&App::TowerAssitantServer).await);
    }
}
