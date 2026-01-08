use js_sys::{wasm_bindgen::JsValue, Date};

/// the number of milliseconds elapsed since January 1, 1970 00:00:00 UTC.
pub fn now() -> f64 {
    Date::now()
}
pub fn now_and_default() -> String {
    from_secs_and_default(Date::now() as i64 / 1000)
}
pub fn now_and(format: &str) -> String {
    from_secs_and(Date::now() as i64 / 1000, format)
}

pub fn current() -> Date {
    Date::new_0()
}
pub fn from_mills(mills: f64) -> Date {
    Date::new(&JsValue::from_f64(mills))
}

pub fn from_secs_and_default(secs: i64) -> String {
    let format = "yyyy-mm-dd hh:mi:ss";
    from_mills_and((secs * 1000) as f64, format)
}

pub fn from_secs_and(secs: i64, format: &str) -> String {
    from_mills_and((secs * 1000) as f64, format)
}

///format: yyyy mm dd hh mi ss
pub fn from_mills_and(mills: f64, format: &str) -> String {
    let date = from_mills(mills);
    let to = |val: u32| {
        if val < 10 {
            format!("0{}", val)
        } else {
            format!("{}", val)
        }
    };
    format
        .replace("yyyy", &to(date.get_full_year()))
        .replace("mm", &to(date.get_month() + 1))
        .replace("dd", &to(date.get_date()))
        .replace("hh", &to(date.get_hours()))
        .replace("mi", &to(date.get_minutes()))
        .replace("ss", &to(date.get_seconds()))
}
