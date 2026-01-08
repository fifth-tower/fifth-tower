use leptos::{prelude::*, task::spawn_local};
use tower_common::{bincode_encode, user::LoginReq};
use tower_web::common::to_href;
use tower_web::component::OpTip;
use tower_web_model::{OpTipData, OpTipType};

use crate::service::async_login;

#[component]
pub fn LoginForm(open: RwSignal<bool>, register_open: RwSignal<bool>) -> impl IntoView {
    let form = LoginFormData::new();
    let op_tip = RwSignal::new(None);
    view! {
        <form on:submit=move |ev| {
            ev.prevent_default();
            let data = form.to_data();
            spawn_local(async move {
                let resp = async_login(data).await;
                match resp {
                    Ok(_) => to_href("/"),
                    Err(err) => {
                        op_tip
                            .set(
                                Some(OpTipData {
                                    typ: OpTipType::Error,
                                    class: "".into(),
                                    content: err.to_string(),
                                }),
                            );
                    }
                }
            });
        }>
            <fieldset class="p-4 w-full fieldset">
                <label class="label">用户名</label>
                <input
                    type="text"
                    class="w-full input validator"
                    minlength="6"
                    required
                    bind:value=form.username
                />
                <p class="validator-hint">必须输入</p>
                <label class="label">密码</label>
                <input
                    type="password"
                    class="w-full input validator"
                    minlength="6"
                    required
                    bind:value=form.password
                />
                <p class="validator-hint">必须输入</p>
                <OpTip content=op_tip />
                <button class="mt-4 btn btn-neutral" type="submit">
                    确定
                </button>
                <div class="text-right">
                    <button
                        class="btn btn-ghost btn-link btn-xs"
                        on:click=move |_| {
                            open.set(false);
                            register_open.set(true);
                        }
                    >
                        "还没有账号，注册一个"
                    </button>
                </div>
            </fieldset>
        </form>
    }
}

struct LoginFormData {
    username: RwSignal<String>,
    password: RwSignal<String>,
}
impl LoginFormData {
    fn new() -> Self {
        Self {
            username: RwSignal::new("".into()),
            password: RwSignal::new("".into()),
        }
    }
    fn to_data(&self) -> LoginReq {
        let username = self.username.get_untracked();
        let password = self.password.get_untracked();
        LoginReq {
            username: username,
            password: bincode_encode(password),
            device_code: "".to_string(),
        }
    }
}
