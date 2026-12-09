// tmp: pour pas avoir pleins de warnings
#![allow(dead_code, unused)]

mod cpu;
mod mmu;
mod ppu;
mod cartridge;
mod wram;

pub struct Emulator {
    cpu: cpu::Cpu,
    mmu: mmu::Mmu,
}

impl Emulator {
    pub fn new() -> Self {
        Self {
            cpu: cpu::Cpu::default(),
            mmu: mmu::Mmu::new(),
        }
    }
}