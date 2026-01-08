use leptos::prelude::*;
use leptos_icons::Icon;
use tower_web_model::{MenuData, MenuShrink};

#[component]
pub fn Menu(data: MenuData) -> impl IntoView {
    let active = RwSignal::new(get_default_active(&data));
    view! {
        <ul class="menu">
            <li class="menu-title">
                <a href=data.href rel="external">
                    {data.label}
                </a>
            </li>
            <Menus data=data.children active />
        </ul>
    }
}

#[component]
pub fn Menus(data: Vec<MenuData>, active: RwSignal<String>) -> impl IntoView {
    view! {
        {data
            .into_iter()
            .map(|MenuData { href, icon, label, children }| {
                if children.len() > 0 {
                    view! {
                        <li>
                            <ParentMenuItem icon label />
                            <ul>
                                <Menus data=children active />
                            </ul>
                        </li>
                    }
                        .into_any()
                } else {
                    view! {
                        <li>
                            <MenuItem active label href icon />
                        </li>
                    }
                        .into_any()
                }
            })
            .collect_view()}
    }
}

fn get_default_active(menu: &MenuData) -> String {
    menu.children
        .is_empty()
        .then(|| menu.href.clone())
        .unwrap_or(get_default_active_of_vec(&menu.children))
}

fn get_default_active_of_vec(menu: &Vec<MenuData>) -> String {
    menu.first().map_or("/".to_string(), |m| m.href.clone())
}
#[component]
fn MenuItem(
    active: RwSignal<String>,
    #[prop(into)] href: Signal<String>,
    #[prop(into)] icon: Signal<icondata_core::Icon>,
    #[prop(into)] label: Signal<String>,
) -> impl IntoView {
    let shrink = expect_context::<RwSignal<MenuShrink>>();
    view! {
        {move || {
            if shrink.get().0 {
                view! {
                    <a
                        href=href
                        class=move || {
                            format!(
                                "sm:max-lg:hidden  tooltip tooltip-right {}",
                                to_class_name(active, href),
                            )
                        }
                        data-tip=label
                        on:click=move |_| {
                            active.set(href.get_untracked());
                        }
                    >
                        <Icon icon />
                    </a>
                }
                    .into_any()
            } else {
                view! {
                    <a
                        href=href.get_untracked()
                        class=move || {
                            format!("sm:max-lg:hidden {}", to_class_name(active, href))
                        }
                        on:click=move |_| {
                            active.set(href.get_untracked());
                        }
                    >
                        <Icon icon />
                        {label}
                    </a>
                }
                    .into_any()
            }
        }}
        <a
            href=href
            class=move || {
                format!("lg:hidden tooltip tooltip-right {}", to_class_name(active, href))
            }
            data-tip=label
            on:click=move |_| {
                active.set(href.get_untracked());
            }
        >
            <Icon icon />
        </a>
    }
}
#[component]
fn ParentMenuItem(
    #[prop(into)] icon: Signal<icondata_core::Icon>,
    #[prop(into)] label: Signal<String>,
) -> impl IntoView {
    let shrink = expect_context::<RwSignal<MenuShrink>>();
    view! {
        {move || {
            if shrink.get().0 {
                view! {
                    <a
                        class="tooltip tooltip-right sm:max-lg:hidden"
                        data-tip=label.get_untracked()
                    >
                        <Icon icon />
                    </a>
                }
                    .into_any()
            } else {
                view! {
                    <a class="sm:max-lg:hidden">
                        <Icon icon />
                        {label.get_untracked()}
                    </a>
                }
                    .into_any()
            }
        }}
        <a class="lg:hidden tooltip tooltip-right" data-tip=label.get_untracked()>
            <Icon icon />
        </a>
    }
}

fn to_class_name(active: RwSignal<String>, current: Signal<String>) -> &'static str {
    if active.get().eq(&current.get_untracked()) {
        "menu-active"
    } else {
        ""
    }
}
