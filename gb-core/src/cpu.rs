use crate::{cpu::opcodes::OpCode, mmu::Mmu};

mod registers;
mod opcodes;
mod execute;

// il faudra surement avoir une donnee qui tient compte du cycle actuel -_-
#[derive(Debug, Default)]
pub struct Cpu {
    a: u8, f: u8,
    b: u8, c: u8,
    d: u8, e: u8,
    h: u8, l: u8,
    sp: u16,
    pc: u16,
}

impl Cpu {
    pub fn fetch_op(&mut self, mmu: &mut Mmu) -> OpCode {
        let op = self.fetch_byte(mmu);

        match op {
            0x00 => OpCode::Nop,
            0x01 => {
                let a = self.fetch_byte(mmu) as u16; 
                let b = self.fetch_byte(mmu) as u16; // TODO: faire fonction qui fait ca
                let r16 = a << 8 | b;
                OpCode::Ldr16n16(opcodes::R16::Bc, r16)
            }
            _=> todo!()
        }
    }

    fn fetch_byte(&mut self, mmu: &mut Mmu, ) -> u8 {
        let byte = mmu.read(self.pc);
        self.pc += 1;
        mmu.tick();
        byte
    }

}
