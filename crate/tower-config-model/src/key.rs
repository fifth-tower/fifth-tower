#[derive(Debug)]
pub enum ConfigKey {
    ///startup
    ListenAddr,
    ///startup
    WorkerNum,
    ///startup cors
    AllowOrigin,
    //normal
    DevMode,
    RefreshExpiredDays,
}

impl ToString for ConfigKey {
    fn to_string(&self) -> String {
        format!("{:?}", self)
    }
}
