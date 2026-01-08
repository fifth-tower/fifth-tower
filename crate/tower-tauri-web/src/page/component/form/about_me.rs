use leptos::prelude::*;
use tower_common::{ApiResult, App, TowerResource, Urlable};
use tower_config_model::GetConfigByKeyQuery;
use tower_tauri_model::{AssitantConfigKey, PublicAsset};
use tower_web::common::WebResultExt;

use crate::{service::http::async_http_without_token_and, AppState};

#[component]
pub fn AboutMe() -> impl IntoView {
    let app_state = expect_context::<AppState>();
    let PublicAsset {
        current_version,
        customer_email,
        customer_wx,
        ..
    } = app_state.public_asset();
    let latest_version_resource = LocalResource::new(async move || {
        let ret: ApiResult<Option<String>> = async_http_without_token_and(
            App::TowerServer,
            "get",
            &TowerResource::Config.path("/key"),
            GetConfigByKeyQuery {
                app_name: App::TowerTauri.to_string(),
                config_key: AssitantConfigKey::LatestVersion.to_string(),
            },
        )
        .await;
        ret
    });
    view! {
        <table class="table">
            <tbody>
                <tr>
                    <th>当前版本</th>
                    <td>{current_version}</td>
                </tr>
                <tr>
                    <th>最新版本</th>
                    <td>
                        <Suspense fallback=move || {
                            view! { <span class="loading loading-spinner"></span> }
                        }>
                            {move || {
                                latest_version_resource
                                    .to_view(|ret| {
                                        view! { {ret.clone().unwrap_or_default()} }.into_any()
                                    })
                            }}
                        </Suspense>
                    </td>
                </tr>
                <tr>
                    <th>客服Email</th>
                    <td>{customer_email}</td>
                </tr>
                <tr>
                    <th>客服微信</th>
                    <td>{customer_wx}</td>
                </tr>
            </tbody>
        </table>
    }
}
