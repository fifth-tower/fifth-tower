#[macro_export]
macro_rules! public_config_api {
    () => {
        use actix_web::{get, post, web, Error, HttpResponse};
        use tower::common::{ConfigGetter, TowerResource, Urlable};
        use tower::server_lib::{to_resp, TowerPrincipal, TransferExt};

        use crate::StateEx;

        #[get("/configs")]
        pub async fn get_public_configs(state: StateEx) -> Result<HttpResponse, Error> {
            let config = state.config.lock().unwrap();
            to_resp::<_>(Ok(config.get_publics()))
        }

        #[get("/config/{key}")]
        pub async fn get_public_config_by_key(
            state: StateEx,
            key: web::Path<String>,
        ) -> Result<HttpResponse, Error> {
            let config = state.config.lock().unwrap();
            to_resp::<_>(Ok(config.get_publics().get(&key)))
        }

        #[post("/sync")]
        pub async fn sync(
            state: StateEx,
            _principal: TowerPrincipal,
        ) -> Result<HttpResponse, Error> {
            state.refresh_config().await.into_resp()
        }

        pub(crate) fn config(cfg: &mut web::ServiceConfig) {
            cfg.service(
                web::scope(TowerResource::Public.scope())
                    .service(get_public_configs)
                    .service(get_public_config_by_key)
                    .service(sync),
            );
        }
    };
}

#[macro_export]
macro_rules! wrap_config_impl {
    ($class:ident) => {
        impl ConfigGetter for $class {
            fn get<T>(&self, name: T) -> Option<String>
            where
                T: ToString,
            {
                self.config().get(name)
            }

            fn get_string<T>(&self, name: T) -> String
            where
                T: ToString,
            {
                self.config().get_string(name)
            }

            fn get_value<T, V>(&self, name: T) -> V
            where
                T: ToString,
                V: std::str::FromStr,
                <V as std::str::FromStr>::Err: std::fmt::Debug,
            {
                self.config().get_value(name)
            }

            fn get_value_or<T, V>(&self, name: T, default: V) -> V
            where
                T: ToString,
                V: std::str::FromStr + Clone,
                <V as std::str::FromStr>::Err: std::fmt::Debug,
            {
                self.config().get_value_or(name, default)
            }
        }
    };
}
