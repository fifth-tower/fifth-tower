pub enum ApiMethod {
    ///Get
    List,
    ///Get
    Page,
    ///Count
    Count,
    ///Get
    LoadById(String),
    ///Post
    UpdateById,
    ///Post
    UpdateMany,
    ///Delete
    DeleteById(String),
    ///Delete
    DeleteMany,
    ///Post
    Insert,
    ///Put
    Batch,
    ///method,path
    Custom(String, String),
}

impl ApiMethod {
    pub fn method(&self) -> &str {
        match self {
            Self::List => "get",
            Self::Page => "post",
            Self::Count => "get",
            Self::LoadById(_) => "get",
            Self::UpdateById => "post",
            Self::UpdateMany => "post",
            Self::DeleteById(_) => "delete",
            Self::DeleteMany => "delete",
            Self::Insert => "post",
            Self::Batch => "put",
            Self::Custom(method, _) => method,
        }
    }
}

impl ToString for ApiMethod {
    fn to_string(&self) -> String {
        match self {
            Self::List => "/list".into(),
            Self::Page => "/page".into(),
            Self::Count => "/count".into(),
            Self::LoadById(id) => format!("/{}", id),
            Self::UpdateById => "/one".into(),
            Self::UpdateMany => "/many".into(),
            Self::DeleteById(id) => format!("/{}", id),
            Self::DeleteMany => "/many".into(),
            Self::Insert => "".into(),
            Self::Batch => "".into(),
            Self::Custom(_, url) => url.to_owned(),
        }
    }
}
