use leptos::{prelude::*, task::spawn_local};
use tower_common::{bincode_encode, user::ChangePasswordReq};
use tower_web::component::OpTip;
use tower_web_model::{OpTipData, OpTipType, Tipable};

use crate::{service::async_change_password, AppState};

#[component]
pub fn ChangePasswordForm(open: RwSignal<bool>) -> impl IntoView {
    let app_state = expect_context::<AppState>();
    let form = ChangePasswordFormData::new();
    let op_tip = RwSignal::new(None);
    view! {
        <form on:submit=move |ev| {
            ev.prevent_default();
            if !form.password_valid() {
                op_tip
                    .set(
                        Some(OpTipData {
                            typ: OpTipType::Warning,
                            class: "".into(),
                            content: "两次输入的新密码不一致".into(),
                        }),
                    );
                return;
            }
            let data = form.to_data();
            spawn_local(async move {
                let resp = async_change_password(data).await;
                match resp {
                    Ok(_) => {
                        app_state.tip(OpTipType::Success, "修改密码成功");
                        open.set(false);
                    }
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
                <label class="label">密码</label>
                <input
                    type="password"
                    class="w-full input validator"
                    minlength="6"
                    required
                    bind:value=form.password
                />
                <p class="validator-hint">必须输入</p>
                <label class="label">新密码</label>
                <input
                    type="password"
                    class="w-full input validator"
                    minlength="6"
                    maxlength="16"
                    pattern="^(?=.*\\d)(?=.*[a-zA-Z])(?=.*[^\\da-zA-Z\\s]).{6,16}$"
                    required
                    bind:value=form.new_password
                />
                <p class="validator-hint">"至少包含字母、数字、特殊字符，6~16位"</p>
                <label class="label">重复新密码</label>
                <input
                    type="password"
                    class="w-full input validator"
                    minlength="6"
                    maxlength="16"
                    pattern="^(?=.*\\d)(?=.*[a-zA-Z])(?=.*[^\\da-zA-Z\\s]).{6,16}$"
                    required
                    bind:value=form.new_password2
                />
                <p class="validator-hint">"至少包含字母、数字、特殊字符，6~16位"</p>
                <OpTip content=op_tip />
                <button class="mt-4 btn btn-neutral" type="submit">
                    确定
                </button>
            </fieldset>
        </form>
    }
}

struct ChangePasswordFormData {
    password: RwSignal<String>,
    new_password: RwSignal<String>,
    new_password2: RwSignal<String>,
}
impl ChangePasswordFormData {
    fn new() -> Self {
        Self {
            password: RwSignal::new("".into()),
            new_password: RwSignal::new("".into()),
            new_password2: RwSignal::new("".into()),
        }
    }
    fn password_valid(&self) -> bool {
        let password = self.new_password.get_untracked();
        let password2 = self.new_password2.get_untracked();
        !password.is_empty() && password == password2
    }
    fn to_data(&self) -> ChangePasswordReq {
        let password = self.password.get_untracked();
        let new_password = self.new_password.get_untracked();
        ChangePasswordReq {
            password: bincode_encode(password),
            new_password: bincode_encode(new_password),
        }
    }
}
