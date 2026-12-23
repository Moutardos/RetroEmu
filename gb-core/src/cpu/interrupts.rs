use crate::{cpu::{Cpu, opcodes::R16}, mmu::{HR, Interrupt, Mmu}, utils::{get_bit, set_bit}};

impl Cpu {
    // verifie si on peut executer un interrupt, doit etre appele apres l'execution d'un interrupt
    // renvoie un Option avec soit Some(Interrupt) et l'interrupt a executer, soit None sinon
    pub fn check_for_interrupts(&mut self, mmu: &mut Mmu) -> Option<Interrupt> {
        if !self.ime {
            return None;
        }

        let interrupt_enable = mmu.read(HR::IE as u16);
        let interrupt_flag = mmu.read(HR::IF as u16);
        if interrupt_flag | interrupt_enable == 0 {
            return None;
        }

        let interrupts = [Interrupt::VBlank, Interrupt::Lcd, Interrupt::Timer, Interrupt::Serial, Interrupt::Joypad];
        for interrupt in interrupts {
            if get_bit(interrupt_enable, interrupt.bit_pos()) && get_bit(interrupt_flag, interrupt.bit_pos()) {
                return Some(interrupt);
            }
        }
        None
    }

    pub fn handle_interrupt(&mut self, mmu: &mut Mmu, interrupt: Interrupt) {
        let interrupt_enable = mmu.read(HR::IE as u16);
        let mut interrupt_flag = mmu.read(HR::IF as u16);
        let mut sp = self.registers.get_r16(R16::Sp);

        // reset IME
        self.ime = false;

        // reset the IF bit corresponding to the interrupt
        set_bit(&mut interrupt_flag, interrupt.bit_pos(), false);
        mmu.write(HR::IF as u16, interrupt_flag);

        // two cpu waits
        self.tick(mmu);
        self.tick(mmu);

        // push pc to the stack
        let [low, high] = self.registers.get_r16(R16::Pc).to_le_bytes();
        sp -= 1;
        self.write_byte(mmu, sp, high);
        sp -= 1;
        self.write_byte(mmu, sp, low);
        self.registers.set_r16(R16::Sp, sp);

        // call interrupt handler
        self.registers.set_r16(R16::Pc, interrupt as u16);
        self.tick(mmu);
    }
}