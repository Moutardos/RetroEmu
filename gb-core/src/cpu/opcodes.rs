// https://rgbds.gbdev.io/docs/v1.0.4/gbz80.7

#[derive(Debug, Clone, Copy)]
pub enum R8 {
    A,
    B,
    C,
    D,
    E,
    H,
    L,
    F,
}

#[derive(Debug, Clone, Copy)]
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

#[derive(Debug, Clone, Copy)]
pub enum CC {
    Z,
    Nz,
    C,
    Nc,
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

    // Parti Wael

    // Parti Loic
    Nop,
    NotImplemented(u8),
}
