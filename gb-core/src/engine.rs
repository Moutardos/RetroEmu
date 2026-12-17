use std::{io, path::Path};

use crate::{HardwareType, cpu::Cpu, mmu::Mmu};

pub struct Engine {
    mode: HardwareType,
    cpu: crate::cpu::Cpu,
    mmu: crate::mmu::Mmu,
}

// Engine contains the function accesible from front
impl Engine {
    pub fn new(mode: HardwareType) -> Self {
        Self {
            mode,
            cpu: crate::cpu::Cpu::after_boot_state(mode),
            mmu: crate::mmu::Mmu::new(HardwareType::Dmg),
        }
    }
    
    pub fn get_frame_buffer(&self) -> &[u8]
    {
        todo!()
        // Un frame buffer est un vector RGB
        // on traduit donc un vector de palettte 012 en (U8,U8,U8) * resolution
    }
   
    pub fn get_sound(&self) -> &[u8]
    {
        todo!()
        // AUDIO LOIK
    }


    pub fn step(&mut self, input: &[u8])
    {
        // TODO mettre les touches ici
        self.cpu.step(&mut self.mmu);
        // todo!()
    }

    pub fn load_rom(&mut self, path: &Path) -> Result<(), io::Error> {
        self.mmu.load_rom(path)
    }

}
