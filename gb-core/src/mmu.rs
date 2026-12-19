use std::{io, path::Path};

use crate::{HardwareType, cartridge, ppu, wram};

pub struct Mmu {
    cartridge: cartridge::Cartridge,
    ppu: ppu::Ppu,
    wram: wram::Wram,
    io_reg: [u8; 0x80],
    high_ram: [u8; 0x80 - 1],
    ie: u8,

    #[cfg(test)]
    pub mem: Box<[u8; 0xFFFF + 1]>,

    #[cfg(test)]
    pub cycles: Vec<(Option<u16>, Option<u8>, String)>,
}

impl Mmu {
    pub fn new(mode: HardwareType) -> Self {
        Self {
            cartridge: cartridge::Cartridge::new(Vec::new(), 0, cartridge::MbcType::Mbc1),
            ppu: ppu::Ppu::new(mode),
            wram: wram::Wram::new(mode),
            io_reg: [0; 0x80],
            high_ram: [0; 0x80 - 1],
            ie: 0,

            #[cfg(test)]
            mem: Box::new([0u8; 0xFFFF + 1]),

            #[cfg(test)]
            cycles: Vec::new(),
        }
    }

    pub fn read(&self, addr: u16) -> u8 {
        #[cfg(test)]
        return self.mem[addr as usize];

        match addr {
            0x0000..=0x7FFF => self.cartridge.read(addr),
            0x8000..=0x9FFF => self.ppu.read(addr),
            0xA000..=0xBFFF => self.cartridge.read(addr),
            0xC000..=0xDFFF => self.wram.read(addr),
            0xE000..=0xFDFF => self.wram.read(addr + 0x2000), // echo ram
            0xFE00..=0xFE9F => self.ppu.read(addr),
            0xFEA0..=0xFEFF => todo!("PROHIBITED AREA!!"),
            0xFF00..=0xFF7F => self.io_reg[(addr - 0xFF00) as usize],
            0xFF80..=0xFFFE => self.high_ram[(addr - 0xFF80) as usize],
            0xFFFF => self.ie,
        }
    }

    pub fn write(&mut self, addr: u16, value: u8) {
        #[cfg(test)]
        {
            self.mem[addr as usize] = value;
            return;
        }

        match addr {
            0x0000..=0x7FFF => self.cartridge.write(addr, value),
            0x8000..=0x9FFF => self.ppu.write(addr, value),
            0xA000..=0xBFFF => self.cartridge.write(addr, value),
            0xC000..=0xDFFF => self.wram.write(addr, value),
            0xE000..=0xFDFF => self.wram.write(addr + 0x2000, value), // echo ram
            0xFE00..=0xFE9F => self.ppu.write(addr, value),
            0xFEA0..=0xFEFF => todo!("PROHIBITED AREA!!"),
            0xFF00..=0xFF7F => self.io_reg[(addr - 0xFF00) as usize] = value,
            0xFF80..=0xFFFE => self.high_ram[(addr - 0xFF80) as usize] = value,
            0xFFFF => self.ie = value,
        }
    }

    pub fn tick(&mut self) {
        self.cartridge.tick();
        self.ppu.tick();
        self.wram.tick();
    }

    pub fn load_rom(&mut self, path: &Path) -> Result<(), io::Error> {
        self.cartridge.load_file(path)
    }
}
