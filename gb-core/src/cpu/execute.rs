use crate::cpu::{Cpu, opcodes::OpCode};

impl Cpu {
    pub fn execute_op(&mut self, opcode: OpCode) {
        // ici on appelle les fonctions dans cpu/opcodes/
        match opcode {
            OpCode::Nop => {}
            _ => todo!()
        }
    }
}