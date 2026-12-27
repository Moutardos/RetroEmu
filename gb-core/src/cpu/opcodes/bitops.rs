use crate::{cpu::{
    Cpu,
    opcodes::{R8, R8Hl, shiftop::ShiftOp},
    registers::flags::{self, FLAG_C},
}, mmu::Mmu};

impl Cpu {
    // CB function, Z is set
    pub fn shift(&mut self, reg: R8Hl, op_index: u8, mmu: &mut Mmu, flag_z: bool) {
        let carry_in: bool = self.registers.get_flag(FLAG_C);
        let r8: u8 = self.read_r8(mmu, reg);
        let op: ShiftOp = ShiftOp::from_byte(op_index);

        let (res, carry_out) = op.apply(r8, carry_in);
        self.write_r8(mmu, reg, res);
        self.registers
            .set_flags(flags::from(flag_z && res == 0, false, false, carry_out));
    }

    pub fn bitset_r8(&mut self, reg: R8) {
        todo!()
    }
    pub fn bitz_r8(&mut self, reg: R8) {
        todo!()
    }
    pub fn bitget_r8(&mut self, reg: R8) {
        todo!()
    }
}
