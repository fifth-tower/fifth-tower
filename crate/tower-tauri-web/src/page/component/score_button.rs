use leptos::{prelude::*, task::spawn_local};
use leptos_use::watch_debounced;
use tower_common::{
    social::{ScoreReq, TargetType},
    ApiError, App, TowerResource, Urlable,
};
use tower_web::component::Rating;

use crate::service::http::async_http_and;

#[component]
pub fn ScoreButton(
    #[prop(into)] class: Signal<String>,
    #[prop(into)] target_id: Signal<String>,
    target_type: TargetType,
    #[prop(into, default = 0)] score: i64,
) -> impl IntoView {
    let score = RwSignal::new(score);
    let _ = watch_debounced(
        move || score.get(),
        move |val, _, _| {
            let req = ScoreReq {
                target_id: target_id.get_untracked(),
                target_type: target_type.into(),
                score: *val,
                comment: None,
            };
            spawn_local(async move {
                let _: Result<(), ApiError> = async_http_and(
                    App::TowerServer,
                    "post",
                    &TowerResource::Score.path(""),
                    req,
                )
                .await;
            });
        },
        500.0,
    );

    view! {
        <Rating
            name=format!("score-{}", target_id.get_untracked())
            value=score
            class=format!("rating-xs {}", class.get_untracked())
        />
    }
}
