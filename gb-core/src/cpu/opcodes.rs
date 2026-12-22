// https://rgbds.gbdev.io/docs/v1.0.4/gbz80.7

use crate::cpu::opcodes::bitshift::ShiftOp;

// use crate::cpu::registers::Register8;
mod bitops;
pub mod bitshift;
mod load;
pub mod translator;
mod jump;

type N8 = u8;

type N16 = u16;

type E8 = i8;

type U3 = u8; // 3-bit unsigned bit

// Physical Registers
#[derive(Debug, Clone, Copy)]
pub enum R8 {
    A,
    B,
    C,
    D,
    E,
    H,
    L,
}

#[derive(Debug, Clone, Copy)]
// Note: This should be R8, and we should rename old R8 by something like Register8
// Separate the logic between the physical registers (Register8) and the logical registers
// (R8, R16)
pub enum R8Hl {
    Reg(R8),
    Hl,
}
impl R8Hl {
    pub fn from_bits(bits: U3) -> Self {
        match bits & 0b111 {
            0x00 => R8Hl::Reg(R8::B),
            0x01 => R8Hl::Reg(R8::C),
            0x02 => R8Hl::Reg(R8::D),
            0x03 => R8Hl::Reg(R8::E),
            0x04 => R8Hl::Reg(R8::H),
            0x05 => R8Hl::Reg(R8::L),
            0x06 => R8Hl::Hl,
            0x07 => R8Hl::Reg(R8::A),
            _ => unreachable!(),
        }
    }
}
#[derive(Debug, Clone, Copy)]
pub enum R16 {
    Bc,
    De,
    Hl,
    Sp,
    Pc,
}

impl R16 {
    pub fn from_bits(bits: U3) -> Self {
        match bits & 0b11 {
            0x00 => R16::Bc,
            0x01 => R16::De,
            0x02 => R16::Hl,
            0x03 => R16::Sp,
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum CC {
    Z,
    Nz,
    C,
    Nc,
}

impl CC {
    pub fn from_byte(bits: U3) -> Self {
        match bits & 0b11 {
            0x00 => CC::Z,
            0x01 => CC::Nz,
            0x02 => CC::C,
            0x03 => CC::Nc,
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Vec {
    // TODO
}

#[derive(Debug, Clone, Copy)]
pub enum OpCode {
    // Parti Samy
    LdR8R8(R8, R8),     // LD r8,r8
    LdR8N8(R8, N8),     // LD r8,n8
    LdR16N16(R16, N16), // LD r16,n16
    LdHlPtrR8(R8),      // LD [HL],r8
    LdHlPtrN8(N8),      // LD [HL],n8
    LdR8HlPtr(R8),      // LD r8,[HL]
    LdR16PtrA(R16),     // LD [r16],A
    LdN16PtrA(N16),     // LD [n16],A
    LdhN16PtrA(N16),    // LDH [n16],A
    LdhCPtrA,           // LDH [C],A
    LdAR16Ptr(R16),     // LD A,[r16]
    LdAN16Ptr(N16),     // LD A,[n16]
    LdhAN16Ptr(N16),    // LDH A,[n16]
    LdhACPtr,           // LDH A,[C]
    LdHliPtrA,          // LD [HLI],A
    LdHldPtrA,          // LD [HLD],A
    LdAHliPtr,          // LD A,[HLI]
    LdAHldPtr,          // LD A,[HLD]
    LdSpN16(N16),       // LD SP,n16
    LdN16PtrSp(N16),    // LD [n16],SP
    LdHlSpe8(E8),       // LD HL,SP+e8
    LdSpHl,             // LD SP,HL

    // Parti Wael

    // Parti Loic
    CAL,
    RetCond(CC),
    Ret,
    RetI,
    //  Rotate, shift and bit operations
    /// A rotation is 1 cycle, without the Z flag
    RlcA,
    RrcA,
    RlA,
    RrA,
    // CB bitshift, 2 cycle, Z flag
    Shift(ShiftOp, R8Hl), //RLC, RRC, RLR, RRR, SLA, SRA, SRL, SWAP
    Nop,
}
