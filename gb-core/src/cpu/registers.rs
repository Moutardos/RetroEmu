use crate::{
    HardwareType,
    cpu::opcodes::{OpCode, R8, R16},
};
use std::fmt;

pub mod flags {
    pub const FLAG_Z: u8 = 0b1000_0000;
    pub const FLAG_N: u8 = 0b0100_0000;
    pub const FLAG_H: u8 = 0b0010_0000;
    pub const FLAG_C: u8 = 0b0001_0000;
    // Create the flag to be set via condition for each one
    #[allow(clippy::fn_params_excessive_bools)]
    pub fn from(z: bool, n: bool, h: bool, c: bool) -> u8 {
        u8::from(z) << 7 | u8::from(n) << 6 | u8::from(h) << 5 | u8::from(c) << 4
    }
}

#[rustfmt::skip]
#[derive(Default, Debug, Copy, Clone, Eq, PartialEq)]
pub struct Registers {
    a: u8, f: u8, // Accumulator | Flags
    b: u8, c: u8, // General purpose
    d: u8, e: u8,
    h: u8, l: u8,
    sp: u16, // Stack pointer
    pc: u16, // Pointer to the next instruction
}

impl fmt::Display for Registers {
    #[rustfmt::skip]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "A={:02X}, F={:02X}\nB={:02X}, C={:02X}\nD={:02X}, E={:02X}\nH={:02X}, L={:02X}\nSP={:04X}\nPC={:04X}\nFLAGS = [{}{}{}{}]",
            self.a, self.f, self.b, self.c, self.d, self.e, self.h, self.l,
            self.sp, self.pc,
            if self.f & flags::FLAG_Z != 0 { 'Z' } else {'-'},
            if self.f & flags::FLAG_N != 0 { 'N' } else {'-'},
            if self.f & flags::FLAG_H != 0 { 'H' } else {'-'},
            if self.f & flags::FLAG_C != 0 { 'C' } else {'-'},
        )
    }
}

impl Registers {
    // https://gbdev.io/pandocs/Power_Up_Sequence.html#cpu-registers
    // note : il faudra peut etre separer le mode CGB(DMG) et le mode CGB normal
    pub fn after_boot_state(mode: HardwareType) -> Self {
        match mode {
            #[rustfmt::skip]
            HardwareType::Dmg => Self {
                a: 0x01, f: 0x80, // https://gbdev.io/pandocs/Power_Up_Sequence.html#footnote-dmg_c
                b: 0x00, c: 0x13,
                d: 0x00, e: 0xD8,
                h: 0x01, l: 0x4D,
                pc: 0x0100,
                sp: 0xFFFE,
            },
            #[rustfmt::skip]
            HardwareType::Cgb => Self {
                a: 0x11, f: 0x80,
                b: 0x00, c: 0x00,
                d: 0xFF, e: 0x56,
                h: 0x00, l: 0x0D,
                pc: 0x0100,
                sp: 0xFFFE,
            },
        }
    }

    // You should always advance pc when fetching a byte in the cpu!
    pub fn get_inc_pc(&mut self) -> u16 {
        let pc: u16 = self.pc;
        self.pc = pc.wrapping_add(1);
        pc
    }

    // Pop: returns sp, then increments it
    pub fn get_inc_sp(&mut self) -> u16 {
        let sp: u16 = self.sp;
        self.sp = sp.wrapping_add(1);
        sp
    }

    // Push: decrements sp, then returns it
    pub fn get_dec_sp(&mut self) -> u16 {
        self.sp = self.sp.wrapping_sub(1);
        self.sp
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
            R8::F => self.f,
        }
    }

    pub fn set_r8(&mut self, reg: R8, value: u8) {
        match reg {
            R8::A => self.a = value,
            R8::B => self.b = value,
            R8::C => self.c = value,
            R8::D => self.d = value,
            R8::E => self.e = value,
            R8::H => self.h = value,
            R8::L => self.l = value,
            R8::F => self.f = value,
        }
    }

    pub fn get_r16(&self, reg: R16) -> u16 {
        match reg {
            R16::Af => u16::from_le_bytes([self.f, self.a]),
            R16::Bc => u16::from_le_bytes([self.c, self.b]),
            R16::De => u16::from_le_bytes([self.e, self.d]),
            R16::Hl => u16::from_le_bytes([self.l, self.h]),
            R16::Sp => self.sp,
            R16::Pc => self.pc,
        }
    }

    pub fn set_r16(&mut self, reg: R16, value: u16) {
        let [low, high] = value.to_le_bytes();

        match reg {
            R16::Af => {
                self.a = high;
                self.f = low;
            }
            R16::Bc => {
                self.b = high;
                self.c = low;
            }
            R16::De => {
                self.d = high;
                self.e = low;
            }
            R16::Hl => {
                self.h = high;
                self.l = low;
            }
            R16::Sp => self.sp = value,
            R16::Pc => self.pc = value,
        }
    }

    pub fn get_flag(&self, mask: u8) -> bool {
        (self.f & mask) > 0
    }

    pub fn set_flags(&mut self, flags: u8) {
        self.f = flags & 0xF0;
    }

    pub fn set_flag(&mut self, mask: u8, value: bool) {
        match value {
            true => self.f |= mask,
            false => self.f &= !mask,
        }
    }
}
