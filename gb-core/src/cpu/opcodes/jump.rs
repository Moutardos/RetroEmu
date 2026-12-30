use crate::{
    cpu::{
        Cpu,
        opcodes::{CC, E8, N8, N16, R16},
        registers::flags::{FLAG_C, FLAG_Z},
    },
    mmu::Mmu,
};

impl Cpu {
    fn cond_met(&self, cond: CC) -> bool {
        match cond {
            CC::Z => self.registers.get_flag(FLAG_Z),
            CC::Nz => !self.registers.get_flag(FLAG_Z),
            CC::C => self.registers.get_flag(FLAG_C),
            CC::Nc => !self.registers.get_flag(FLAG_C),
        }
    }

    // Move the pc pointer, need to tick
    fn go_to(&mut self, mmu: &mut Mmu, addr: N16) {
        self.registers.set_r16(R16::Pc, addr);
        self.tick(mmu);
    }

    /// JUMP
    pub fn jump_n16(&mut self, mmu: &mut Mmu, addr: N16) {
        self.go_to(mmu, addr);
    }

    // Jump if condition is met
    pub fn jump_cond_n16(&mut self, mmu: &mut Mmu, cond: CC, addr: N16) {
        if self.cond_met(cond) {
            self.go_to(mmu, addr);
        }
    }

    // Useful since it's the only jump which doesn't tick
    pub fn jump_hl(&mut self) {
        let addr: N16 = self.registers.get_r16(R16::Hl);
        self.registers.set_r16(R16::Pc, addr);
    }

    pub fn jumprel_e8(&mut self, mmu: &mut Mmu, offset: E8) {
        let pc: N16 = self.registers.get_r16(R16::Pc);
        self.go_to(mmu, pc.wrapping_add_signed(i16::from(offset)));
    }

    pub fn jumprel_cond_e8(&mut self, mmu: &mut Mmu, cond: CC, offset: E8) {
        if self.cond_met(cond) {
            self.jumprel_e8(mmu, offset);
        }
    }

    /// CALL - RET
    /// Store the PC in stack before going to addr 
    // The tick is the one inside push, no go_to
    pub fn call_n16(&mut self, mmu: &mut Mmu, addr: N16) {
        let return_addr: N16 = self.registers.get_r16(R16::Pc);
        self.push_u16(mmu, return_addr);
        self.registers.set_r16(R16::Pc, addr);
    }

    pub fn call_cond_n16(&mut self, mmu: &mut Mmu, cond: CC, addr: N16) {
        if self.cond_met(cond) {
            self.call_n16(mmu, addr);
        }
    }

    // RST is a call with the value inside vector, minimal tick
    pub fn rst_vec(&mut self, mmu: &mut Mmu, vector: N8) {
        self.call_n16(mmu, N16::from(vector));
    }

    // Ret, go_to the adressed stored in stack
    pub fn ret(&mut self, mmu: &mut Mmu) {
        let addr: N16 = self.pop_u16(mmu);
        self.go_to(mmu, addr);
    }

    // Tick anyway
    pub fn ret_cond(&mut self, mmu: &mut Mmu, cond: CC) {
        self.tick(mmu);
        if self.cond_met(cond) {
            self.ret(mmu);
        }
    }

    // Ret but instantly put ime to true
    pub fn ret_interrupt(&mut self, mmu: &mut Mmu) {
        self.ret(mmu);
        self.ime = true;
        self.ime_scheduled = false;
    }
}
