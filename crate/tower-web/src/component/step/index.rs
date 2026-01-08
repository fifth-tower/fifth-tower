use leptos::prelude::*;
use tower_web_model::StepEnum;

#[component]
pub fn Step<S, T>(
    #[prop(into)] step: RwSignal<T>,
    labels: Vec<S>,
    #[prop(into,default="".into())] class: String,
) -> impl IntoView
where
    S: Into<String> + Clone + Send + 'static,
    T: StepEnum + Clone + Send + Sync + 'static,
{
    view! {
        <ul class=format!(
            "w-full steps {}",
            class,
        )>
            {move || {
                let now = step.get().current();
                labels
                    .iter()
                    .enumerate()
                    .map(|(index, label)| {
                        let class = if now - 1 >= index { "step step-primary" } else { "step" };
                        view! { <StepLi class=class label=label.clone().into() /> }
                    })
                    .collect_view()
            }}
        </ul>
    }
}

#[component]
fn StepLi(#[prop(into)] label: String, #[prop(into)] class: String) -> impl IntoView {
    view! { <li class=class>{label}</li> }
}
