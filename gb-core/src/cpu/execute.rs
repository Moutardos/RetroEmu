use crate::{
    cpu::{Cpu, opcodes::OpCode},
    mmu::Mmu,
};

impl Cpu {
    pub fn execute_op(&mut self, mmu: &mut Mmu, opcode: OpCode) {
        // ici on appelle les fonctions dans cpu/opcodes/
        match opcode {
            OpCode::Nop => {}
            _ => todo!(),
        }
    }
}
