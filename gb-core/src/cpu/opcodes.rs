// https://rgbds.gbdev.io/docs/v1.0.4/gbz80.7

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
    LDr8r8(R8, R8),
    LDr8n8(R8, N8),
    Ldr16n16(R16, N16),

    // Parti Wael

    // Parti Loic





    Nop,
}