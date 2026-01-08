use std::str::FromStr;

pub trait ConfigGetter {
    fn get<T>(&self, name: T) -> Option<String>
    where
        T: ToString;

    fn get_string<T>(&self, name: T) -> String
    where
        T: ToString,
    {
        let var_name = name.to_string();
        self.get(name)
            .expect(&format!("config not exists:{} ", var_name.to_string()))
    }

    fn get_value<T, V>(&self, name: T) -> V
    where
        T: ToString,
        V: FromStr,
        <V as FromStr>::Err: std::fmt::Debug,
    {
        let var_name = name.to_string();
        self.get(name)
            .map(|v| {
                v.parse()
                    .expect(&format!("invalid format: ({}:{})", var_name, v))
            })
            .expect(&format!("var not exists:{} ", var_name.to_string()))
    }

    fn get_value_or<T, V>(&self, name: T, default: V) -> V
    where
        T: ToString,
        V: FromStr + Clone,
        <V as FromStr>::Err: std::fmt::Debug,
    {
        let var_name = name.to_string();
        self.get(name)
            .map(|v| {
                v.parse()
                    .expect(&format!("invalid format: ({}:{})", var_name, v))
            })
            .unwrap_or(default)
    }
}
