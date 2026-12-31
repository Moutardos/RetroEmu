use crate::{
    cpu::{
        Cpu,
        opcodes::{CC, OpCode, R8, R8Hl, R16, U2, U3, alu, shiftop::ShiftOp},
    },
    mmu::Mmu,
};

// Using [[Pandoc]] and https://archive.gbdev.io/salvage/decoding_gbz80_opcodes/Decoding%20Gamboy%20Z80%20Opcodes.html.
// A opcode can be defined as such:
// Bits
//   7   6   5   4   3   2   1   0
// +---+---+---+---+---+---+---+---+
// |   x   |     y     |     z     |
// +---+---+---+---+---+---+---+---+
//             |   c   |
// x: Famille d'instruction
// y: Colonne 1: Mostly source z: Colonne 2: Destination, condition, index, sous op-code c: Condition
// TODO: check the other needed bits
// BitsOpcode is a helper to access the information
#[derive(Clone, Copy)]
struct BitsOpcode {
    value: u8,
}

impl BitsOpcode {
    pub fn from_u8(value: u8) -> Self {
        Self { value }
    }

    fn x(self) -> U2 {
        self.value >> 6
    }
    fn y(self) -> U3 {
        self.value >> 3 & 0b111
    }
    fn z(self) -> U3 {
        self.value & 0b111
    }

    fn cc(&self) -> U2 {
        (self.value >> 3) & 0b11
    }
}

