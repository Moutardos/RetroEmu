use std::{fs, io, path::Path};

// rom et ram sont des vecteurs parce que leur taille varie en fonction des jeux
pub struct Cartridge {
    rom: Vec<u8>,
    ram: Vec<u8>,
    mbc_type: MbcType,
    rom_bank: usize,
}

pub enum MbcType {
    None,
    Mbc1,
    Mbc2,
    Mbc3,
    Mbc5,
}

impl Cartridge {
    pub fn new(rom: Vec<u8>, ram_size: usize, mbc_type: MbcType) -> Self {
        Self {
            rom,
            ram: vec![0; ram_size],
            mbc_type,
            rom_bank: 1,
        }
    }

    pub fn read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x3FFF => self.rom[addr as usize],
            0x4000..=0x7FFF => self.rom[addr as usize + (self.rom_bank - 1) * 0x4000],
            0xA000..=0xBFFF => self.ram[addr as usize],
            _ => panic!(
                "Trying to read address {addr:X} from Cartridge but this address isn't part of it"
            ),
        }
    }

    pub fn write(&mut self, _addr: u16, _value: u8) {
        todo!("il faut switch de rom bank ici si on write a un certain endroit")
    }

    pub fn tick(&mut self) {}

    pub fn load_file(&mut self, path: &Path) -> Result<(), io::Error> {
        // Ok
        self.rom = fs::read(path)?;
        Ok(())
    }
}
