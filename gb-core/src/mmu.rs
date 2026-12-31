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
    pub mem: Vec<u8>,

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
            mem: vec![0u8; 0xFFFF + 1],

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

#[repr(u16)]
pub enum HR {
    JOYP = 0xFF00,
    SB = 0xFF01,
    SC = 0xFF02,
    DIV = 0xFF04,
    TIMA = 0xFF05,
    TMA = 0xFF06,
    TAC = 0xFF07,
    IF = 0xFF0F,
    AUD1SWEEP = 0xFF10,
    AUD1LEN = 0xFF11,
    AUD1ENV = 0xFF12,
    AUD1LOW = 0xFF13,
    AUD1HIGH = 0xFF14,
    AUD2LEN = 0xFF16,
    AUD2ENV = 0xFF17,
    AUD2LOW = 0xFF18,
    AUD2HIGH = 0xFF19,
    AUD3ENA = 0xFF1A,
    AUD3LEN = 0xFF1B,
    AUD3LEVEL = 0xFF1C,
    AUD3LOW = 0xFF1D,
    AUD3HIGH = 0xFF1E,
    AUD4LEN = 0xFF20,
    AUD4ENV = 0xFF21,
    AUD4POLY = 0xFF22,
    AUD4GO = 0xFF23,
    AUDVOL = 0xFF24,
    AUDTERM = 0xFF25,
    AUDENA = 0xFF26,
    // FF30 - FF3F : Wave RAM
    LCDC = 0xFF40,
    STAT = 0xFF41,
    SCY = 0xFF42,
    SCX = 0xFF43,
    LY = 0xFF44,
    LYC = 0xFF45,
    DMA = 0xFF46,
    BGP = 0xFF47,
    OBP0 = 0xFF48,
    OBP1 = 0xFF49,
    WY = 0xFF4A,
    WX = 0xFF4B,
    SYS = 0xFF4C,
    SPD = 0xFF4D,
    VBK = 0xFF4F,
    BANK = 0xFF50,
    VdmaSrcHigh = 0xFF51,
    VdmaSrcLow = 0xFF52,
    VdmaDestHigh = 0xFF53,
    VdmaDestLow = 0xFF54,
    VdmaLen = 0xFF55,
    RP = 0xFF56,
    BGPI = 0xFF68,
    BGPD = 0xFF69,
    OBPI = 0xFF6A,
    OBPD = 0xFF6B,
    OPRI = 0xFF6C,
    WBK = 0xFF70,
    PCM12 = 0xFF76,
    PCM34 = 0xFF77,
    IE = 0xFFFF,
}
