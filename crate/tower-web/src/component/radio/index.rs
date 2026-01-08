use leptos::prelude::*;

#[component]
pub fn Radio<F>(
    #[prop(into)] name: String,
    value: F,
    #[prop(into)] checked: RwSignal<F>,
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
        <label class="fieldset-label">
            <input type="radio" name=name class="radio validator" bind:checked=val />
            {label}
        </label>
    }
}
