use crate::{
    cpu::{
        Cpu,
        opcodes::{OpCode, R8::A, R8Hl},
    },
    mmu::Mmu,
};

impl Cpu {
    pub fn execute_op(&mut self, mmu: &mut Mmu, opcode: OpCode) {
        // ici on appelle les fonctions dans cpu/opcodes/
        match opcode {
            OpCode::Nop => {}
            OpCode::LdR8R8(dest, src) => self.load_r8_r8(dest, src),
            OpCode::LdR8N8(dest, value) => self.load_r8_n8(dest, value),
            OpCode::LdR16N16(dest, value) => self.load_r16_n16(dest, value),
            OpCode::LdHlPtrR8(reg) => self.load_hlptr_r8(mmu, reg),
            OpCode::LdHlPtrN8(value) => self.load_hlptr_n8(mmu, value),
            OpCode::LdR8HlPtr(reg) => self.load_r8_hlptr(mmu, reg),
            OpCode::LdR16PtrA(reg) => self.load_r16ptr_a(mmu, reg),
            OpCode::LdN16PtrA(value) => self.load_n16ptr_a(mmu, value),
            OpCode::LdhN16PtrA(value) => self.load_n16ptr_a(mmu, value),
            OpCode::LdhCPtrA => self.loadhigh_cptr_a(mmu),
            OpCode::LdAR16Ptr(reg) => self.load_a_r16ptr(mmu, reg),
            OpCode::LdAN16Ptr(value) => self.load_a_n16ptr(mmu, value),
            OpCode::LdhAN16Ptr(value) => self.load_a_n16ptr(mmu, value),
            OpCode::LdhACPtr => self.loadhigh_a_cptr(mmu),
            OpCode::LdHliPtrA => self.load_hli_a(mmu),
            OpCode::LdHldPtrA => self.load_hld_a(mmu),
            OpCode::LdAHliPtr => self.load_a_hli(mmu),
            OpCode::LdAHldPtr => self.load_a_hld(mmu),
            OpCode::LdSpN16(value) => self.load_sp_n16(value),
            OpCode::LdN16PtrSp(value) => self.load_n16ptr_sp(mmu, value),
            OpCode::LdHlSpe8(value) => self.load_hl_spe8(mmu, value),
            OpCode::LdSpHl => self.load_sp_hl(mmu),
            OpCode::Shift(op_index, r8) => self.shift(r8, op_index, mmu, true),
            OpCode::ShiftA(op_index) => self.shift(R8Hl::Reg(A), op_index, mmu, false),
            OpCode::BitGet(bit_index, r8) => self.bitget_r8(r8, bit_index, mmu),
            OpCode::BitRes(bit_index, r8) => self.bitz_r8(r8, bit_index, mmu),
            OpCode::BitSet(bit_index, r8) => self.bitset_r8(r8, bit_index, mmu),
            OpCode::Jp(addr) => self.jump_n16(mmu, addr),
            OpCode::JpCond(cond, addr) => self.jump_cond_n16(mmu, cond, addr),
            OpCode::JpHl => self.jump_hl(),
            OpCode::Jr(offset) => self.jumprel_e8(mmu, offset),
            OpCode::JrCond(cond, offset) => self.jumprel_cond_e8(mmu, cond, offset),
            OpCode::Call(addr) => self.call_n16(mmu, addr),
            OpCode::CallCond(cond, addr) => self.call_cond_n16(mmu, cond, addr),
            OpCode::Rst(vector) => self.rst_vec(mmu, vector),
            OpCode::Ret => self.ret(mmu),
            OpCode::RetCond(cond) => self.ret_cond(mmu, cond),
            OpCode::RetI => self.ret_interrupt(mmu),
            // OpCode::RlcA => self.shift(ShiftOp::Rlc, mmu),
            OpCode::Alu(op, src) => self.alu(op, src),
            OpCode::Step8(op, reg) => self.step8(op, reg, mmu),
            OpCode::AddHlR16(src) => self.add_hl_r16(src, mmu),
            OpCode::AddSpE8(value) => self.add_sp_e8(value, mmu),
            OpCode::IncR16(reg) => self.inc_r16(reg, mmu),
            OpCode::DecR16(reg) => self.dec_r16(reg, mmu),
            OpCode::Cpl => self.cpl(),
            OpCode::Ccf => self.ccf(),
            OpCode::Scf => self.scf(),
            OpCode::Daa => self.daa(),
            OpCode::PushR16(reg) => self.push_r16(mmu, reg),
            OpCode::PopR16(reg) => self.pop_r16(mmu, reg),
            OpCode::Halt => self.halt(mmu),
            OpCode::Di => {
                self.ime = false;
                self.ime_scheduled = false;
            }
            OpCode::Ei => self.ime_scheduled = true,
            _ => todo!(),
        }
    }
}
