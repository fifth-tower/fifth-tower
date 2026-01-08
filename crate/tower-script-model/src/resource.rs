use tower_common::Urlable;

#[derive(Debug)]
pub enum TowerScriptResource {
    Script,
    ZipLog,
    WishingWall,
}

impl Urlable for TowerScriptResource {
    fn scope(&self) -> &str {
        match self {
            Self::Script => "/script",
            Self::ZipLog => "/zips",
            Self::WishingWall => "/wishing",
        }
    }
}
