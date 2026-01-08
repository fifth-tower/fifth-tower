use leptos::prelude::*;
use leptos_icons::Icon;

#[component]
pub fn Helper(
    #[prop(into, default = "center".into())] direct: Signal<String>,
    #[prop(into, default = "".into())] title: Signal<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class=format!("dropdown dropdown-{}", direct.get_untracked())>
            <div tabindex="0" role="button" class="btn btn-circle btn-ghost btn-xs text-info">
                <Icon icon=icondata::AiInfoCircleOutlined />
            </div>
            <div
                tabindex="0"
                class="w-64 shadow-sm card card-sm dropdown-content bg-base-100 rounded-box z-1"
            >
                <div tabindex="0" class="card-body">
                    <h2 class="card-title">{title.get_untracked()}</h2>
                    <p>{children()}</p>
                </div>
            </div>
        </div>
    }
}
