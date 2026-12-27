use crate::HardwareType;

pub struct Ppu {
    mode: HardwareType,
    vram: [u8; 0x4000], // DMG: seulement 8Kb, CGB: 16Kb et peut switch entre bank 0/1
    bank: usize,
    oam: [u8; 160],
}

impl Ppu {
    pub fn new(mode: HardwareType) -> Self {
        Self {
            mode,
            vram: [0; 0x4000],
            bank: 0,
            oam: [0; 160],
        }
    }

    pub fn read(&self, addr: u16) -> u8 {
        match addr {
            0x8000..=0x9FFF => match self.mode {
                HardwareType::Dmg => self.vram[(addr - 0x8000) as usize],
                HardwareType::Cgb => self.vram[(addr - 0x8000) as usize + self.bank * 0x2000],
            },
            0xFE00..=0xFE9F => self.oam[(addr - 0xFE00) as usize],
            _ => {
                panic!("Trying to read address {addr:X} from Ppu but this address isn't part of it")
            }
        }
    }

    pub fn write(&mut self, addr: u16, value: u8) {
        match addr {
            0x8000..=0x9FFF => match self.mode {
                HardwareType::Dmg => self.vram[(addr - 0x8000) as usize] = value,
                HardwareType::Cgb => {
                    self.vram[(addr - 0x8000) as usize + self.bank * 0x2000] = value;
                }
            },
            0xFE00..=0xFE9F => self.oam[(addr - 0xFE00) as usize] = value,
            _ => panic!(
                "Trying to write address {addr:X} from Ppu but this address isn't part of it"
            ),
        }
    }

    pub fn tick(&mut self) {}
}
