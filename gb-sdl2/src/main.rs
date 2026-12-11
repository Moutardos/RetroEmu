use gb_core::Engine;


fn main() {
    let _ = Engine::new(gb_core::EmulatorMode::Dmg);
    println!("Emulator initialized!");

    match sdl2::init() {
        Ok(_) => println!("SDL2 initialized!"),
        Err(e) => println!("SDL2 error: {e}"),
    }
}
