use leptos::prelude::*;
use serde::de::DeserializeOwned;
use tower_common::ApiError;
use tower_web_model::{OpTipType, Tipable};

pub type WebResult<T> = LocalResource<Result<T, ApiError>>;
pub trait WebResultExt<T> {
    fn apply_with_error_handler<F, M>(self, suscess_handler: F, error_handler: M)
    where
        F: FnOnce(&T),
        M: FnOnce(&ApiError);
    fn to_view_with_error_handler<F, M>(
        self,
        suscess_handler: F,
        error_handler: M,
    ) -> Option<AnyView>
    where
        F: FnOnce(&T) -> AnyView,
        M: FnOnce(&ApiError) -> AnyView;
    fn apply<A, F>(self, app_state: &A, suscess_handler: F)
    where
        F: FnOnce(&T),
        A: Tipable;
    fn to_view<F>(self, suscess_handler: F) -> Option<AnyView>
    where
        F: FnOnce(&T) -> AnyView;
}
impl<T> WebResultExt<T> for WebResult<T>
where
    T: DeserializeOwned + Clone + 'static,
{
    fn apply_with_error_handler<F, M>(self, suscess_handler: F, error_handler: M)
    where
        F: FnOnce(&T),
        M: FnOnce(&ApiError),
    {
        self.get().as_deref().map(|result| match result {
            Ok(data) => suscess_handler(data),
            Err(err) => error_handler(err),
        });
    }

    fn to_view_with_error_handler<F, M>(
        self,
        suscess_handler: F,
        error_handler: M,
    ) -> Option<AnyView>
    where
        F: FnOnce(&T) -> AnyView,
        M: FnOnce(&ApiError) -> AnyView,
    {
        self.get().as_deref().map(|result| match result {
            Ok(data) => suscess_handler(data),
            Err(err) => error_handler(err),
        })
    }

    fn apply<A, F>(self, app_state: &A, suscess_handler: F)
    where
        F: FnOnce(&T),
        A: Tipable,
    {
        self.get().as_deref().map(|result| match result {
            Ok(data) => suscess_handler(data),
            Err(err) => {
                app_state.tip(OpTipType::Error, &err.to_string());
            }
        });
    }

    fn to_view<F>(self, suscess_handler: F) -> Option<AnyView>
    where
        F: FnOnce(&T) -> AnyView,
    {
        self.get().as_deref().map(|result| match result {
            Ok(data) => suscess_handler(data),
            Err(err) => view! { {err.to_string()} }.into_any(),
        })
    }
}
