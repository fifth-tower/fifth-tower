mod init;
pub use init::*;

mod service;
pub(crate) use service::*;

#[cfg(test)]
pub(crate) mod tests {
    use tracing::{subscriber, Level};
    use tracing_subscriber::FmtSubscriber;

    #[cfg(test)]
    pub(crate) fn init_log() {
        let subscriber = FmtSubscriber::builder()
            .with_max_level(Level::DEBUG)
            .finish();
        subscriber::set_global_default(subscriber).expect("setting default subscriber failed");
    }
}
