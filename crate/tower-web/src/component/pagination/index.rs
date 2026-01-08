use leptos::prelude::*;
use tower_common::Page;

#[component]
pub fn Pagination<T>(value: RwSignal<Page<T>>) -> impl IntoView
where
    T: Clone + Send + Sync + 'static,
{
    move || {
        let value = value.get();
        let pages = value.pages();
        view! {
            <div class="join">
                {(0..pages)
                    .map(|page| {
                        display(pages, page, value.page)
                            .map_or(
                                view! {}.into_any(),
                                |show| {
                                    let page = if show { Some(page) } else { None };
                                    view! { <PaginationButton page current_page=value.page /> }
                                        .into_any()
                                },
                            )
                    })
                    .collect_view()}
            </div>
        }
    }
}

#[component]
fn PaginationButton(page: Option<u64>, current_page: u64) -> impl IntoView {
    page.map_or_else(
        || view! { <button class="join-item btn btn-disabled">...</button> }.into_any(),
        |page| {
            view! {
                <button class=format!(
                    "join-item btn {}",
                    if current_page == page { "btn-active" } else { "" },
                )>{page + 1}</button>
            }
            .into_any()
        },
    )
}

///   when pages>9
///   i<current
///      i<=2           i
///      current<=2     i
///      ~
///        current=i+1  i
///        current=i+2  ..
///        ~            blank
///   current == i      i
///   current+1 == i    i
///   ~
///      i<len-2        
///   	 current+2=i  ..
///        ~            blank
///      ~              i    
pub fn display(pages: u64, page: u64, current: u64) -> Option<bool> {
    if pages < 10 {
        return Some(true);
    }
    if page < current {
        if page < 2 {
            return Some(true);
        }
        if current <= 2 {
            return Some(true);
        }
        if current == page + 1 {
            return Some(true);
        }
        if current == page + 2 {
            return Some(false);
        }
        return None;
    }
    if page == current {
        return Some(true);
    }
    if page == current + 1 {
        return Some(true);
    }
    if page >= pages - 2 {
        return Some(true);
    }
    if page == current + 2 {
        return Some(false);
    }
    return None;
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        // let mut page = PagiantionData::new(10);
        // page.total = 120;
        // for i in 0..page.pages() {
        //     println!("{:?}", display(page.pages(), i, 6));
        // }
    }
}
