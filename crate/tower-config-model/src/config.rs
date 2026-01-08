use serde::{Deserialize, Serialize};
use tower_common::{ConfigGetter, YesNo};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ConfigData {
    pub name: String,
    pub value: String,
    pub public: YesNo,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    data: Vec<ConfigData>,
}

impl Config {
    pub fn new() -> Self {
        Self { data: vec![] }
    }

    pub fn set_data(&mut self, values: Vec<ConfigData>) {
        self.data = values;
    }

    pub fn data(&self) -> Vec<ConfigData> {
        self.data.clone()
    }
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
    pub fn get_publics(&self) -> Config {
        let mut config = Config::new();
        config.set_data(
            self.data
                .iter()
                .filter(|c| c.public == YesNo::Yes)
                .cloned()
                .collect(),
        );
        config
    }
}

impl ConfigGetter for Config {
    fn get<T>(&self, name: T) -> Option<String>
    where
        T: ToString,
    {
        self.data
            .iter()
            .find(|d| d.name == name.to_string())
            .map(|d| d.value.clone())
    }
}
