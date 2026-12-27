// The bare bitshift operation
// They always set the carry flag and can choose to use it

use crate::cpu::opcodes::U3;

#[derive(Debug, Clone, Copy)]
pub enum ShiftOp {
    // Rotate left
    Rlc,
    // Rotate right
    Rrc,
    // Rotate left, using carry
    Rl,
    // Rotate right, using carry
    Rr,
    // Shift left arithmetic
    Sla,
    // Shift right arithmetic, without changing the highest bit
    Sra,
    // Shift right logic
    Srl,
    // Swap 4 lowest bits with 4 highest bits
    Swap,
}

impl ShiftOp {
    pub fn from_byte(bits: U3) -> Self {
        match bits & 0b111 {
            0x0 => Self::Rlc,
            0x1 => Self::Rrc,
            0x2 => Self::Rl,
            0x3 => Self::Rr,
            0x4 => Self::Sla,
            0x5 => Self::Sra,
            0x6 => Self::Swap,
            0x7 => Self::Srl,
            _ => unreachable!(),
        }
    }
    pub fn apply(self, v: u8, carry: bool) -> (u8, bool) {
        match self {
            Self::Rlc => (v.rotate_left(1), v & 0x80 != 0),
            Self::Rrc => (v.rotate_right(1), v & 0x01 != 0),
            Self::Rl => (v.rotate_left(1) | u8::from(carry), v & 0x80 != 0),
            Self::Rr => (v.rotate_right(1) | (u8::from(carry) << 7), v & 0x01 != 0),
            Self::Sla => (v << 1, v & 0x80 != 0),
            Self::Sra => ((v >> 1) | (v & 0x80), v & 0x01 != 0),
            Self::Srl => (v >> 1, v & 0x01 != 0),
            Self::Swap => (v.rotate_left(4), false),
        }
    }
}
