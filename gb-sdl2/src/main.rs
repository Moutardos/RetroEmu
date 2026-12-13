use std::path::Path;

use gb_core::Engine;


fn main() {
    let _sdl2 = sdl2::init();

    let mut engine = Engine::new(gb_core::EmulatorMode::Dmg);

    let path = Path::new("test-roms/rom.gb");
    match engine.load_rom(path) {
        Ok(()) => {
            println!("{} loaded!\n", path.file_name().unwrap().to_string_lossy());
            engine.run();
        }
        Err(e) => println!("failed to load the rom: {e}"),
    }
}
