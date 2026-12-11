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
            0x02 => OpCode::LdR16PtrA(R16::Bc),
            0x06 => OpCode::LdR8N8(R8::B, self.fetch_byte(mmu)),
            0x08 => OpCode::LdN16PtrSp(self.fetch_bytes_into_u16(mmu)),
            0x0A => OpCode::LdAR16Ptr(R16::Bc),
            0x0E => OpCode::LdR8N8(R8::C, self.fetch_byte(mmu)),
            0x11 => OpCode::LdR16N16(R16::De, self.fetch_bytes_into_u16(mmu)),
            0x12 => OpCode::LdR16PtrA(R16::De),
            0x16 => OpCode::LdR8N8(R8::D, self.fetch_byte(mmu)),
            0x1A => OpCode::LdAR16Ptr(R16::De),
            0x1E => OpCode::LdR8N8(R8::E, self.fetch_byte(mmu)),
            0x22 => OpCode::LdHliPtrA,
            0x26 => OpCode::LdR8N8(R8::H, self.fetch_byte(mmu)),
            0x2A => OpCode::LdAHliPtr,
            0x2E => OpCode::LdR8N8(R8::L, self.fetch_byte(mmu)),
            0x32 => OpCode::LdHldPtrA,
            0x36 => OpCode::LdHlPtrN8(self.fetch_byte(mmu)),
            0x3A => OpCode::LdAHldPtr,
            0x3E => OpCode::LdR8N8(R8::A, self.fetch_byte(mmu)),
            0x40 => OpCode::LdR8R8(R8::B, R8::B),
            0x41 => OpCode::LdR8R8(R8::B, R8::C),
            0x42 => OpCode::LdR8R8(R8::B, R8::D),
            0x43 => OpCode::LdR8R8(R8::B, R8::E),
            0x44 => OpCode::LdR8R8(R8::B, R8::H),
            0x45 => OpCode::LdR8R8(R8::B, R8::L),
            0x46 => OpCode::LdR8HlPtr(R8::B),
            0x47 => OpCode::LdR8R8(R8::B, R8::A),
            0x48 => OpCode::LdR8R8(R8::C, R8::B),
            0x49 => OpCode::LdR8R8(R8::C, R8::C),
            0x4A => OpCode::LdR8R8(R8::C, R8::D),
            0x4B => OpCode::LdR8R8(R8::C, R8::E),
            0x4C => OpCode::LdR8R8(R8::C, R8::H),
            0x4D => OpCode::LdR8R8(R8::C, R8::L),
            0x4E => OpCode::LdR8HlPtr(R8::C),
            0x4F => OpCode::LdR8R8(R8::C, R8::A),
            0x50 => OpCode::LdR8R8(R8::D, R8::B),
            0x51 => OpCode::LdR8R8(R8::D, R8::C),
            0x52 => OpCode::LdR8R8(R8::D, R8::D),
            0x53 => OpCode::LdR8R8(R8::D, R8::E),
            0x54 => OpCode::LdR8R8(R8::D, R8::H),
            0x55 => OpCode::LdR8R8(R8::D, R8::L),
            0x56 => OpCode::LdR8HlPtr(R8::D),
            0x57 => OpCode::LdR8R8(R8::D, R8::A),
            0x58 => OpCode::LdR8R8(R8::E, R8::B),
            0x59 => OpCode::LdR8R8(R8::E, R8::C),
            0x5A => OpCode::LdR8R8(R8::E, R8::D),
            0x5B => OpCode::LdR8R8(R8::E, R8::E),
            0x5C => OpCode::LdR8R8(R8::E, R8::H),
            0x5D => OpCode::LdR8R8(R8::E, R8::L),
            0x5E => OpCode::LdR8HlPtr(R8::E),
            0x5F => OpCode::LdR8R8(R8::E, R8::A),
            0x60 => OpCode::LdR8R8(R8::H, R8::B),
            0x61 => OpCode::LdR8R8(R8::H, R8::C),
            0x62 => OpCode::LdR8R8(R8::H, R8::D),
            0x63 => OpCode::LdR8R8(R8::H, R8::E),
            0x64 => OpCode::LdR8R8(R8::H, R8::H),
            0x65 => OpCode::LdR8R8(R8::H, R8::L),
            0x66 => OpCode::LdR8HlPtr(R8::H),
            0x67 => OpCode::LdR8R8(R8::H, R8::A),
            0x68 => OpCode::LdR8R8(R8::L, R8::B),
            0x69 => OpCode::LdR8R8(R8::L, R8::C),
            0x6A => OpCode::LdR8R8(R8::L, R8::D),
            0x6B => OpCode::LdR8R8(R8::L, R8::E),
            0x6C => OpCode::LdR8R8(R8::L, R8::H),
            0x6D => OpCode::LdR8R8(R8::L, R8::L),
            0x6E => OpCode::LdR8HlPtr(R8::L),
            0x6F => OpCode::LdR8R8(R8::L, R8::A),
            0x70 => OpCode::LdHlPtrR8(R8::B),
            0x71 => OpCode::LdHlPtrR8(R8::C),
            0x72 => OpCode::LdHlPtrR8(R8::D),
            0x73 => OpCode::LdHlPtrR8(R8::E),
            0x74 => OpCode::LdHlPtrR8(R8::H),
            0x75 => OpCode::LdHlPtrR8(R8::L),
            // 0x76 => HALT
            0x77 => OpCode::LdHlPtrR8(R8::A),
            0x78 => OpCode::LdR8R8(R8::A, R8::B),
            0x79 => OpCode::LdR8R8(R8::A, R8::C),
            0x7A => OpCode::LdR8R8(R8::A, R8::D),
            0x7B => OpCode::LdR8R8(R8::A, R8::E),
            0x7C => OpCode::LdR8R8(R8::A, R8::H),
            0x7D => OpCode::LdR8R8(R8::A, R8::L),
            0x7E => OpCode::LdR8HlPtr(R8::A),
            0x7F => OpCode::LdR8R8(R8::A, R8::A),
            0xE0 => OpCode::LdhN16PtrA(0xFF00 | (self.fetch_byte(mmu) as u16)),
            0xE2 => OpCode::LdhCPtrA,
            0xEA => OpCode::LdhN16PtrA(self.fetch_bytes_into_u16(mmu)),
            0xF0 => OpCode::LdhAN16Ptr(0xFF00 | (self.fetch_byte(mmu) as u16)),
            0xF2 => OpCode::LdhACPtr,
            0xF8 => OpCode::LdHlSpe8(self.fetch_byte(mmu) as i8),
            0xF9 => OpCode::LdSpHl,
            0xFA =>OpCode::LdhAN16Ptr(self.fetch_bytes_into_u16(mmu)),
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
