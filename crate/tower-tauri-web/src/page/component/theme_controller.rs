use leptos::{logging::log, prelude::*, task::spawn_local};

#[component]
fn ThemeDropdown(
    label: &'static str,
) -> impl IntoView {
    view! {
        <input
            type="radio"
            name="theme-dropdown"
            class="justify-start w-full theme-controller btn btn-sm btn-block btn-ghost"
            aria-label="Default"
            value="default"
        />
    }
}
