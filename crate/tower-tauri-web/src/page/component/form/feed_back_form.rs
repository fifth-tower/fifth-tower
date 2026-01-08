use leptos::{prelude::*, task::spawn_local};
use tower_common::{user::AddFeedBackReq, ApiError, ApiMethod, App, TowerResource, Urlable};
use tower_web_model::Tipable;

use crate::{service::http::async_http_and, AppState};

#[component]
pub fn FeedBackForm(
    open: RwSignal<bool>,
    #[prop(default=App::TowerTauri.into())] app: Signal<App>,
    #[prop(default="root".into())] module: Signal<String>,
) -> impl IntoView {
    let app_state = expect_context::<AppState>();
    let form = FeedBackFormData::new(app.get_untracked().to_string(), module);
    view! {
        <form on:submit=move |ev| {
            ev.prevent_default();
            let req = form.to_req();
            spawn_local(async move {
                let resp: Result<(), ApiError> = async_http_and(
                        App::TowerServer,
                        "post",
                        &TowerResource::UserFeedBack.path(ApiMethod::Insert),
                        req,
                    )
                    .await;
                open.set(false);
                match resp {
                    Ok(_) => {
                        app_state.info("提交成功。");
                    }
                    Err(err) => {
                        app_state.error(err.to_string());
                    }
                }
            });
        }>
            <fieldset class="p-4 w-full fieldset">
                <label class="label">问题/建议</label>
                <textarea
                    class="w-full textarea validator"
                    minlength="10"
                    maxlength="500"
                    required
                    on:input:target=move |ev| { form.content.set(ev.target().value()) }
                >
                    {move || form.content.get()}
                </textarea>
                <p class="validator-hint">必须输入,10~500位</p>
                <label class="label">联系方式</label>
                <input
                    type="text"
                    class="w-full input validator"
                    maxlength="50"
                    bind:value=form.contact
                />
                <p class="validator-hint">0~50位</p>
                <button class="mt-4 btn btn-neutral" type="submit">
                    确定
                </button>
            </fieldset>
        </form>
    }
}

struct FeedBackFormData {
    app_id: Signal<String>,
    module: Signal<String>,
    content: RwSignal<String>,
    contact: RwSignal<String>,
}
impl FeedBackFormData {
    fn new(app_id: String, module: Signal<String>) -> Self {
        Self {
            app_id: Signal::from(app_id),
            module,
            content: RwSignal::new("".into()),
            contact: RwSignal::new("".into()),
        }
    }
    fn to_req(&self) -> AddFeedBackReq {
        let content = self.content.get_untracked();
        let contact = self.contact.get_untracked();
        let app_id = self.app_id.get_untracked();
        let module = self.module.get_untracked();
        AddFeedBackReq {
            app_id,
            module,
            content,
            contact,
        }
    }
}
