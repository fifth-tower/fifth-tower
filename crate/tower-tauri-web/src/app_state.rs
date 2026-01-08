use leptos::prelude::*;
use tower_common::{user::UserInfoResp, ApiError};
use tower_tauri_model::PublicAsset;
use tower_web::common::WebResultExt;
use tower_web_model::{OpTipData, OpTipType, Tipable};
use wasm_bindgen::prelude::Closure;

use crate::{
    ipc::FunctionId,
    service::{async_get_auth_user, public::async_get_asset},
};

#[derive(Clone, Copy)]
pub struct AppState {
    pub login_resource: LocalResource<Result<UserInfoResp, ApiError>>,
    pub op_tip: RwSignal<Option<OpTipData>>,
    ///asset_dir:app_dir/resource
    pub public_asset: RwSignal<Option<PublicAsset>>,
}

impl AppState {
    pub fn new() -> Self {
        let login_resource = LocalResource::new(move || async_get_auth_user());
        let op_tip = RwSignal::new(None);
        let public_asset = RwSignal::new(None);
        Self {
            login_resource,
            op_tip,
            public_asset,
        }
    }

    pub fn logined<U, F>(&self, f: F) -> Option<U>
    where
        F: FnOnce(Result<UserInfoResp, ApiError>) -> U,
    {
        self.login_resource.get().as_deref().cloned().map(f)
    }

    ///不能在首页调用
    pub fn public_asset(&self) -> PublicAsset {
        self.public_asset.get_untracked().clone().unwrap()
    }
    ///1 注册login函数
    ///2 加载公共资源
    pub fn startup(self) {
        register_login_fn(self);
        load_public(self);
    }
}

impl Tipable for AppState {
    fn tip<T>(&self, typ: OpTipType, text: T)
    where
        T: Into<String>,
    {
        self.op_tip.set(Some(OpTipData {
            typ,
            class: "".into(),
            content: text.into(),
        }));
    }
}

///注册login函数
fn register_login_fn(state: AppState) {
    let login_fn = Closure::<dyn Fn(String)>::new(move |_: String| {
        state.login_resource.refetch();
    });
    FunctionId::Login.register_func(&login_fn);
    login_fn.forget();
}

///加载公共资源
fn load_public(state: AppState) {
    let public_asset = LocalResource::new(move || async_get_asset());
    Effect::new(move |_| {
        public_asset.apply(&state, |public_asset| {
            state.public_asset.set(Some(public_asset).cloned());
        });
    });
}
