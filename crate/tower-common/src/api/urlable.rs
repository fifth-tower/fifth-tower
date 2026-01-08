use crate::Api;

pub trait Urlable {
    fn scope(&self) -> &str;

    fn path<R>(&self, method: R) -> String
    where
        R: ToString,
    {
        format!(
            "{}{}{}",
            Api::Scope.to_string(),
            self.scope(),
            method.to_string()
        )
    }

    fn url<T, R>(&self, host: T, method: R) -> String
    where
        T: ToString,
        R: ToString,
    {
        format!("{}{}", host.to_string(), self.path(method))
    }
}
