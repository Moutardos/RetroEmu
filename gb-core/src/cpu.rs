use crate::{
    cpu::opcodes::{OpCode, R8, R16, alu},
    cpu::registers::Registers,
    mmu::Mmu,
};

mod execute;
mod opcodes;
mod registers;

#[derive(Default, Debug)]
pub struct Cpu {
    registers: Registers,
    cycles: u32,
}

impl Cpu {
    fn tick(&mut self, mmu: &mut Mmu) {
        mmu.tick();
        self.cycles += 1;
    }

    // It's a wrapper from mmu.read() that also inform it that a cycle has passed
    fn read_byte(&mut self, mmu: &mut Mmu, addr: u16) -> u8 {
        let byte: u8 = mmu.read(addr);
        self.tick(mmu);
        byte
    }

    // It's a wrapper from mmu.write() that also inform it that a cycle has passed
    fn write_byte(&mut self, mmu: &mut Mmu, addr: u16, byte: u8) {
        mmu.write(addr, byte);
        self.tick(mmu);
    }

    fn step_u8(&mut self, mmu: &mut Mmu) -> u8 {
        let pc = self.registers.get_inc_pc();
        self.read_byte(mmu, pc)
    }

    fn step_u16(&mut self, mmu: &mut Mmu) -> u16 {
        let low = self.step_u8(mmu);
        let high = self.step_u8(mmu);
        u16::from_le_bytes([low, high])
    }

    // Engine will fetch op and then execute it
    pub fn fetch_op(&mut self, mmu: &mut Mmu) -> OpCode {
        let op = self.step_u8(mmu);

        match op {
            0x00 => OpCode::Nop,
            0x01 => OpCode::LdR16N16(R16::Bc, self.step_u16(mmu)),
            0x02 => OpCode::LdR16PtrA(R16::Bc),
            0x03 => OpCode::IncR16(R16::Bc),
            opcode if opcode & 0xC6 == 4 => {
                OpCode::Alu(alu::Op::from_opcode(opcode), alu::Src::from_opcode(opcode)) // INC/DEC r8/[HL]
            }
            0x06 => OpCode::LdR8N8(R8::B, self.step_u8(mmu)),
            0x08 => OpCode::LdN16PtrSp(self.step_u16(mmu)),
            0x09 => OpCode::AddHlR16(R16::Bc),
            0x0A => OpCode::LdAR16Ptr(R16::Bc),
            0x0B => OpCode::DecR16(R16::Bc),
            0x0E => OpCode::LdR8N8(R8::C, self.step_u8(mmu)),
            0x11 => OpCode::LdR16N16(R16::De, self.step_u16(mmu)),
            0x12 => OpCode::LdR16PtrA(R16::De),
            0x13 => OpCode::IncR16(R16::De),
            0x16 => OpCode::LdR8N8(R8::D, self.step_u8(mmu)),
            0x19 => OpCode::AddHlR16(R16::De),
            0x1A => OpCode::LdAR16Ptr(R16::De),
            0x1B => OpCode::DecR16(R16::De),
            0x1E => OpCode::LdR8N8(R8::E, self.step_u8(mmu)),
            0x22 => OpCode::LdHliPtrA,
            0x23 => OpCode::IncR16(R16::Hl),
            0x26 => OpCode::LdR8N8(R8::H, self.step_u8(mmu)),
            0x27 => OpCode::Daa,
            0x29 => OpCode::AddHlR16(R16::Hl),
            0x2A => OpCode::LdAHliPtr,
            0x2B => OpCode::DecR16(R16::Hl),
            0x2E => OpCode::LdR8N8(R8::L, self.step_u8(mmu)),
            0x2F => OpCode::Cpl,
            0x32 => OpCode::LdHldPtrA,
            0x33 => OpCode::IncR16(R16::Sp),
            0x36 => OpCode::LdHlPtrN8(self.step_u8(mmu)),
            0x37 => OpCode::Scf,
            0x39 => OpCode::AddHlR16(R16::Sp),
            0x3A => OpCode::LdAHldPtr,
            0x3B => OpCode::DecR16(R16::Sp),
            0x3E => OpCode::LdR8N8(R8::A, self.step_u8(mmu)),
            0x3F => OpCode::Ccf,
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
            // 0x76 => HALT
            0x77 => OpCode::LdHlPtrR8(R8::A),
            0x78 => OpCode::LdR8R8(R8::A, R8::B),
            0x79 => OpCode::LdR8R8(R8::A, R8::C),
            0x7A => OpCode::LdR8R8(R8::A, R8::D),
            0x7B => OpCode::LdR8R8(R8::A, R8::E),
            0x7C => OpCode::LdR8R8(R8::A, R8::H),
            0x7D => OpCode::LdR8R8(R8::A, R8::L),
            0x7E => OpCode::LdR8HlPtr(R8::A),
            0x7F => OpCode::LdR8R8(R8::A, R8::A),
            opcode @ 0x80..=0xBF => {
                OpCode::Alu(alu::Op::from_opcode(opcode), alu::Src::from_opcode(opcode)) // ADD/ADC/SUB/SBC/CP/AND/XOR/OR A, r8/[HL]
            }
            opcode if opcode & 0xC7 == 0xC6 => {
                let byte = self.step_u8(mmu);
                OpCode::Alu(alu::Op::from_opcode(opcode), alu::Src::N8(byte)) // ADD/ADC/SUB/SBC/CP/AND/XOR/OR A, n8
            }
            0xE0 => OpCode::LdhN16PtrA(0xFF00 | (self.step_u8(mmu) as u16)),
            0xE2 => OpCode::LdhCPtrA,
            0xE8 => OpCode::AddSpE8(self.step_u8(mmu).cast_signed()),
            0xEA => OpCode::LdhN16PtrA(self.step_u16(mmu)),
            0xF0 => OpCode::LdhAN16Ptr(0xFF00 | (self.step_u8(mmu) as u16)),
            0xF2 => OpCode::LdhACPtr,
            0xF8 => OpCode::LdHlSpe8(self.step_u8(mmu) as i8),
            0xF9 => OpCode::LdSpHl,
            0xFA => OpCode::LdhAN16Ptr(self.step_u16(mmu)),
            _ => todo!(),
        }
    }
}
