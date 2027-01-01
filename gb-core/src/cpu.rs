use log::{debug, trace};

use crate::{
    HardwareType,
    cpu::{
        opcodes::{OpCode, R8Hl, R16},
        registers::Registers,
    },
    mmu::Mmu,
};
use std::fmt::{self, Write};

mod execute;
mod fetch;
mod interrupts;
#[cfg(not(test))]
mod opcodes;
#[cfg(test)]
pub mod opcodes;
mod registers;

#[derive(Default, Debug, Copy, Clone, PartialEq, Eq)]
pub struct Cpu {
    registers: Registers,
    ime: bool,
    ime_scheduled: bool,
    is_halted: bool,
    halt_bug: bool,
    cycles: u32,
}

impl std::fmt::Display for Cpu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CPU  cycles={}  IME={}", self.cycles, u8::from(self.ime));
        if self.ime_scheduled {
            write!(f, " EI-SCHEDULE")?;
        }
        if self.is_halted {
            write!(f, " HALTED")?;
        }
        if self.halt_bug {
            write!(f, " HALT-BUG")?;
        }
        for line in self.registers.to_string().lines() {
            write!(f, "\n  {line}");
        }
        Ok(())
    }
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

    pub fn step(&mut self, mmu: &mut Mmu) {
        if self.is_halted {
            self.halt_handler(mmu); // always ticks at least once
            return;
        }

        // checks and handles interrupts
        if let Some(interrupt) = self.interrupt_pending(mmu) {
            self.interrupt_handler(mmu, interrupt);
        }
        if self.ime_scheduled {
            // delay for enabling ime with EI
            self.ime_scheduled = false;
            self.ime = true;
        }

        let mut instruction_log = format!("{:#06X} = ", self.registers.get_r16(R16::Pc));

        // fetches the opcode and converts it to an instruction
        let instruction = self.fetch_op(mmu);

        match instruction {
            OpCode::NotImplemented(code) => write!(instruction_log, "{code:02X} (not implemented)"),
            _ => write!(instruction_log, "{instruction:?}"),
        };
        trace!("{instruction_log}");
        // executes the instruction
        self.execute_op(mmu, instruction);
    }

    #[cfg(test)]
    pub fn registers(&mut self) -> &mut Registers {
        &mut self.registers
    }
}
