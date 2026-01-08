use leptos::{logging::log, prelude::*};

#[component]
pub fn Rating(
    #[prop(into)] name: Signal<String>,
    value: RwSignal<i64>,
    #[prop(into, default="".into())] class: Signal<String>,
    #[prop(into, default="bg-orange-400".into())] item_class: Signal<String>,
) -> impl IntoView {
    let values = [1, 2, 3, 4, 5];
    view! {
        <div class=format!(
            "rating {}",
            class.get_untracked(),
        )>
            {move || {
                values
                    .iter()
                    .map(|v| {
                        view! {
                            <RatingItem
                                item_name=name.get_untracked()
                                item_value=*v
                                value
                                class=item_class
                            />
                        }
                    })
                    .collect_view()
            }}
        </div>
    }
}

#[component]
pub fn RatingItem(
    #[prop(into)] item_name: String,
    item_value: i64,
    value: RwSignal<i64>,
    #[prop(into, default="bg-orange-400".into())] class: Signal<String>,
) -> impl IntoView {
    let current_value = RwSignal::new(item_value == value.get_untracked());
    Effect::watch(
        move || current_value.get(),
        move |now, _, _| {
            if *now {
                value.set(item_value);
            }
        },
        false,
    );
    view! {
        <input
            type="radio"
            name=item_name
            class=format!("mask mask-star-2 {}", class.get_untracked())
            aria-label=format!("{} star", item_value)
            bind:checked=current_value
        />
    }
}

#[component]
pub fn RatingPane(
    #[prop(into)] value: Signal<i64>,
    #[prop(into, default="".into())] class: String,
) -> impl IntoView {
    let values = [1, 2, 3, 4, 5];
    view! {
        <div class=format!(
            "rating {}",
            class,
        )>
            {move || {
                values
                    .iter()
                    .map(|v| {
                        view! {
                            <div
                                class="bg-orange-400 mask mask-star-2"
                                aria-label=format!("{} star", v)
                                aria-current=format!("{}", *v == value.get_untracked())
                            ></div>
                        }
                    })
                    .collect_view()
            }}
        </div>
    }
}

#[component]
pub fn RatingOne(
    #[prop(into)] name: Signal<String>,
    checked: RwSignal<bool>,
    #[prop(into, default="".into())] class: Signal<String>,
    #[prop(into, default="bg-red-400".into())] item_class: Signal<String>,
) -> impl IntoView {
    view! {
        <div class=format!("rating {}", class.get_untracked())>
            <input
                type="radio"
                name=name.get_untracked()
                class=format!("mask mask-heart {}", item_class.get_untracked())
                aria-label="1 star"
                prop:checked=checked
            />
        </div>
    }
}
