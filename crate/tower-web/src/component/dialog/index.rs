use leptos::prelude::*;
#[component]
pub fn Dialog(
    open: RwSignal<bool>,
    #[prop(into)] title: String,
    #[prop(into,default="w-100 max-3xl".into())] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <dialog class=move || {
            format!("text-left modal {}", if open.get() { "modal-open" } else { "" })
        }>
            <div class=format!("modal-box {}", class)>
                <form method="dialog">
                    <button
                        class="absolute top-2 right-2 btn btn-sm btn-circle btn-ghost"
                        on:click=move |_| {
                            open.set(false);
                        }
                    >
                        "✕"
                    </button>
                </form>
                <h3 class="text-lg font-bold">{title}</h3>
                <p class="py-4 text-base">{children()}</p>
            </div>
        </dialog>
    }
}
#[component]
pub fn ConfirmDialog(
    open: RwSignal<bool>,
    #[prop(into)] title: String,
    #[prop(into)] message: String,
    on_ok: impl Fn() + 'static,
) -> impl IntoView {
    view! {
        <dialog class=move || {
            format!("text-left modal {}", if open.get() { "modal-open" } else { "" })
        }>
            <div class="modal-box">
                <form method="dialog">
                    <button
                        class="absolute top-2 right-2 btn btn-sm btn-circle btn-ghost"
                        on:click=move |_| {
                            open.set(false);
                        }
                    >
                        "✕"
                    </button>
                </form>
                <h3 class="text-lg font-bold">{title}</h3>
                <p class="py-4 text-base">{message}</p>
                <div class="modal-action">
                    <form method="dialog">
                        <button
                            class="btn"
                            on:click=move |ev| {
                                on_ok();
                                open.set(false);
                            }
                        >
                            确定
                        </button>
                    </form>
                </div>
            </div>
        </dialog>
    }
}
