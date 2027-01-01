use log::{LevelFilter, SetLoggerError};
use simple_logger::SimpleLogger;
use time::macros::format_description;
/// Simply using `SimpleLogger` for now, just a quick wrapper
/// You can select the log level via
/// `RUST_LOG` = \
///             ERROR
///             WARNING
///             INFO
///             DEBUG
pub struct Logger;

impl Logger {
    /// Default the level to Info
    pub fn init() -> Result<Self, SetLoggerError> {
        SimpleLogger::new()
            .with_level(LevelFilter::Info)
            .env()
            .with_timestamp_format(format_description!(
                "[year]-[month]-[day] [hour]:[minute]:[second]"
            ))
            .init()?;
        Ok(Self)
    }
    /// Update the global log
    pub fn set_level(level: LevelFilter) {
        log::set_max_level(level);
    }
    /// Returns the currently active max log level.
    pub fn level() -> LevelFilter {
        log::max_level()
    }
}
