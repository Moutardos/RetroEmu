fn main() {
    let _ = gb_core::Emulator::new(gb_core::EmulatorMode::Dmg);
    println!("Emulator initialized!");

    match sdl2::init() {
        Ok(_) => println!("SDL2 initialized!"),
        Err(e) => println!("SDL2 error: {e}"),
    }
}
