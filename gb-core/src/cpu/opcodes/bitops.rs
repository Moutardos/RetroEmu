use crate::cpu::{
    Cpu,
    opcodes::{R8, bitshift::ShiftOp},
    registers::flags::{self, FLAG_C},
};

impl Cpu {
    // CB function, Z is set
    pub fn bitshift_r8(&mut self, reg: R8, op: ShiftOp) {
        let carry_in: bool = self.registers.get_flag(FLAG_C);
        let r8: u8 = self.registers.get_r8(&reg);

        let (res, carry_out) = op.apply(r8, carry_in);
        self.registers.set_r8(&reg, res);
        self.registers
            .set_flags(flags::from(res == 0, false, false, carry_out));
    }

    // Registre accumulate : Z always at 0
    pub fn bitshift_a(&mut self, op: ShiftOp) {
        let carry_in = self.registers.get_flag(FLAG_C);
        let ra: u8 = self.registers.get_r8(&R8::A);
        let (res, carry_out) = op.apply(ra, carry_in);
        self.registers.set_r8(&R8::A, res);
        self.registers
            .set_flags(flags::from(false, false, false, carry_out));
    }

    pub fn bitset_r8(&mut self, reg: R8)
    {
    }
    pub fn bitset_r8(&mut self, reg: R8)
    {
    }
    pub fn bitset_r8(&mut self, reg: R8)
    {
    }
}
