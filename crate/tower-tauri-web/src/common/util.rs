use leptos::prelude::{RwSignal, Set};
use tower_common::ApiError;
use tower_web_model::{OpTipData, OpTipType, Tipable};

pub fn tip_or<T, F>(resp: Result<T, ApiError>, op_tip: RwSignal<Option<OpTipData>>, success: F)
where
    F: FnOnce(T),
{
    match resp {
        Ok(data) => success(data),
        Err(err) => {
            op_tip.set(Some(OpTipData {
                typ: OpTipType::Error,
                class: "".into(),
                content: err.to_string(),
            }));
        }
    }
}

pub fn tip<T, S, F>(resp: Result<T, ApiError>, tiper: &S, success: F)
where
    F: FnOnce(T),
    S: Tipable,
{
    match resp {
        Ok(data) => success(data),
        Err(err) => tiper.error(err.to_string()),
    }
}
