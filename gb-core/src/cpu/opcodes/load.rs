use crate::{cpu::{Cpu, opcodes::{E8, N8, N16, R8, R16}}, mmu::Mmu};

impl Cpu {
    pub fn load_r8_r8(&mut self, dest: R8, src: R8) {
        let val = self.get_r8(src);
        self.set_r8(dest, val);
    }

    pub fn load_r8_n8(&mut self, dest: R8, value: N8) {
        self.set_r8(dest, value);
    }

    pub fn load_r16_n16(&mut self, dest: R16, value: N16) {
        self.set_r16(dest, value);
    }

    pub fn load_hlptr_r8(&mut self, mmu: &mut Mmu, reg: R8) {
        let addr = self.get_r16(R16::Hl);
        let value = self.get_r8(reg);
        self.write_mem(mmu, addr, value);
    }

    pub fn load_hlptr_n8(&mut self, mmu: &mut Mmu, value: N8) {
        let addr = self.get_r16(R16::Hl);
        self.write_mem(mmu, addr, value);
    }

    pub fn load_r8_hlptr(&mut self, mmu: &mut Mmu, reg: R8) {
        let addr = self.get_r16(R16::Hl);
        let value = self.read_mem(mmu, addr);
        self.set_r8(reg, value);
    }

    pub fn load_r16ptr_a(&mut self, mmu: &mut Mmu, reg: R16) {
        let addr = self.get_r16(reg);
        self.write_mem(mmu, addr, self.a);
    }

    pub fn load_n16ptr_a(&mut self, mmu: &mut Mmu, addr: N16) {
        self.write_mem(mmu, addr, self.a);
    }

    pub fn loadhigh_cptr_a(&mut self, mmu: &mut Mmu) {
        let addr = 0xFF00 + (self.c as u16);
        self.write_mem(mmu, addr, self.a);
    }

    pub fn load_a_r16ptr(&mut self, mmu: &mut Mmu, reg: R16) {
        let addr = self.get_r16(reg);
        let value = self.read_mem(mmu, addr);
        self.a = value;
    }

    pub fn load_a_n16ptr(&mut self, mmu: &mut Mmu, addr: N16) {
        let value = self.read_mem(mmu, addr);
        self.a = value;
    }

    pub fn loadhigh_a_cptr(&mut self, mmu: &mut Mmu) {
        let addr = 0xFF00 + (self.c as u16);
        let value = self.read_mem(mmu, addr);
        self.a = value;
    }

    pub fn load_hli_a(&mut self, mmu: &mut Mmu) {
        let addr = self.get_r16(R16::Hl);
        self.write_mem(mmu, addr, self.a);
        self.set_r16(R16::Hl, addr + 1);
    }

    pub fn load_hld_a(&mut self, mmu: &mut Mmu) {
        let addr = self.get_r16(R16::Hl);
        self.write_mem(mmu, addr, self.a);
        self.set_r16(R16::Hl, addr - 1);
    }

    pub fn load_a_hli(&mut self, mmu: &mut Mmu) {
        let addr = self.get_r16(R16::Hl);
        self.a = self.read_mem(mmu, addr);
        self.set_r16(R16::Hl, addr + 1);
    }

    pub fn load_a_hld(&mut self, mmu: &mut Mmu) {
        let addr = self.get_r16(R16::Hl);
        self.a = self.read_mem(mmu, addr);
        self.set_r16(R16::Hl, addr - 1);
    }

    pub fn load_sp_n16(&mut self, value: N16) {
        self.sp = value;
    }

    pub fn load_n16ptr_sp(&mut self, mmu: &mut Mmu, value: N16) {
        // a tester, pas sur de ce que je fais ici
        let addr1 = value;
        let value1 = (self.sp & 0xFF) as u8;

        let addr2 = value.wrapping_add(1);
        let value2 = (self.sp >> 8) as u8;

        self.write_mem(mmu, addr1, value1);
        self.write_mem(mmu, addr2, value2);
    }

    pub fn load_hl_spe8(&mut self, mmu: &mut Mmu, _value: E8) {
        todo!()
    }

    pub fn load_sp_hl(&mut self, mmu: &mut Mmu) {
        let value = self.get_r16(R16::Hl);
        self.sp = value;
        self.tick(mmu);
    }
}