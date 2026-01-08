use std::time::Duration;

use leptos::prelude::*;

#[component]
pub fn Welcome(children: ChildrenFn) -> impl IntoView {
    let (visible, set_visible) = signal(false);
    Effect::new(move |_| {
        if !visible.get() {
            set_timeout(
                move || {
                    set_visible.set(true);
                },
                Duration::from_millis(500),
            );
        }
    });
    view! {
        <dialog class="modal" class:modal-open=move || !visible.get()>
            {move || {
                (!visible.get()).then(|| view! { <progress class="w-56 progress"></progress> })
            }}
        </dialog>
        {move || visible.get().then(|| children())}
    }
}
