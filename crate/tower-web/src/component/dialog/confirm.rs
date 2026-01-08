use leptos::prelude::*;
#[component]
pub fn ConfirmDialogButton(
    #[prop(into)] btn: String,
    #[prop(into, optional)] btn_class: Option<String>,
    #[prop(into)] title: Signal<String>,
    #[prop(into)] message: Signal<String>,
    on_ok: impl Fn() + Send + Sync + 'static,
) -> impl IntoView {
    let btn_class = if btn_class.is_some() {
        btn_class.unwrap()
    } else {
        "".to_string()
    };
    let open = RwSignal::new(false);
    view! {
        <button
            class=format!("btn {}", btn_class)
            on:click=move |ev| {
                ev.stop_propagation();
                open.set(true);
            }
        >
            {btn}
        </button>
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
                <h3 class="text-lg font-bold">{title.get_untracked()}</h3>
                <p class="py-4 text-base">{message.get_untracked()}</p>
                <div class="text-right modal-action">
                    <form method="dialog">
                        <button
                            class="btn"
                            on:click=move |_| {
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
