// https://rgbds.gbdev.io/docs/v1.0.4/gbz80.7

mod bitops;
pub mod bitshift;

pub enum R8 {
    A,
    B,
    C,
    D,
    E,
    H,
    L,
}

pub enum R16 {
    Bc,
    De,
    Hl,
    Sp,
    Pc,
}

type N8 = u8;

type N16 = u16;

type E8 = i8;

type U3 = u8; // 3-bit unsigned bit index (0 to 7, with 0 as the least significant bit)

pub enum CC {
    Z,
    Nz,
    C,
    Nc,
}

pub struct Vec {
    // TODO
}

pub enum OpCode {
    // Parti Samy
    LdR8R8(R8, R8),     // LD r8,r8
    LdR8N8(R8, N8),     // LD r8,n8
    LdR16N16(R16, N16), // LD r16,n16

    // Parti Wael

    // Parti Loic

    //  Rotate, shift and bit operations
    /// A rotation is 1 cycle, without the Z flag
    RlcA,
    RrcA,
    RlA,
    RrA,
    RlcR8(R8),
    RrcR8(R8),
    RlR8(R8),
    RrR8(R8),

    Nop,
}
