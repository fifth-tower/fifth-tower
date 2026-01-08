///用于sea_orm 构造ActionModel时
#[macro_export]
macro_rules! to_av {
    ($id: expr) => {
        $id.into_active_value()
    };
}
#[macro_export]
macro_rules! unchanged {
    ($id: expr) => {
        ActiveValue::Unchanged($id)
    };
}
#[macro_export]
macro_rules! utc_now {
    () => {
        chrono::Utc::now().timestamp()
    };
}

#[macro_export]
macro_rules! utc_now_av_opt {
    () => {
        Some(chrono::Utc::now().timestamp()).into_active_value()
    };
}

#[macro_export]
macro_rules! utc_now_av {
    () => {
        chrono::Utc::now().timestamp().into_active_value()
    };
}
