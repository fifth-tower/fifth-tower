use std::{collections::HashMap, future::IntoFuture};

use actix_cors::Cors;
use actix_web::{
    web::{self, ServiceConfig},
    App, Error, HttpServer,
};
use tower_common::{Api, ConfigGetter, DEV_MODE};
use tower_config_model::ConfigKey;
use tracing::{debug, info, Level};

use crate::EnvKey;

pub async fn run_server<Fut, F>(
    _vars: &HashMap<EnvKey, String>,
    init_state: Fut,
    cfg_fn: F,
) -> Result<(), Error>
where
    F: FnOnce(&mut ServiceConfig) + Clone + Send + 'static,
    Fut: IntoFuture,
    Fut::Output: ConfigGetter + Send + Sync + 'static,
{
    tracing_subscriber::fmt()
        .with_max_level(if DEV_MODE { Level::DEBUG } else { Level::INFO })
        .with_test_writer()
        .init();

    let app_state = web::Data::new(init_state.await);
    let addr: String = app_state.get_string(ConfigKey::ListenAddr);
    let allow_origin: String = app_state.get_string(ConfigKey::AllowOrigin);
    let worker_num: usize = app_state.get_value(ConfigKey::WorkerNum);

    info!("Server listening on {}", addr);
    HttpServer::new(move || {
        let allow_origin = allow_origin.clone();
        let cors = Cors::default()
            // .allowed_origin(&allow_origin)
            .allowed_origin_fn(move |origin, _req_head| {
                origin.to_str().map_or(false, |origin| {
                    debug!("visit origin:{}", origin);
                    allow_origin.contains(origin)
                })
            })
            // .allowed_methods(vec!["GET", "POST"])
            // .allowed_headers(vec![http::header::AUTHORIZATION, http::header::ACCEPT])
            // .expose_headers(vec![
            //     http::header::LOCATION,
            //     http::header::CONTENT_TYPE,
            //     http::header::SET_COOKIE,
            // ])
            .allow_any_header()
            .expose_any_header()
            .allow_any_method()
            // .allow_any_origin()
            .max_age(3600);

        App::new()
            .wrap(cors)
            .app_data(app_state.clone())
            .service(web::scope(&Api::Scope.to_string()).configure(cfg_fn.clone()))
    })
    .workers(worker_num)
    .bind(addr)?
    .run()
    .await?;

    Ok(())
}
