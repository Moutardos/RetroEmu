use crate::{
    cpu::{
        opcodes::{OpCode, R8, R8Hl, R16},
        registers::Registers,
    },
    mmu::Mmu,
};

mod fetch;
mod execute;
mod opcodes;
mod registers;

#[derive(Default, Debug)]
pub struct Cpu {
    registers: Registers,
    cycles: u32,
    // Interrupt Master Enable.
    ime: bool,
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
}
