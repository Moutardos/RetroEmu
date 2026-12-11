use crate::{cpu::{Cpu, opcodes::{N8, N16, R8, R16}}, mmu::Mmu};

impl Cpu {
    fn load_r8_r8(&mut self, dest: R8, src: R8) {
        let val = self.get_r8(src);
        self.set_r8(dest, val);
    }

    fn load_r8_n8(&mut self, dest: R8, value: N8) {
        self.set_r8(dest, value);
    }

    fn load_r16_n16(&mut self, dest: R16, value: N16) {
        self.set_r16(dest, value);
    }

    fn load_hlptr_r8(&mut self, mmu: &mut Mmu, reg: R8) {
        let addr = self.get_r16(R16::Hl);
        let value = self.get_r8(reg);
        self.write_mem(mmu, addr, value);
    }

    fn load_hlptr_n8(&mut self, mmu: &mut Mmu, value: N8) {
        let addr = self.get_r16(R16::Hl);
        self.write_mem(mmu, addr, value);
    }

    fn load_r8_hlptr(&mut self, mmu: &mut Mmu, reg: R8) {
        let addr = self.get_r16(R16::Hl);
        let value = self.read_mem(mmu, addr);
        self.set_r8(reg, value);
    }

    fn load_r16ptr_a(&mut self, mmu: &mut Mmu, reg: R16) {
        let addr = self.get_r16(reg);
        let value = self.get_r8(R8::A);
        self.write_mem(mmu, addr, value);
    }

    fn load_n16ptr_a(&mut self, mmu: &mut Mmu, addr: N16) {
        let value = self.get_r8(R8::A);
        self.write_mem(mmu, addr, value);
    }
}