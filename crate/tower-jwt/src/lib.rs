mod claims;
mod constant;
mod error;
mod jwt_string;
mod principal;
mod secret;
mod token;
mod token_attr;
mod token_util;

pub(crate) use claims::*;
pub(crate) use constant::*;
pub use error::*;
pub use jwt_string::*;
pub use principal::*;
pub use secret::*;
pub use token::*;
pub(crate) use token_attr::*;
pub(crate) use token_util::*;

#[cfg(test)]
pub mod tests {
    use tracing::{subscriber, Level};
    use tracing_subscriber::FmtSubscriber;

    #[test]
    pub fn init_log() {
        let subscriber = FmtSubscriber::builder()
            .with_max_level(Level::DEBUG)
            .finish();
        subscriber::set_global_default(subscriber).expect("setting default subscriber failed");
    }
}
