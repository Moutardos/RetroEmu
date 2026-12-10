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
            0xC000..=0xCFFF => todo!("implement read wram0"),
            0xD000..=0xDFFF => match self.mode {
                EmulatorMode::Dmg => todo!("implement read wram1"),
                EmulatorMode::Cgb => todo!("implement read wramX (with bank)")
            },
            _ => panic!("Trying to read address {addr:X} from Wram but this address isn't part of it")
        }
    }

    pub fn tick(&mut self) {
        todo!()
    }
}