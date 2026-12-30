use crate::{
    cpu::{
        Cpu,
        opcodes::{CC, R16},
    },
    mmu::Mmu,
};

impl Cpu {
    pub fn push_r16(&mut self, mmu: &mut Mmu, reg: R16) {
        let mut sp = self.registers.get_r16(R16::Sp);
        let [low, high] = self.registers.get_r16(reg).to_le_bytes();

        sp -= 1;
        self.write_byte(mmu, sp, high);

        sp -= 1;
        self.write_byte(mmu, sp, low);

        self.registers.set_r16(R16::Sp, sp);
        self.tick(mmu);
    }

    pub fn pop_r16(&mut self, mmu: &mut Mmu, reg: R16) {
        let mut sp = self.registers.get_r16(R16::Sp);

        let low = self.read_byte(mmu, sp);
        sp += 1;

        let high = self.read_byte(mmu, sp);
        sp += 1;

        self.registers.set_r16(reg, u16::from_le_bytes([low, high]));
        self.registers.set_r16(R16::Sp, sp);
    }
}
