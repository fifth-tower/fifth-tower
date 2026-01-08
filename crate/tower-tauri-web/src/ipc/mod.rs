use wasm_bindgen::prelude::*;

mod plugin;
pub use plugin::*;

mod resp;
pub use resp::*;

#[wasm_bindgen]
extern "C" {
    // invoke without arguments
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name = invoke)]
    pub async fn invoke_without_args(cmd: &str) -> JsValue;

    // invoke with arguments (default)
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    pub async fn invoke(cmd: &str, args: JsValue) -> JsValue;

    // invoke with arguments (default)
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    pub fn convertFileSrc(path: &str) -> JsValue;

    // invoke without arguments
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name = invoke)]
    #[wasm_bindgen(catch)]
    pub async fn try_invoke_without_args(cmd: &str) -> Result<JsValue, JsValue>;

    // invoke with arguments (default)
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name = invoke)]
    #[wasm_bindgen(catch)]
    pub async fn try_invoke(cmd: &str, args: JsValue) -> Result<JsValue, JsValue>;
}

#[wasm_bindgen(
    inline_js = "export function register_func(module, func) { window[\"__\"+module]=func; }"
)]
extern "C" {
    pub fn register_func(funtion_id: String, func: &Closure<dyn Fn(String)>);

    #[wasm_bindgen(js_name = register_func)]
    pub fn register_func_2(funtion_id: String, func: &Closure<dyn Fn(String, String)>);
}
#[wasm_bindgen(
    inline_js = "export function register_func_with_pid(module,pid, func) { window[\"__\"+module+\"_\"+pid]=func; }"
)]
extern "C" {
    pub fn register_func_with_pid(funtion_id: String, pid: u32, func: &Closure<dyn Fn(String)>);

    #[wasm_bindgen(js_name = register_func_with_pid)]
    pub fn register_func_2_with_pid(
        funtion_id: String,
        pid: u32,
        func: &Closure<dyn Fn(String, String)>,
    );
}

pub enum FunctionId {
    Login,
}
impl Into<String> for &FunctionId {
    fn into(self) -> String {
        match *self {
            FunctionId::Login => "login".into(),
        }
    }
}
impl FunctionId {
    pub fn register_func(&self, func: &Closure<dyn Fn(String)>) {
        register_func(self.into(), func)
    }
    pub fn register_func_2(&self, func: &Closure<dyn Fn(String, String)>) {
        register_func_2(self.into(), func)
    }
    pub fn register_func_with_pid(&self, pid: u32, func: &Closure<dyn Fn(String)>) {
        register_func_with_pid(self.into(), pid, func)
    }
    pub fn register_func_2_with_pid(&self, pid: u32, func: &Closure<dyn Fn(String, String)>) {
        register_func_2_with_pid(self.into(), pid, func)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_save_flow() {
        let a = serde_json::json!({ "query":1});
        let mut a = vec![1, 2, 3, 4];
        let mut b = a.clone();
        b.reverse();
        println!("{:?}", b);
        a.drain(0..2);
        println!("{:?}", a);
    }
}
