use leptos::{prelude::*, task::spawn_local};
use leptos_use::watch_debounced;
use tower_common::{
    social::{FavoriteReq, TargetType},
    ApiError, ApiMethod, App, TowerResource, Urlable,
};
use tower_web::component::RatingOne;

use crate::service::http::async_http_and;

#[component]
pub fn FavoriteButton(
    #[prop(into)] target_id: Signal<String>,
    target_type: TargetType,
    favorited: bool,
) -> impl IntoView {
    let favorited = RwSignal::new(favorited);
    let _ = watch_debounced(
        move || favorited.get(),
        move |val, _, _| {
            let req = FavoriteReq {
                target_id: target_id.get_untracked(),
                target_type: target_type.into(),
            };
            if *val {
                spawn_local(async move {
                    let _: Result<(), ApiError> = async_http_and(
                        App::TowerServer,
                        "post",
                        &TowerResource::Favorite.path(""),
                        req,
                    )
                    .await;
                });
            } else {
                spawn_local(async move {
                    let _: Result<(), ApiError> = async_http_and(
                        App::TowerServer,
                        "delete",
                        &TowerResource::Favorite.path(ApiMethod::DeleteMany),
                        req,
                    )
                    .await;
                });
            }
        },
        500.0,
    );

    view! {
        <RatingOne
            name=format!("favorite-{}", target_id.get_untracked())
            checked=favorited
            on:click=move |_| {
                favorited.set(!favorited.get_untracked());
            }
        />
    }
}
