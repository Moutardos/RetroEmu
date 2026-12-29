use crate::{cpu::{
    Cpu,
    opcodes::{R8Hl, U3, shiftop::ShiftOp},
    registers::flags::{self, FLAG_C, FLAG_H, FLAG_N, FLAG_Z},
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

    // SET b3,r8: met le bit a 1. Aucun flag touche.
    // 2 cycles, 4 sur [HL] (lecture + reecriture).
    pub fn bitset_r8(&mut self, reg: R8Hl, bit_index: U3, mmu: &mut Mmu) {
        let r8: u8 = self.read_r8(mmu, reg);
        self.write_r8(mmu, reg, r8 | (1 << bit_index));
    }

    // RES b3,r8: met le bit a 0. Aucun flag touche.
    // 2 cycles, 4 sur [HL].
    pub fn bitz_r8(&mut self, reg: R8Hl, bit_index: U3, mmu: &mut Mmu) {
        let r8: u8 = self.read_r8(mmu, reg);
        self.write_r8(mmu, reg, r8 & !(1 << bit_index));
    }

    // BIT b3,r8: Z = bit teste a zero, N = 0, H = 1, C INCHANGE.
    // 2 cycles, 3 sur [HL]: on lit mais on ne reecrit pas.
    pub fn bitget_r8(&mut self, reg: R8Hl, bit_index: U3, mmu: &mut Mmu) {
        let r8: u8 = self.read_r8(mmu, reg);

        // set_flag un par un, pas set_flags(flags::from(..)): C doit survivre
        // et flags::from ne sait pas exprimer "inchange".
        self.registers.set_flag(FLAG_Z, (r8 & (1 << bit_index)) == 0);
        self.registers.set_flag(FLAG_N, false);
        self.registers.set_flag(FLAG_H, true);
    }
}
