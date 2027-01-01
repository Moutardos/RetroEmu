use crate::{
    cpu::{Cpu, opcodes::R16},
    mmu::{HR, Mmu},
    utils::{get_bit, set_bit},
};

#[derive(Debug, Clone, Copy)]
#[repr(u16)]
pub enum Interrupt {
    VBlank = 0x0040,
    Lcd = 0x0048,
    Timer = 0x0050,
    Serial = 0x0058,
    Joypad = 0x0060,
}

impl Interrupt {
    const INTERRUPTS: [Interrupt; 5] = [
        Interrupt::VBlank,
        Interrupt::Lcd,
        Interrupt::Timer,
        Interrupt::Serial,
        Interrupt::Joypad,
    ];

    pub fn bit_pos(&self) -> u8 {
        match self {
            Interrupt::VBlank => 0,
            Interrupt::Lcd => 1,
            Interrupt::Timer => 2,
            Interrupt::Serial => 3,
            Interrupt::Joypad => 4,
        }
    }
}

impl Cpu {
    // checks if an interrupt is pending, returns an Option<Interrupt> with the interrupt to execute, or None if there are none
    pub fn interrupt_pending(&mut self, mmu: &mut Mmu) -> Option<Interrupt> {
        if !self.ime {
            return None;
        }

        let interrupt_enable = mmu.read(HR::IE as u16);
        let interrupt_flag = mmu.read(HR::IF as u16);
        if interrupt_flag | interrupt_enable == 0 {
            return None;
        }

        Interrupt::INTERRUPTS.into_iter().find(|&interrupt| {
            get_bit(interrupt_enable, interrupt.bit_pos())
                && get_bit(interrupt_flag, interrupt.bit_pos())
        })
    }

    pub fn halt(&mut self, mmu: &mut Mmu) {
        if !self.ime && self.interrupt_pending(mmu).is_some() {
            self.halt_bug = true;
        } else {
            self.is_halted = true;
        }
    }

    // handles and executes an interrupt
    pub fn interrupt_handler(&mut self, mmu: &mut Mmu, interrupt: Interrupt) {
        let interrupt_enable = mmu.read(HR::IE as u16);
        let mut interrupt_flag = mmu.read(HR::IF as u16);

        // reset IME
        self.ime = false;

        // reset the IF bit corresponding to the interrupt
        set_bit(&mut interrupt_flag, interrupt.bit_pos(), false);
        mmu.write(HR::IF as u16, interrupt_flag);

        // 2 Tick for internal decision
        self.tick(mmu);
        self.tick(mmu);
        // push pc to the stack, 3 ticks
        self.push_r16(mmu, R16::Pc);
        // call interrupt handler
        self.registers.set_r16(R16::Pc, interrupt as u16);
    }

    pub fn halt_handler(&mut self, mmu: &mut Mmu) {
        self.tick(mmu);

        let Some(interrupt) = self.interrupt_pending(mmu) else {
            // no interrupt is pending -> cpu stays asleep
            return;
        };

        self.is_halted = false;
        if self.ime {
            self.interrupt_handler(mmu, interrupt);
        }
    }
}
