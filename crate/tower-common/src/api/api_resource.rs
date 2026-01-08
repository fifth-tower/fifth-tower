use crate::Urlable;

pub enum TowerResource {
    Public,
    Auth,
    Config,
    Comment,
    Favorite,
    Like,
    Score,
    Follow,
    Report,
    Dict,
    UserFeedBack,
    UserVipLevel,
}
impl Urlable for TowerResource {
    fn scope(&self) -> &str {
        match self {
            Self::Public => "/public",
            Self::Auth => "/auth",
            Self::Config => "/config",
            Self::Comment => "/social/comment",
            Self::Favorite => "/social/favorite",
            Self::Like => "/social/like",
            Self::Score => "/social/score",
            Self::Follow => "/social/follow",
            Self::Report => "/social/report",
            Self::Dict => "/dict",
            Self::UserFeedBack => "/user/feed_back",
            Self::UserVipLevel => "/user/vip_level",
        }
    }
}
