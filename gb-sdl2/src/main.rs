#![allow(dead_code, unused)]
#![warn(
    // clippy::panic,
    clippy::unwrap_used,
    clippy::all,
    clippy::pedantic,
    clippy::nursery
)]
#![allow(
    clippy::missing_const_for_fn,
    clippy::needless_pass_by_value,
    clippy::missing_errors_doc,
    clippy::match_same_arms
)]

mod front_sdl;
mod logger;

use front_sdl::FrontSDL;
use log::{debug, info, warn};
use logger::Logger;
use std::{io, path::Path};

fn main() {
    let mut front = match FrontSDL::new(gb_core::HardwareType::Dmg) {
        Ok(front) => front,
        Err(err) => {
            println!("[Error] Couldn't create frontSdl: {err}");
            return;
        }
    };
    Logger::init();
    info!(target: "main", "Logger has been initialized");
    debug!(target: "wram", "debuggg");
    info!("hello");
    warn!("careful!");
    let path = Path::new("test-roms/rom.gb");
    //TODO: change moi ca
    // if let Err(err) = front.load_rom(path) {
    //     println!("[Error] Couldn't load {}: {}", path.display(), err);
    //     return;
    // }
    front.run();
}
