use crate::{
    HardwareType,
    cpu::{
        opcodes::{OpCode, R8, R16},
        registers::Registers,
    },
    mmu::Mmu,
};

mod execute;
#[cfg(not(test))]
mod opcodes;
#[cfg(test)]
pub mod opcodes;
mod registers;

#[derive(Default, Debug)]
pub struct Cpu {
    registers: Registers,
    cycles: u32,
    is_halt: bool,
}

impl Cpu {
    pub fn after_boot_state(mode: HardwareType) -> Self {
        Self {
            registers: Registers::after_boot_state(mode),
            ..Default::default()
        }
    }

    fn tick(&mut self, mmu: &mut Mmu) {
        mmu.tick();
        self.cycles = self.cycles.wrapping_add(1);

        #[cfg(test)]
        mmu.cycles.push((None, None, String::from("---")));
    }

    // It's a wrapper from mmu.read() that also inform it that a cycle has passed
    fn read_byte(&mut self, mmu: &mut Mmu, addr: u16) -> u8 {
        let byte: u8 = mmu.read(addr);
        self.tick(mmu);

        #[cfg(test)]
        {
            mmu.cycles.pop();
            mmu.cycles.push((Some(addr), None, String::from("r-m")));
        }

        byte
    }

    // It's a wrapper from mmu.write() that also inform it that a cycle has passed
    fn write_byte(&mut self, mmu: &mut Mmu, addr: u16, byte: u8) {
        mmu.write(addr, byte);
        self.tick(mmu);

        #[cfg(test)]
        {
            mmu.cycles.pop();
            mmu.cycles
                .push((Some(addr), Some(byte), String::from("-wm")));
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
            _ => OpCode::NotImplemented(op),
        }
    }

    pub fn step(&mut self, mmu: &mut Mmu) {
        print!("{:#06X} = ", self.registers.get_r16(R16::Pc));
        if (self.is_halt) {
            self.tick(mmu);
            return;
        }
        let instruction = self.fetch_op(mmu);
        match instruction {
            OpCode::NotImplemented(code) => println!("{code:X} (not implemented)"),
            _ => println!("{instruction:?}"),
        }
        self.execute_op(mmu, instruction);
    }

    #[cfg(test)]
    pub fn registers(&mut self) -> &mut Registers {
        &mut self.registers
    }
}
