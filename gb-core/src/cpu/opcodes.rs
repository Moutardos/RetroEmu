// https://rgbds.gbdev.io/docs/v1.0.4/gbz80.7

mod load;
mod stack;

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
pub enum R16 {
    Af,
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
    PushR16(R16),       // PUSH r16
    PopR16(R16),        // POP r16
    Halt,
    Ei,
    Di,

    // Parti Wael

    // Parti Loic
    Nop,
    NotImplemented(u8),
}
