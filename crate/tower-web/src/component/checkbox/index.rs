use std::collections::HashSet;
use std::hash::Hash;

use leptos::prelude::*;
use tower_web_model::Labelable;

#[component]
pub fn Checkbox<F>(
    #[prop(into,default="label".into())] class: String,
    #[prop(into)] name: String,
    #[prop(into)] value: Signal<F>,
    checked: RwSignal<HashSet<F>>,
    #[prop(into, default = true)] multi: bool,
) -> impl IntoView
where
    F: Labelable + ToString + Eq + Hash + Clone + Send + Sync + 'static,
{
    view! {
        <label class=class>
            <input
                name=name
                type="checkbox"
                on:input:target=move |ev| {
                    let checked_value = ev.target().checked();
                    if checked_value {
                        checked
                            .update(|values| {
                                if !multi {
                                    values.clear();
                                }
                                values.insert(value.get_untracked());
                            });
                    } else {
                        checked
                            .update(|values| {
                                values.remove(&value.get_untracked());
                            });
                    }
                }
                prop:checked=move || { checked.get().contains(&value.get_untracked()) }
                class="checkbox"
            />
            {value.get_untracked().label()}
        </label>
    }
}

#[component]
pub fn Checkboxs<F>(
    #[prop(into,default="label".into())] class: Signal<String>,
    #[prop(into)] name: Signal<String>,
    values: Vec<F>,
    checked: RwSignal<HashSet<F>>,
    #[prop(into, default = true)] multi: bool,
) -> impl IntoView
where
    F: Labelable + ToString + Eq + Hash + Clone + Send + Sync + 'static,
{
    values
        .into_iter()
        .map(|app| {
            view! { <Checkbox name=name.get_untracked() class=class.get_untracked() value=app checked multi /> }
        })
        .collect_view()
}
