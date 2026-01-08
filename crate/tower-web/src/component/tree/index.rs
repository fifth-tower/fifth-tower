use leptos::prelude::*;
use tower_common::TreeNode;

#[component]
pub fn TreeNodeLi<T, F, IV>(#[prop(into)] data: Signal<T>, node_inner_render: F) -> impl IntoView
where
    T: TreeNode + Send + Sync + 'static,
    F: Fn(T) -> IV + Clone + Copy + 'static,
    IV: IntoView + 'static,
{
    let data = data.get_untracked();
    if data.children().is_empty() {
        view! { <li>{node_inner_render(data)}</li> }.into_any()
    } else {
        view! {
            <li>
                <ParentNodeInner data node_inner_render />
            </li>
        }
        .into_any()
    }
}

#[component]
fn ParentNodeInner<T, F, IV>(#[prop(into)] data: Signal<T>, node_inner_render: F) -> impl IntoView
where
    T: TreeNode + Send + Sync + 'static,
    F: Fn(T) -> IV + Clone + Copy + 'static,
    IV: IntoView + 'static,
{
    view! {
        <details open>
            <summary>{node_inner_render(data.get_untracked())}</summary>
            <ul>
                {data
                    .get_untracked()
                    .children()
                    .into_iter()
                    .map(|data| {
                        view! { <TreeNodeLi data=data.clone() node_inner_render /> }
                    })
                    .collect_view()}
            </ul>
        </details>
    }
}
