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
            cpu: crate::cpu::Cpu::default(),
            mmu: crate::mmu::Mmu::new(EmulatorMode::Dmg),
        }
    }
}
