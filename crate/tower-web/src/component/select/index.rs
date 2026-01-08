use leptos::{logging::log, prelude::*};
use tower_web_model::Labelable;

#[component]
pub fn TowerSelect<F>(
    #[prop(into,default="".into())] class: Signal<String>,
    values: Vec<F>,
    selected: RwSignal<F>,
    #[prop(into, optional)] placeholder: Option<String>,
) -> impl IntoView
where
    F: TryFrom<String> + ToString + Labelable + Eq + Clone + Send + Sync + 'static,
    <F as TryFrom<String>>::Error: std::fmt::Debug,
{
    view! {
        <select
            class=format!("select {}", class.get_untracked())
            on:change:target=move |ev| {
                selected.set(ev.target().value().try_into().unwrap());
            }
            prop:value=move || selected.get().to_string()
        >
            {placeholder
                .and_then(|placeholder| {
                    Some(
                        view! {
                            <option disabled selected>
                                {placeholder}
                            </option>
                        },
                    )
                })}
            {values
                .into_iter()
                .map(|value| {
                    view! {
                        <option
                            value=value.to_string()
                            selected=move || { value.eq(&selected.get()) }
                        >
                            {value.label()}
                        </option>
                    }
                })
                .collect_view()}
        </select>
    }
}
