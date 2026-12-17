use crate::cpu::{Cpu, opcodes::OpCode, opcodes::bitshift::ShiftOp};
impl Cpu {
    pub fn execute_op(&mut self, opcode: OpCode) {
        // ici on appelle les fonctions dans cpu/opcodes/
        match opcode {
            OpCode::Nop => {}
            OpCode::RlcR8(r8) => self.bitshift_r8(r8, ShiftOp::Rlc),
            OpCode::RlR8(r8) => self.bitshift_r8(r8, ShiftOp::Rl),
            OpCode::RlcA => self.bitshift_a(ShiftOp::Rlc),
            _ => todo!(),
        }
    }
}
