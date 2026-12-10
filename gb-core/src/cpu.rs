use crate::{cpu::opcodes::{OpCode, R8, R16}, mmu::Mmu};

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
    fn tick(&mut self, mmu: &mut Mmu) {
        mmu.tick();
    }

    fn read_mem(&mut self, mmu: &mut Mmu, addr: u16) -> u8 {
        let value = mmu.read(addr);
        self.tick(mmu);
        value
    }

    fn write_mem(&mut self, mmu: &mut Mmu, addr: u16, value: u8) {
        mmu.write(addr, value);
        self.tick(mmu);
    }

    pub fn fetch_op(&mut self, mmu: &mut Mmu) -> OpCode {
        let op = self.fetch_byte(mmu);

        match op {
            0x00 => OpCode::Nop,
            0x01 => OpCode::LdR16N16(R16::Bc, self.fetch_bytes_into_u16(mmu)),
            _=> todo!()
        }
    }

    fn fetch_byte(&mut self, mmu: &mut Mmu) -> u8 {
        let byte = self.read_mem(mmu, self.pc);
        self.pc.wrapping_add(1);
        byte
    }

    fn fetch_bytes_into_u16(&mut self, mmu: &mut Mmu) -> u16 {
        let low = self.fetch_byte(mmu);
        let high = self.fetch_byte(mmu);
        u16::from_le_bytes([low, high])
    }

    fn get_r8(&self, reg: R8) -> u8 {
        match reg {
            R8::A => self.a,
            R8::B => self.b,
            R8::C => self.c,
            R8::D => self.d,
            R8::E => self.e,
            R8::H => self.h,
            R8::L => self.l,
        }
    }

    fn set_r8(&mut self, reg: R8, value: u8) {
        match reg {
            R8::A => self.a = value,
            R8::B => self.b = value,
            R8::C => self.c = value,
            R8::D => self.d = value,
            R8::E => self.e = value,
            R8::H => self.h = value,
            R8::L => self.l = value,
        }
    }

    fn get_r16(&self, reg: R16) -> u16 {
        match reg {
            R16::Bc => u16::from_le_bytes([self.c, self.b]),
            R16::De => u16::from_le_bytes([self.e, self.d]),
            R16::Hl => u16::from_le_bytes([self.l, self.h]),
        }
    }

    fn set_r16(&mut self, reg: R16, value: u16) {
        let [low, high] = value.to_le_bytes();

        match reg {
            R16::Bc => {self.b = high; self.c = low}
            R16::De => {self.d = high; self.e = low},
            R16::Hl => {self.h = high; self.l = low},
        }
    }

    fn get_flag_z(&self) -> bool {todo!()}
    fn get_flag_n(&self) -> bool {todo!()}
    fn get_flag_h(&self) -> bool {todo!()}
    fn get_flag_c(&self) -> bool {todo!()}

    fn set_flag_z(&mut self, value: bool) {todo!()}
    fn set_flag_n(&mut self, value: bool) {todo!()}
    fn set_flag_h(&mut self, value: bool) {todo!()}
    fn set_flag_c(&mut self, value: bool) {todo!()}
}
