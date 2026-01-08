use leptos::prelude::*;

#[component]
pub fn Badge(
    #[prop(into, default = "xs".into())] size: Signal<String>,
    #[prop(into, default = "info".into())] class: Signal<String>,
    #[prop(into)] label: Signal<String>,
) -> impl IntoView {
    view! {
        <span class=format!(
            "badge badge-{} badge-{}",
            size.get_untracked(),
            class.get_untracked(),
        )>{label.get_untracked()}</span>
    }
}
