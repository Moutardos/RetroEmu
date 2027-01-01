mod audio;
mod input;
mod video;
use gb_core::{HardwareType, engine::Engine};
use sdl2::Sdl;
use std::{io, path::Path};

pub struct FrontSDL {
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
