use leptos::{prelude::*, task::spawn_local};
use leptos_icons::Icon;
use tower_web::{
    common::to_href,
    component::{ConfirmDialog, Dialog},
};

use crate::{
    page::{ChangePasswordForm, LoginForm, RegisterForm},
    service::async_logout,
    AppState,
};

#[component]
pub fn Header() -> impl IntoView {
    let app_state = expect_context::<AppState>();
    view! {
        <div class="navbar">
            <div class="navbar-start"></div>
            <div class="navbar-end">
                <Suspense fallback=move || {
                    view! { <span class="loading loading-spinner loading-lg"></span> }
                }>
                    {move || {
                        app_state
                            .logined(|user_info_resp| {
                                match user_info_resp {
                                    Ok(user) => {
                                        let change_password_open = RwSignal::new(false);
                                        let logout_open = RwSignal::new(false);
                                        view! {
                                            <div class="dropdown dropdown-end">
                                                <div
                                                    tabindex="0"
                                                    role="button"
                                                    class="text-white bg-red-500 rounded-xl btn"
                                                >
                                                    <Icon icon=icondata::AiMailOutlined />
                                                    {user.nickname}
                                                </div>
                                                <ul
                                                    tabindex="0"
                                                    class="p-2 w-36 shadow-sm dropdown-content menu bg-base-100 rounded-box z-1"
                                                >
                                                    <li>
                                                        <a on:click=move |_| {
                                                            change_password_open.set(true);
                                                        }>修改密码</a>
                                                    </li>
                                                    <li>
                                                        <a on:click=move |_| {
                                                            logout_open.set(true);
                                                        }>登出</a>
                                                    </li>
                                                </ul>

                                                <Dialog
                                                    title="修改密码"
                                                    open=change_password_open
                                                    class="w-100 max-2xl"
                                                >
                                                    <ChangePasswordForm open=change_password_open />
                                                </Dialog>
                                                <ConfirmDialog
                                                    open=logout_open
                                                    title="登出"
                                                    message="确定登出？"
                                                    on_ok=|| {
                                                        spawn_local(async move {
                                                            async_logout().await.unwrap();
                                                            to_href("/");
                                                        });
                                                    }
                                                />
                                            </div>
                                        }
                                            .into_any()
                                    }
                                    Err(_) => {
                                        let login_open = RwSignal::new(false);
                                        let register_open = RwSignal::new(false);

                                        view! {
                                            <a
                                                class="text-white bg-red-500 rounded-xl btn"
                                                on:click=move |_| {
                                                    login_open.set(true);
                                                }
                                            >
                                                <Icon icon=icondata::AiMailOutlined />
                                                登陆
                                            </a>
                                            <Dialog
                                                title="登陆"
                                                open=login_open
                                                class="w-100 max-2xl"
                                            >
                                                <LoginForm open=login_open register_open />
                                            </Dialog>
                                            <Dialog
                                                title="注册"
                                                open=register_open
                                                class="w-100 max-2xl"
                                            >
                                                <RegisterForm open=register_open />
                                            </Dialog>
                                        }
                                            .into_any()
                                    }
                                }
                            })
                    }}
                </Suspense>

            </div>
        </div>
    }
}
