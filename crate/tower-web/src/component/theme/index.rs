use leptos::prelude::*;
use tower_web_model::Theme;

#[component]
pub fn ThemeDropdownItem(label: String, value: String) -> impl IntoView {
    view! {
        <input
            type="radio"
            name="theme-dropdown"
            class="justify-start w-full theme-controller btn btn-sm btn-block btn-ghost"
            aria-label=label
            value=value
        />
    }
}

#[component]
pub fn ThemeDropdown(themes: Vec<Theme>, children: Children) -> impl IntoView {
    view! {
        <div class="mb-72 dropdown dropdown-right">
            <div tabindex="0" role="button" class="m-1 btn">
                {children()}
            </div>
            <ul
                tabindex="0"
                class="p-2 w-52 shadow-2xl dropdown-content bg-base-300 rounded-box z-1"
            >
                {themes
                    .into_iter()
                    .map(|theme| {
                        view! { <ThemeDropdownItem label=theme.label() value=theme.value() /> }
                    })
                    .collect_view()}
            </ul>
        </div>
    }
}
