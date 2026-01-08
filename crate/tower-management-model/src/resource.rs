use tower_common::Urlable;

pub enum ManagementResource {
    Dict,
    DictItem,
    Config,
    Role,
    Group,
    User,
    UserRole,
    UserApp,
    UserGroup,
    UserVipLevel,
}
impl Urlable for ManagementResource {
    fn scope(&self) -> &str {
        match self {
            Self::Dict => "/management/dict",
            Self::DictItem => "/management/dict_item",
            Self::Config => "/management/config",
            Self::Role => "/management/role",
            Self::Group => "/management/group",
            Self::User => "/management/user",
            Self::UserRole => "/management/user_role",
            Self::UserApp => "/management/user_app",
            Self::UserGroup => "/management/user_group",
            Self::UserVipLevel => "/management/user_vip_level",
        }
    }
}
