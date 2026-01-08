use serde::{Deserialize, Serialize};
use tower_common::{TreeNode, YesNo};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AddDictReq {
    pub dict_code: String,
    pub dict_name: String,
    pub parent_code: Option<String>,
    pub remark: Option<String>,
    pub status: YesNo,
    pub public: YesNo,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UpdateDictReq {
    pub dict_code: String,
    pub dict_name: String,
    pub parent_code: Option<String>,
    pub remark: Option<String>,
    pub status: YesNo,
    pub public: YesNo,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DictListItem {
    pub dict_code: String,
    pub dict_name: String,
    pub parent_code: Option<String>,
    pub remark: Option<String>,
    pub status: YesNo,
    pub public: YesNo,
    pub created: i64,
    pub updated: Option<i64>,
    pub children: Vec<DictListItem>,
}
impl DictListItem {
    fn new_root() -> Self {
        Self {
            dict_code: "".to_string(),
            dict_name: "".to_string(),
            parent_code: None,
            remark: None,
            status: YesNo::Yes,
            public: YesNo::Yes,
            created: 0,
            updated: None,
            children: vec![],
        }
    }
}

impl TreeNode for DictListItem {
    fn add_child(&mut self, child: Self) {
        self.children.push(child);
    }

    fn get_parent_code(&self) -> &Option<String> {
        &self.parent_code
    }

    fn get_code(&self) -> &String {
        &self.dict_code
    }

    fn to_root(children: Vec<Self>) -> Self {
        let mut root = Self::new_root();
        root.children = children;
        root
    }

    fn children(&self) -> &Vec<Self> {
        &self.children
    }
}
