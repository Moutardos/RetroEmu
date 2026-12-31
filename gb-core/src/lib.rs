// tmp: pour pas avoir pleins de warnings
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

pub use crate::engine::Engine;

mod cartridge;
mod cpu;
pub mod engine;
mod mmu;
mod ppu;
mod utils;
mod wram;
mod tests;

#[derive(Debug, Clone, Copy)]
pub enum HardwareType {
    Dmg,
    Cgb,
}

