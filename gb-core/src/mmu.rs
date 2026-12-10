use crate::{EmulatorMode, cartridge, ppu, wram};

pub struct Mmu {
    cartridge: cartridge::Cartridge,
    ppu: ppu::Ppu,
    wram: wram::Wram,
}

impl Mmu {
    pub fn new(mode: EmulatorMode) -> Self {
        Self {
            cartridge: cartridge::Cartridge::new(&[0; 0x8000], 0, cartridge::MbcType::Mbc1),
            ppu: ppu::Ppu::new(),
            wram: wram::Wram::new(EmulatorMode::Dmg),
        }
    }

    pub fn read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.cartridge.read(addr),
            0x8000..=0x9FFF => self.ppu.read(addr),
            0xA000..=0xBFFF => self.cartridge.read(addr),
            0xC000..=0xDFFF => self.wram.read(addr),
            0xE000..=0xFDFF => self.wram.read(addr + 0x2000), // echo ram
            0xFE00..=0xFE9F => self.ppu.read(addr),
            0xFEA0..=0xFEFF => todo!("PROHIBITED AREA!!"),
            0xFF00..=0xFF7F => todo!("io registers"),
            0xFF80..=0xFFFE => todo!("high ram"),
            0xFFFF => todo!("IE")
        }
    }

    pub fn write(&mut self, _addr: u16, _value: u8) {
        todo!("mmu write")
    }

    pub fn tick(&mut self) {
        self.cartridge.tick();
        self.ppu.tick();
        self.wram.tick();
    }
}