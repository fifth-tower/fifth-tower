use wasm_bindgen::{prelude::wasm_bindgen, JsValue};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI_PLUGIN_OPENER__"], js_name = openUrl)]
    pub async fn open_url(url: &str) -> JsValue;

}
