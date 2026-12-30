// https://rgbds.gbdev.io/docs/v1.0.4/gbz80.7

pub mod alu;
mod bitops;
mod jump;
mod load;
pub mod shiftop;
mod stack;

type N8 = u8;

type N16 = u16;

type E8 = i8;

pub type U3 = u8; // 3-bit unsigned bit
pub type U2 = u8; // 2-bit unsigned bit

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
            0x00 => Self::Reg(R8::B),
            0x01 => Self::Reg(R8::C),
            0x02 => Self::Reg(R8::D),
            0x03 => Self::Reg(R8::E),
            0x04 => Self::Reg(R8::H),
            0x05 => Self::Reg(R8::L),
            0x06 => Self::Hl,
            0x07 => Self::Reg(R8::A),
            _ => unreachable!(),
        }
    }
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

impl R16 {
    pub fn from_bits(bits: U3) -> Self {
        match bits & 0b11 {
            0x00 => Self::Bc,
            0x01 => Self::De,
            0x02 => Self::Hl,
            0x03 => Self::Sp,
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
    pub fn from_bits(bits: U2) -> Self {
        match bits & 0b11 {
            0x00 => Self::Nz,
            0x01 => Self::Z,
            0x02 => Self::Nc,
            0x03 => Self::C,
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum OpCode {
    // Loads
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

    // Alu
    Alu(alu::Op, u8),         // ADD/ADC/SUB/SBC/CP/AND/XOR/OR A, r8/[HL]/n8
    Step8(alu::StepOp, R8Hl), // INC/DEC r8/[HL]
    AddHlR16(R16),            // ADD HL, r16
    AddSpE8(E8),              // ADD SP, e8
    IncR16(R16),              // INC r16
    DecR16(R16),              // DEC r16
    Cpl,                      // CPL
    Ccf,                      // CCF
    Scf,                      // SCF
    Daa,                      // DAA

    // Interrupts
    Halt, // HALT
    Ei,   // EI (enable interrupt)
    Di,   // DI (disable interrupt)

    // Calls, jump, ret
    Jp(N16),           // JP n16
    JpCond(CC, N16),   // JP cond,n16
    JpHl,              // JP HL
    Jr(E8),            // JR e8
    JrCond(CC, E8),    // JR cond,e8
    Call(N16),         // CALL n16
    CallCond(CC, N16), // CALL cond,n16
    Ret,               // RET
    RetCond(CC),       // RET cond
    RetI,              // RETI
    Rst(N8),           // RST $xx (n8 is the addr)

    //  Rotate, shift and bit operations
    /// A rotation is 1 cycle, without the Z flag
    ShiftA(U3), // RLC, RRC, RLR, RRR
    // CB bitshift, 2 cycle, Z flag
    Shift(U3, R8Hl), //RLC, RRC, RLR, RRR, SLA, SRA, SRL, SWAP
    // CB bit ops. U3 is the index of the bit
    BitGet(U3, R8Hl), // BIT b3,r8
    BitRes(U3, R8Hl), // RES b3,r8
    BitSet(U3, R8Hl), // SET b3,r8

    Nop,
    NotImplemented(u8),
}
