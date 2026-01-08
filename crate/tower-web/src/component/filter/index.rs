use leptos::prelude::*;

#[component]
pub fn Filter(
    #[prop(into, default = "".into())] class: Signal<String>,
    #[prop(into)] name: Signal<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class=format!("filter {}", class.get_untracked())>
            <input
                class="btn filter-reset"
                type="radio"
                name=name.get_untracked()
                aria-label="All"
            />
            {children()}
        </div>
    }
}

#[component]
pub fn FilterItem<F>(
    #[prop(into)] name: Signal<String>,
    value: F,
    checked: RwSignal<F>,
    #[prop(into, default = "".into())] class: Signal<String>,
) -> impl IntoView
where
    F: ToString + PartialEq + Clone + Send + Sync + 'static,
{
    let val = checked.get_untracked() == value;
    let val = RwSignal::new(val);
    let label = value.to_string();

    Effect::watch(
        move || val.get(),
        move |now, _, _| {
            if *now {
                checked.set(value.clone());
            }
        },
        false,
    );
    view! {
        <input
            class=format!("btn {}", class.get_untracked())
            type="radio"
            name=name.get_untracked()
            aria-label=label
            bind:checked=val
        />
    }
}
