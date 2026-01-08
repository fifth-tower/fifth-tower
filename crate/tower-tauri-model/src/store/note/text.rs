use serde::{Deserialize, Serialize};
use tower_common::TreeNode;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename = "nt")]
pub struct NoteText {
    #[serde(rename = "t")]
    pub title: String,
    #[serde(rename = "c")]
    pub content: String,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename = "nd")]
pub struct NoteDir {
    pub id: String,
    #[serde(rename = "pid")]
    pub parent_id: Option<String>,
    #[serde(rename = "b")]
    pub label: String,
    pub data: Vec<NoteText>,
    #[serde(rename = "chi")]
    pub children: Vec<NoteDir>,
}

impl NoteDir {
    pub fn add_text(&mut self, text: NoteText) {
        self.data.push(text);
    }

    pub fn remove_text(&mut self, index: usize) {
        self.data.remove(index);
    }

    pub fn update_text(&mut self, index: usize, text: NoteText) {
        if let Some(value) = self.data.get_mut(index) {
            *value = text;
        }
    }
    pub fn new(id: String, parent_id: Option<String>, label: String) -> Self {
        Self {
            id,
            parent_id,
            label,
            data: Vec::new(),
            children: Vec::new(),
        }
    }
}

impl TreeNode for NoteDir {
    fn get_code(&self) -> &String {
        &self.id
    }

    fn get_parent_code(&self) -> &Option<String> {
        &self.parent_id
    }

    fn add_child(&mut self, child: Self) {
        self.children.push(child);
    }

    fn children(&self) -> &Vec<Self> {
        &self.children
    }
    fn children_mut(&mut self) -> &mut Vec<Self> {
        &mut self.children
    }
}
