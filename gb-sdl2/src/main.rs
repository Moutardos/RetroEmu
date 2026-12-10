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

mod audio;
mod input;
mod video;

use gb_core::{engine::Engine, HardwareType};
use sdl2::Sdl;
use std::{io, path::Path};

struct FrontSDL {
    sdl2: Sdl,
    gb: Engine,
    running: bool,
    // TODO key_mapping,
}

impl FrontSDL {
    pub fn new(hardware: HardwareType) -> Result<Self, String> {
        let sdl2 = sdl2::init()?;
        // let engine = Engine::new(hardware)?;
        let gb = Engine::new(hardware);
        Ok(Self {
            sdl2,
            gb,
            running: false,
        })
    }

    pub fn run(&mut self) {
        // TODO: running true?
        self.running = true;

        let frame: &[u8];
        while self.running {
            // TODO: faire le temps pour avoir ~= 1Mhz de frequence
            let input = [0; 8];
            self.gb.step(&input);
            // If 1/60
            // self.draw();
            // TODO: LOIC
            // self.make_sound(self.gb.get_sound());
        }
    }
    pub fn load_rom(&mut self, path: &Path) -> Result<(), io::Error> {
        self.gb.load_rom(path)
    }
}

fn main() {
    //TODO: Alleger le main
    let mut front = match FrontSDL::new(gb_core::HardwareType::Dmg) {
        Ok(front) => front,
        Err(err) => {
            println!("[Error] Couldn't create frontSdl: {err}");
            return;
        }
    };
    let path = Path::new("test-roms/rom.gb");
    //TODO: change moi ca
    if let Err(err) = front.load_rom(path) {
        println!("[Error] Couldn't load {}: {}", path.display(), err);
        return;
    }
    front.run();
}
