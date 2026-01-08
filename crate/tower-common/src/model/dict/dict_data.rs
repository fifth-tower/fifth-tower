use serde::{Deserialize, Serialize};

use crate::{ConfigGetter, YesNo};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DictItemData {
    pub name: String,
    pub value: String,
    pub public: YesNo,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DictData {
    pub code: String,
    pub name: String,
    pub public: YesNo,
    pub data: Vec<DictItemData>,
    pub children: Vec<DictData>,
}

impl DictData {
    pub fn new() -> Self {
        Self {
            code: "".to_string(),
            name: "".to_string(),
            public: YesNo::Yes,
            data: vec![],
            children: vec![],
        }
    }

    pub fn set_data(&mut self, values: Vec<DictItemData>) {
        self.data = values;
    }

    pub fn data(&self) -> &Vec<DictItemData> {
        &self.data
    }
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
    pub fn clone_from(&mut self, dict: Self) {
        self.data = dict.data;
        self.children = dict.children;
    }
}

impl DictData {
    pub fn get_dict<T>(&self, code: T) -> DictData
    where
        T: ToString,
    {
        self.visit_children(|config| code.to_string().eq(&config.code), |_| true)
            .unwrap_or(DictData::new())
    }

    pub fn get_public_dicts(&self, code: &str) -> DictData {
        self.visit_children(
            |config| config.public == YesNo::Yes && config.code.eq(code),
            |data| data.public == YesNo::Yes,
        )
        .unwrap_or(DictData::new())
    }

    fn visit_children<F, H>(&self, filter: F, data_filter: H) -> Option<DictData>
    where
        F: Fn(&DictData) -> bool + Clone + Copy,
        H: Fn(&DictItemData) -> bool + Clone + Copy,
    {
        let mut ret = None;
        for config in &self.children {
            if filter(config) {
                let mut config = config.clone();
                config.data = config
                    .data
                    .iter()
                    .filter(|data| data_filter(*data))
                    .cloned()
                    .collect();
                return Some(config);
            }
            ret = config.visit_children(filter, data_filter);
            if ret.is_some() {
                return ret;
            }
        }
        ret
    }

    pub fn add_child(&mut self, child: DictData) {
        self.children.push(child);
    }

    pub fn get_children(&self) -> &Vec<DictData> {
        &self.children
    }
}

impl ConfigGetter for DictData {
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
