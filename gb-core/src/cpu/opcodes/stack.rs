// SP point to the last byte available

use crate::{
    cpu::{
        Cpu,
        opcodes::{CC, N16, R16},
    },
    mmu::Mmu,
};

impl Cpu {
    fn push_u8(&mut self, mmu: &mut Mmu, value: u8) {
        let sp: u16 = self.registers.get_dec_sp();
        self.write_byte(mmu, sp, value);
    }

    fn pop_u8(&mut self, mmu: &mut Mmu) -> u8 {
        let sp: u16 = self.registers.get_inc_sp();
        self.read_byte(mmu, sp)
    }

    // 3 M-cycle
    // shared by PUSH r16, CALL and RST
    pub fn push_u16(&mut self, mmu: &mut Mmu, value: N16) {
        let [low, high] = value.to_le_bytes();

        // Tick is necessary, just the time passing by..
        self.tick(mmu);
        self.push_u8(mmu, high);
        self.push_u8(mmu, low);
    }

    // 2 M-cycle
    // Pop r16
    pub fn pop_u16(&mut self, mmu: &mut Mmu) -> N16 {
        let low: u8 = self.pop_u8(mmu);
        let high: u8 = self.pop_u8(mmu);
        u16::from_le_bytes([low, high])
    }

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
