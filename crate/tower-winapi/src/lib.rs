mod core;
pub(crate) use core::*;

mod set_window_size_by_pid;
pub use set_window_size_by_pid::*;

pub mod keyboard;
pub mod mouse;
mod window_info;
pub use window_info::*;
mod param;
pub use param::*;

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
