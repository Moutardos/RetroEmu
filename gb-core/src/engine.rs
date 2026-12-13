use std::{io, path::Path};

use crate::{EmulatorMode, cpu::Cpu, mmu::Mmu};

pub struct Engine {
    mode: EmulatorMode,
    cpu: crate::cpu::Cpu,
    mmu: crate::mmu::Mmu,
}

impl Engine {
    pub fn new(mode: EmulatorMode) -> Self {
        Self {
            mode,
            cpu: crate::cpu::Cpu::after_boot_state(mode),
            mmu: crate::mmu::Mmu::new(EmulatorMode::Dmg),
        }
    }

    pub fn load_rom(&mut self, path: &Path) -> Result<(), io::Error> {
        self.mmu.load_rom(path)
    }

    pub fn run(&mut self) {
        loop {
            self.cpu.step(&mut self.mmu);
        }
    }
}
