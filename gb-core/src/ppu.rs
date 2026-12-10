pub struct Ppu {
    vram: [u8; 0x4000], // DMG: seulement 8Kb, CGB: 16Kb et peut switch entre bank 0/1
    bank: usize,
    oam: [u8; 160],
}

impl Ppu {
    pub fn new() -> Self {
        Self {
            vram: [0; 0x4000],
            bank: 0,
            oam: [0; 160],
        }
    }

    pub fn read(&self, addr: u16) -> u8 {
        match addr {
            0x8000..=0x9FFF => todo!("implement read vram"),
            0xFE00..=0xFE9F => todo!("implement read oam"),
            _ => panic!("Trying to read address {addr:X} from Ppu but this address isn't part of it")
        }
    }

    pub fn tick(&mut self) {
        todo!()
    }
}