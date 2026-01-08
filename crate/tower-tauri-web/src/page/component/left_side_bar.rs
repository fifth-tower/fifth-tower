use leptos::prelude::*;
use leptos_icons::Icon;
use tower_common::App;
use tower_web::{
    common::WebResultExt,
    component::{Dialog, Menu, ThemeDropdownItem},
};
use tower_web_model::{MenuData, MenuShrink, Theme};

use crate::{
    page::component::{AboutMe, FeedBackForm},
    prelude::async_open_tower_url,
    service::user_info::async_get_user_apps,
};

#[component]
pub fn LeftSideBar(
    current_app: App,
    #[prop(into,default="".into())] class: Signal<String>,
    menus: MenuData,
) -> impl IntoView {
    let shrink_checked = RwSignal::new(false);
    let shrink = RwSignal::new(MenuShrink(false));
    provide_context(shrink);

    Effect::watch(
        move || shrink_checked.get(),
        move |checked, _, _| {
            shrink.set(MenuShrink(*checked));
        },
        false,
    );
    let open_feed_back = RwSignal::new(false);
    let open_about_me = RwSignal::new(false);
    view! {
        <div class=move || {
            format!(
                "{} w-24 {} shadow-md menu bg-base-200 rounded-box h-screen relative",
                class.get_untracked(),
                if shrink_checked.get() { "" } else { "lg:w-56" },
            )
        }>
            <Menu data=menus />
            <div class="flex absolute bottom-1 justify-between items-center w-full">
                <div class="dropdown dropdown-hover dropdown-top">
                    <div tabindex="0" role="button" class="m-1 btn btn-ghost btn-circle btn-xs">
                        <Icon icon=icondata::AiSettingOutlined />
                    </div>
                    <ul
                        tabindex="0"
                        class="p-2 w-32 shadow-sm dropdown-content menu bg-base-100 rounded-box z-1"
                    >
                        <li>
                            <a>切换皮肤</a>
                            <ul>
                                {Theme::all()
                                    .into_iter()
                                    .map(|theme| {
                                        view! {
                                            <li>
                                                <ThemeDropdownItem
                                                    label=theme.label()
                                                    value=theme.value()
                                                />
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                        </li>
                        <AppEndpoints current_app />
                        <li>
                            <a on:click=move |_| {
                                open_feed_back.set(true);
                            }>问题与建议</a>
                        </li>
                        <li>
                            <a on:click=move |_| {
                                open_about_me.set(true);
                            }>联系我们</a>
                        </li>
                    </ul>
                </div>
                <input
                    type="checkbox"
                    bind:checked=shrink_checked
                    class="mr-4 toggle toggle-xs sm:max-lg:hidden"
                />
            </div>
        </div>
        <Dialog title="问题与建议" open=open_feed_back class="w-160 max-2xl">
            <FeedBackForm open=open_feed_back />
        </Dialog>
        <Show when=move || open_about_me.get() fallback=|| view! {}>
            <Dialog title="联系我们" open=open_about_me class="w-160 max-2xl">
                <AboutMe />
            </Dialog>
        </Show>
    }
}

#[component]
fn AppEndpoints(current_app: App) -> impl IntoView {
    let app_resource = LocalResource::new(move || async_get_user_apps());
    move || {
        app_resource.to_view_with_error_handler(
            |apps| {
                let menus = App::all_tauri()
                    .iter()
                    .filter_map(|(app, app_name)| {
                        if !apps.contains(app) {
                            return None;
                        }
                        if current_app.eq(app) {
                            return None;
                        }
                        let app = app.clone();
                        Some(view! {
                            <li>
                                <a on:click=move |_| {
                                    leptos::task::spawn_local(async move {
                                        async_open_tower_url(app, "").await;
                                    })
                                }>{app_name.clone()}</a>
                            </li>
                        })
                    })
                    .collect_view();
                if menus.is_empty() {
                    return view! {}.into_any();
                }
                view! {
                    <li>
                        <a>我的应用</a>
                        <ul>{menus}</ul>
                    </li>
                }
                .into_any()
            },
            |_| view! {}.into_any(),
        )
    }
}
