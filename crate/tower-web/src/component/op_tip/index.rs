use std::time::Duration;

use leptos::prelude::*;
use leptos_icons::Icon;
use tower_web_model::{OpTipData, OpTipType, Tipable};

#[component]
pub fn OpTip(content: RwSignal<Option<OpTipData>>) -> impl IntoView {
    view! {
        {move || {
            content
                .get()
                .map(|_| {
                    view! { <OpTipInternal content /> }
                })
        }}
    }
}

#[component]
fn OpTipInternal(content: RwSignal<Option<OpTipData>>) -> impl IntoView {
    set_timeout(
        move || {
            content.set(None);
        },
        Duration::from_millis(10000),
    );
    let tip = content.get_untracked().unwrap();
    view! {
        <div role="alert" class=tip.get_class()>
            <Icon icon=tip.icon() />
            <span>{tip.content.clone()}</span>
        </div>
    }
}

#[derive(Debug, Clone, Copy)]
pub struct OpTiper(pub RwSignal<Option<OpTipData>>);

impl OpTiper {
    pub fn new() -> Self {
        Self(RwSignal::new(None))
    }
}

impl Tipable for OpTiper {
    fn tip<T>(&self, typ: OpTipType, text: T)
    where
        T: Into<String>,
    {
        self.0.set(Some(OpTipData {
            typ,
            class: "".into(),
            content: text.into(),
        }));
    }
}
