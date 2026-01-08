#[derive(Debug, Clone)]
pub enum OpTipType {
    Alert,
    Info,
    Success,
    Warning,
    Error,
}

impl OpTipType {
    fn get_class(&self, class: &str) -> String {
        let cls = match self {
            Self::Alert => "",
            Self::Info => "alert-info",
            Self::Success => "alert-success",
            Self::Warning => "alert-warning",
            Self::Error => "alert-error",
        };
        format!("alert {} {}", cls, class)
    }

    fn icon(&self) -> icondata_core::Icon {
        match self {
            Self::Alert => icondata::AiExclamationCircleOutlined,
            Self::Info => icondata::AiInfoCircleOutlined,
            Self::Success => icondata::AiCheckCircleOutlined,
            Self::Warning => icondata::AiWarningOutlined,
            Self::Error => icondata::AiCloseCircleOutlined,
        }
    }
}

pub trait Tipable {
    fn tip<T>(&self, typ: OpTipType, text: T)
    where
        T: Into<String>;

    fn info<T>(&self, text: T)
    where
        T: Into<String>,
    {
        self.tip(OpTipType::Info, text);
    }
    fn success<T>(&self, text: T)
    where
        T: Into<String>,
    {
        self.tip(OpTipType::Success, text);
    }
    fn warning<T>(&self, text: T)
    where
        T: Into<String>,
    {
        self.tip(OpTipType::Warning, text);
    }
    fn error<T>(&self, text: T)
    where
        T: Into<String>,
    {
        self.tip(OpTipType::Error, text);
    }
}

#[derive(Debug, Clone)]
pub struct OpTipData {
    pub typ: OpTipType,
    pub class: String,
    pub content: String,
}

impl OpTipData {
    pub fn get_class(&self) -> String {
        self.typ.get_class(&self.class)
    }

    pub fn icon(&self) -> icondata_core::Icon {
        self.typ.icon()
    }
}
