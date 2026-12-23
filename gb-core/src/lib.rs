// tmp: pour pas avoir pleins de warnings
#![allow(dead_code, unused)]
#![warn(
    clippy::panic,
    clippy::unwrap_used,
    clippy::all,
    clippy::pedantic,
    clippy::nursery
)]

pub use crate::engine::Engine;

mod cartridge;
mod cpu;
pub mod engine;
mod mmu;
mod ppu;
mod wram;
mod utils;

#[derive(Debug, Clone, Copy)]
pub enum EmulatorMode {
    Dmg,
    Cgb,
}
