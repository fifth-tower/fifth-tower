pub(crate) mod codee;
pub use codee::*;

mod util;
pub use util::*;

mod holder;
pub use holder::*;

pub(crate) mod api;
pub use api::*;

mod model;
pub use model::*;

mod constant;
pub use constant::*;

mod macros;

pub(crate) mod config_getter;
pub use config_getter::*;

pub mod prelude;

mod args;
pub use args::*;

#[cfg(test)]
mod tests {
    use tracing::{subscriber, Level};
    use tracing_subscriber::FmtSubscriber;

    #[test]
    fn init_log() {
        let subscriber = FmtSubscriber::builder()
            .with_max_level(Level::DEBUG)
            .finish();
        subscriber::set_global_default(subscriber).expect("setting default subscriber failed");
    }
}
