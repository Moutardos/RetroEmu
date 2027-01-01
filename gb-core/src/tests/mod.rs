#[cfg(test)]
mod single_step_test;
use std::sync::Once;

fn init_test_logger() {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        let _ = simple_logger::SimpleLogger::new()
            .with_level(log::LevelFilter::Warn)
            .env()
            .init();
    });
}
