use crate::{
    cpu::{
        opcodes::{OpCode, R8, R8Hl, R16},
        registers::Registers,
    },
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

    // [hl] work as a register and need to be read from mmu
    pub fn read_r8(&mut self, mmu: &mut Mmu, r: R8Hl) -> u8 {
        match r {
            R8Hl::Reg(reg) => self.registers.get_r8(reg), // 0 tick
            R8Hl::Hl => {
                let addr = self.registers.get_r16(R16::Hl);
                self.read_byte(mmu, addr) // 1 tick
            }
        }
    }

    pub fn write_r8(&mut self, mmu: &mut Mmu, r: R8Hl, value: u8) {
        match r {
            R8Hl::Reg(reg) => self.registers.set_r8(reg, value),
            R8Hl::Hl => {
                let addr = self.registers.get_r16(R16::Hl);
                self.write_byte(mmu, addr, value);
            }
        }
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
            0x06 => OpCode::LdR8N8(R8::B, self.step_u8(mmu)),
            0x08 => OpCode::LdN16PtrSp(self.step_u16(mmu)),
            0x0A => OpCode::LdAR16Ptr(R16::Bc),
            0x0E => OpCode::LdR8N8(R8::C, self.step_u8(mmu)),
            0x11 => OpCode::LdR16N16(R16::De, self.step_u16(mmu)),
            0x12 => OpCode::LdR16PtrA(R16::De),
            0x16 => OpCode::LdR8N8(R8::D, self.step_u8(mmu)),
            0x1A => OpCode::LdAR16Ptr(R16::De),
            0x1E => OpCode::LdR8N8(R8::E, self.step_u8(mmu)),
            0x22 => OpCode::LdHliPtrA,
            0x26 => OpCode::LdR8N8(R8::H, self.step_u8(mmu)),
            0x2A => OpCode::LdAHliPtr,
            0x2E => OpCode::LdR8N8(R8::L, self.step_u8(mmu)),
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
            0xCB => self.fetch_cb(mmu),
            0xE0 => OpCode::LdhN16PtrA(0xFF00 | (self.step_u8(mmu) as u16)),
            0xE2 => OpCode::LdhCPtrA,
            0xEA => OpCode::LdhN16PtrA(self.step_u16(mmu)),
            0xF0 => OpCode::LdhAN16Ptr(0xFF00 | (self.step_u8(mmu) as u16)),
            0xF2 => OpCode::LdhACPtr,
            0xF8 => OpCode::LdHlSpe8(self.step_u8(mmu) as i8),
            0xF9 => OpCode::LdSpHl,
            0xFA => OpCode::LdhAN16Ptr(self.step_u16(mmu)),
            _ => todo!(),
        }
    }

    // On 1 byte of CB:
    // O: Operation type 2 bits
    // N: Left  3 bits
    // R: Register8
    // O O N N N R R R
    // TODO: fonction helper pour extraire les registres dans opcode
    fn fetch_cb(&mut self, mmu: &mut Mmu) -> OpCode {
        let op_cb = self.step_u8(mmu);
        let operation = op_cb >> 6;
        let n = op_cb >> 3 & 0x07;
        let register = R8Hl::from_bits(op_cb & 0x07);
        match op_cb >> 6 {
            // Todo: en theorie je pourrais faire Opcode::Shift(n, register), je sais pas si
            // ca rend l'opcode de base trop abstrait vous me dites
            // Operation 0: Bitshift
            0x00 => match n {
                0x0 => OpCode::RlcR8(register),
                0x1 => OpCode::RrcR8(register),
                0x2 => OpCode::RlR8(register),
                0x3 => OpCode::RrR8(register),
                0x4 => OpCode::SlaR8(register),
                0x5 => OpCode::SraR8(register),
                0x6 => OpCode::Swap(register),
                0x7 => OpCode::SrlR8(register),
                _ => unreachable!(),
            },
            0x01 => OpCode::Nop, // Operation 1 GetBit:   L = Bit index          R = Register8
            0x02 => OpCode::Nop, // Operation 2 BitTo0:   L = Bit index          R = Register8
            0x03 => OpCode::Nop, // Operation 3 SetBit:   L = Bit index          R = Register8
            _ => todo!(),
        }
    }
}
