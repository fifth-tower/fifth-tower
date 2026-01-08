pub enum Api {
    Scope,
}
impl ToString for Api {
    fn to_string(&self) -> String {
        match self {
            Api::Scope => "/api".into(),
        }
    }
}
