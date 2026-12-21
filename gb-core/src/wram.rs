use crate::EmulatorMode;

pub struct Wram {
    mode: EmulatorMode,
    wram: [u8; 0x8000], // DMG: seulement 8Kb, CGB: 32Kb -> bank 0 4Kb + bank 1/7 * 4Kb
    bank: usize,
}

impl Wram {
    pub fn new(mode: EmulatorMode) -> Self {
        Self {
            mode,
            wram: [0; 0x8000],
            bank: 1,
        }
    }

    pub fn read(&self, addr: u16) -> u8 {
        match addr {
            0xC000..=0xCFFF => self.wram[(addr - 0xC000) as usize],
            0xD000..=0xDFFF => match self.mode {
                EmulatorMode::Dmg => self.wram[(addr - 0xC000) as usize],
                EmulatorMode::Cgb => self.wram[(addr - 0xC000) as usize + (self.bank - 1) * 0x1000],
            },
            _ => panic!(
                "Trying to read address {addr:X} from Wram but this address isn't part of it"
            ),
        }
    }

    pub fn write(&mut self, addr: u16, value: u8) {
        match addr {
            0xC000..=0xCFFF => self.wram[(addr - 0xC000) as usize] = value,
            0xD000..=0xDFFF => match self.mode {
                EmulatorMode::Dmg => self.wram[(addr - 0xC000) as usize] = value,
                EmulatorMode::Cgb => {
                    self.wram[(addr - 0xC000) as usize + (self.bank - 1) * 0x1000] = value
                }
            },
            _ => panic!(
                "Trying to write address {addr:X} from Wram but this address isn't part of it"
            ),
        }
    }

    pub fn tick(&mut self) {}
}
