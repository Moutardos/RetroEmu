use crate::cpu::opcodes::{OpCode, R8, R16};

#[derive(Default, Debug)]
pub struct Registers {
    a: u8, f: u8, // Accumulator | Flags
    b: u8, c: u8, // General purpose
    d: u8, e: u8,
    h: u8, l: u8,
    sp: u16, // Stack pointer
    pc: u16, // Pointer to the next instruction
}

impl Registers {
    // You should always advance pc when fetching a byte in the cpu!
    // TODO: tu me dis si c'est OK SAMY
    pub fn get_inc_pc(&mut self) -> u16
    {
        let pc: u16 = self.pc;
        self.pc.wrapping_add(1);
        pc
    }

    pub fn get_r8(&self, reg: R8) -> u8 {
        match reg {
            R8::A => self.a,
            R8::B => self.b,
            R8::C => self.c,
            R8::D => self.d,
            R8::E => self.e,
            R8::H => self.h,
            R8::L => self.l,
        } }

    pub fn set_r8(&mut self, reg: R8, value: u8) {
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

    pub fn get_r16(&self, reg: R16) -> u16 {
        match reg {
            R16::Bc => u16::from_le_bytes([self.c, self.b]),
            R16::De => u16::from_le_bytes([self.e, self.d]),
            R16::Hl => u16::from_le_bytes([self.l, self.h]),
            R16::Sp => self.sp,
            R16::Pc => self.pc
        }
    }

    pub fn set_r16(&mut self, reg: R16, value: u16) {
        let [low, high] = value.to_le_bytes();

        match reg {
            R16::Bc => {
                self.b = high;
                self.c = low
            }
            R16::De => {
                self.d = high;
                self.e = low
            }
            R16::Hl => {
                self.h = high;
                self.l = low
            }
            R16::Sp => self.sp = value,
            R16::Pc => self.pc = value,
        }
    }
    
    fn get_flag_z(&self) -> bool {
        (self.f & 0b1000_0000) > 0
    }
    fn get_flag_n(&self) -> bool {
        (self.f & 0b0100_0000) > 0
    }
    fn get_flag_h(&self) -> bool {
        (self.f & 0b0010_0000) > 0
    }
    fn get_flag_c(&self) -> bool {
        (self.f & 0b0001_0000) > 0
    }

    fn set_flag_z(&mut self, value: bool) {
        match value {
            true => self.f |= 0b1000_0000,
            false => self.f &= 0b0111_1111,
        }
    }
    fn set_flag_n(&mut self, value: bool) {
        match value {
            true => self.f |= 0b0100_0000,
            false => self.f &= 0b1011_1111,
        }
    }
    fn set_flag_h(&mut self, value: bool) {
        match value {
            true => self.f |= 0b0010_0000,
            false => self.f &= 0b1101_1111,
        }
    }
    fn set_flag_c(&mut self, value: bool) {
        match value {
            true => self.f |= 0b0001_0000,
            false => self.f &= 0b1110_1111,
        }
    }
}
