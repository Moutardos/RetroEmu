use crate::HardwareType;

pub struct Wram {
    mode: HardwareType,
    buffer: Vec<u8>, // DMG: seulement 8Kb, CGB: 32Kb -> bank 0 4Kb + bank 1/7 * 4Kb
    bank: usize,
}

impl Wram {
    pub fn new(mode: HardwareType) -> Self {
        let size = match mode {
            HardwareType::Dmg => 0x2000, // 8KB
            HardwareType::Cgb => 0x8000, // 32Kb
        };
        Self {
            mode,
            buffer: vec![0; size],
            bank: 1,
        }
    }

    pub fn read(&self, addr: u16) -> u8 {
        match addr {
            0xC000..=0xCFFF => self.buffer[(addr - 0xC000) as usize],
            0xD000..=0xDFFF => match self.mode {
                HardwareType::Dmg => self.buffer[(addr - 0xC000) as usize],
                HardwareType::Cgb => {
                    self.buffer[(addr - 0xC000) as usize + (self.bank - 1) * 0x1000]
                }
            },
            _ => panic!(
                "Trying to read address {addr:X} from buffer but this address isn't part of it"
            ),
        }
    }

    pub fn write(&mut self, addr: u16, value: u8) {
        match addr {
            0xC000..=0xCFFF => self.buffer[(addr - 0xC000) as usize] = value,
            0xD000..=0xDFFF => match self.mode {
                HardwareType::Dmg => self.buffer[(addr - 0xC000) as usize] = value,
                HardwareType::Cgb => {
                    self.buffer[(addr - 0xC000) as usize + (self.bank - 1) * 0x1000] = value;
                }
            },
            _ => panic!(
                "Trying to write address {addr:X} from buffer but this address isn't part of it"
            ),
        }
    }

    pub fn tick(&mut self) {}
}
