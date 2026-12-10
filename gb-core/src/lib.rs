// tmp: pour pas avoir pleins de warnings
#![allow(dead_code, unused)]

mod cpu;
mod mmu;
mod ppu;
mod cartridge;
mod wram;

pub struct Emulator {
    mode: EmulatorMode,
    cpu: cpu::Cpu,
    mmu: mmu::Mmu,
}

impl Emulator {
    pub fn new(mode: EmulatorMode) -> Self {
        Self {
            mode,
            cpu: cpu::Cpu::default(),
            mmu: mmu::Mmu::new(EmulatorMode::Dmg),
        }
    }
}

pub enum EmulatorMode {
    Dmg,
    Cgb
}
