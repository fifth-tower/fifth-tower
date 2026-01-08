#[derive(Debug, Clone)]
pub struct MenuShrink(pub bool);

#[derive(Debug, Clone)]
pub struct MenuData {
    pub href: String,
    pub icon: icondata_core::Icon,
    pub label: String,
    pub children: Vec<MenuData>,
}
impl MenuData {
    pub fn new(href: &str, label: &str, icon: icondata_core::Icon) -> Self {
        Self {
            href: href.to_string(),
            icon,
            label: label.to_string(),
            children: vec![],
        }
    }
    pub fn add_child_menu(&mut self, menu: MenuData) -> &mut Self {
        self.children.push(menu);
        self
    }
}
