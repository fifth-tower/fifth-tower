use std::slice::Iter;

pub enum Theme {
    Light,
    Dark,
    CaramelLatte,
    Valentine,
}

impl Theme {
    pub fn value(&self) -> String {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::CaramelLatte => "caramellatte",
            Self::Valentine => "valentine",
        }
        .into()
    }

    pub fn label(&self) -> String {
        match self {
            Self::Light => "白天",
            Self::Dark => "黑夜",
            Self::CaramelLatte => "拿铁",
            Self::Valentine => "玫瑰",
        }
        .into()
    }

    pub fn all() -> Vec<Theme> {
        vec![
            Theme::Light,
            Theme::Dark,
            Theme::CaramelLatte,
            Theme::Valentine,
        ]
    }
}