// TODO: using traits instead of mmu
impl Cpu {
    // Engine will fetch op and then execute it
    pub fn fetch_op(&mut self, mmu: &mut Mmu) -> OpCode {
        let op = self.step_u8(mmu);
        let bit_op = BitsOpcode::from_u8(op);

        if op == 0xCB {
            let op = self.step_u8(mmu);
            let bit_op = BitsOpcode::from_u8(op);
            return Self::block_cb(bit_op);
        }

        // TODO: Separer le match par bit_op.x ?
        match op {
            0x00 => OpCode::Nop,

            // Loads
            0x01 => OpCode::LdR16N16(R16::Bc, self.step_u16(mmu)),
            0x02 => OpCode::LdR16PtrA(R16::Bc),
            0x06 => OpCode::LdR8N8(R8::B, self.step_u8(mmu)),
            0x08 => OpCode::LdN16PtrSp(self.step_u16(mmu)),
            0x0A => OpCode::LdAR16Ptr(R16::Bc),
            0x0E => OpCode::LdR8N8(R8::C, self.step_u8(mmu)),
            0x11 => OpCode::LdR16N16(R16::De, self.step_u16(mmu)),
            0x12 => OpCode::LdR16PtrA(R16::De),
            0x16 => OpCode::LdR8N8(R8::D, self.step_u8(mmu)),
            0x1A => OpCode::LdAR16Ptr(R16::De),
            0x1E => OpCode::LdR8N8(R8::E, self.step_u8(mmu)),
            0x21 => OpCode::LdR16N16(R16::Hl, self.step_u16(mmu)),
            0x22 => OpCode::LdHliPtrA,
            0x26 => OpCode::LdR8N8(R8::H, self.step_u8(mmu)),
            0x2A => OpCode::LdAHliPtr,
            0x2E => OpCode::LdR8N8(R8::L, self.step_u8(mmu)),
            0x31 => OpCode::LdR16N16(R16::Sp, self.step_u16(mmu)),
            0x32 => OpCode::LdHldPtrA,
            0x36 => OpCode::LdHlPtrN8(self.step_u8(mmu)),
            0x3A => OpCode::LdAHldPtr,
            0x3E => OpCode::LdR8N8(R8::A, self.step_u8(mmu)),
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
            0x77 => OpCode::LdHlPtrR8(R8::A),
            0x78 => OpCode::LdR8R8(R8::A, R8::B),
            0x79 => OpCode::LdR8R8(R8::A, R8::C),
            0x7A => OpCode::LdR8R8(R8::A, R8::D),
            0x7B => OpCode::LdR8R8(R8::A, R8::E),
            0x7C => OpCode::LdR8R8(R8::A, R8::H),
            0x7D => OpCode::LdR8R8(R8::A, R8::L),
            0x7E => OpCode::LdR8HlPtr(R8::A),
            0x7F => OpCode::LdR8R8(R8::A, R8::A),
            0xE0 => OpCode::LdhN16PtrA(0xFF00 | (self.step_u8(mmu) as u16)),
            0xE2 => OpCode::LdhCPtrA,
            0xEA => OpCode::LdhN16PtrA(self.step_u16(mmu)),
            0xF0 => OpCode::LdhAN16Ptr(0xFF00 | (self.step_u8(mmu) as u16)),
            0xF2 => OpCode::LdhACPtr,
            0xF8 => OpCode::LdHlSpe8(self.step_u8(mmu) as i8),
            0xF9 => OpCode::LdSpHl,
            0xFA => OpCode::LdhAN16Ptr(self.step_u16(mmu)),

            // Alu
            0x03 => OpCode::IncR16(R16::Bc),
            0x09 => OpCode::AddHlR16(R16::Bc),
            0x0B => OpCode::DecR16(R16::Bc),
            0x13 => OpCode::IncR16(R16::De),
            0x19 => OpCode::AddHlR16(R16::De),
            0x1B => OpCode::DecR16(R16::De),
            0x23 => OpCode::IncR16(R16::Hl),
            0x27 => OpCode::Daa,
            0x29 => OpCode::AddHlR16(R16::Hl),
            0x2B => OpCode::DecR16(R16::Hl),
            0x2F => OpCode::Cpl,
            0x33 => OpCode::IncR16(R16::Sp),
            0x37 => OpCode::Scf,
            0x39 => OpCode::AddHlR16(R16::Sp),
            0x3B => OpCode::DecR16(R16::Sp),
            0x3F => OpCode::Ccf,
            // ADD/ADC/SUB/SBC/CP/AND/XOR/OR A, r8/[HL]
            opcode @ 0x80..=0xBF => {
                let register = R8Hl::from_bits(bit_op.z());
                let value = self.read_r8(mmu, register);
                OpCode::Alu(alu::Op::from_bits(bit_op.y()), value)
            }
            // INC/DEC r8/[HL]
            opcode if opcode & 0xC6 == 4 => {
                let register = R8Hl::from_bits(bit_op.y());
                OpCode::Step8(alu::StepOp::from_bits(bit_op.z()), register)
            }
            // ADD/ADC/SUB/SBC/CP/AND/XOR/OR A, n8
            opcode if opcode & 0xC7 == 0xC6 => {
                let byte = self.step_u8(mmu);
                OpCode::Alu(alu::Op::from_bits(bit_op.y()), byte)
            }

            // Bitshift operations on register A
            0x07 | 0x0F | 0x17 | 0x1F => OpCode::ShiftA(bit_op.y()),

            // Relative jumps
            0x18 => OpCode::Jr(self.step_u8(mmu) as i8),
            0x20 | 0x28 | 0x30 | 0x38 => {
                let cc = CC::from_bits(bit_op.cc());
                OpCode::JrCond(cc, self.step_u8(mmu) as i8)
            }

            // Jumps
            0xC3 => OpCode::Jp(self.step_u16(mmu)),
            0xC2 | 0xCA | 0xD2 | 0xDA => {
                let cc = CC::from_bits(bit_op.cc());
                OpCode::JpCond(cc, self.step_u16(mmu))
            }
            0xE9 => OpCode::JpHl,

            // Calls and returns
            0xCD => OpCode::Call(self.step_u16(mmu)),
            0xC4 | 0xCC | 0xD4 | 0xDC => {
                let cc = CC::from_bits(bit_op.cc());
                OpCode::CallCond(cc, self.step_u16(mmu))
            }
            0xC9 => OpCode::Ret,
            0xC0 | 0xC8 | 0xD0 | 0xD8 => OpCode::RetCond(CC::from_bits(bit_op.cc())),
            0xD9 => OpCode::RetI,

            // Rst is a call with only 1 byte read, the target is inside the opcode
            0xC7 | 0xCF | 0xD7 | 0xDF | 0xE7 | 0xEF | 0xF7 | 0xFF => OpCode::Rst(op & 0x38),

            // Push and Pop
            0xC5 => OpCode::PushR16(R16::Bc),
            0xD5 => OpCode::PushR16(R16::De),
            0xE5 => OpCode::PushR16(R16::Hl),
            0xF5 => OpCode::PushR16(R16::Af),
            0xC1 => OpCode::PopR16(R16::Bc),
            0xD1 => OpCode::PopR16(R16::De),
            0xE1 => OpCode::PopR16(R16::Hl),
            0xF1 => OpCode::PopR16(R16::Af),

            // Interrupts
            0xFB => OpCode::Ei,
            0xF3 => OpCode::Di,
            0x76 => OpCode::Halt,

            0xCB => unreachable!(), // TODO:A part pour l'instant
            _ => OpCode::NotImplemented(op),
        }
    }

    // On 1 byte of CB:
    // y: Bit index or Bitshift Op
    // z: Register8
    fn block_cb(bit_op: BitsOpcode) -> OpCode {
        let register = R8Hl::from_bits(bit_op.z());
        match bit_op.x() {
            // Todo: en theorie je pourrais faire Opcode::Shift(n, register), je sais pas si
            // ca rend l'opcode de base trop abstrait vous me dites
            // Operation 0: Bitshift
            0x00 => OpCode::Shift(bit_op.y(), register),
            0x01 => OpCode::BitGet(bit_op.y(), register), // Operation 1 GetBit:   L = Bit index          R = Register8
            0x02 => OpCode::BitRes(bit_op.y(), register), // Operation 2 BitTo0:   L = Bit index          R = Register8
            0x03 => OpCode::BitSet(bit_op.y(), register), // Operation 3 SetBit:   L = Bit index          R = Register8
            _ => todo!(),
        }
    }
}
