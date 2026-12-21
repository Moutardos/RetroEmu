use crate::{
    cpu::{
        Cpu,
        opcodes::{E8, N8, N16, R8, R16},
        registers::flags,
    },
    mmu::Mmu,
};

impl Cpu {
    pub fn load_r8_r8(&mut self, dest: R8, src: R8) {
        let val = self.registers.get_r8(&src);
        self.registers.set_r8(&dest, val);
    }

    pub fn load_r8_n8(&mut self, dest: R8, value: N8) {
        self.registers.set_r8(&dest, value);
    }

    pub fn load_r16_n16(&mut self, dest: R16, value: N16) {
        self.registers.set_r16(&dest, value);
    }

    pub fn load_hlptr_r8(&mut self, mmu: &mut Mmu, reg: R8) {
        let addr = self.registers.get_r16(&R16::Hl);
        let value = self.registers.get_r8(&reg);
        self.write_byte(mmu, addr, value);
    }

    pub fn load_hlptr_n8(&mut self, mmu: &mut Mmu, value: N8) {
        let addr = self.registers.get_r16(&R16::Hl);
        self.write_byte(mmu, addr, value);
    }

    pub fn load_r8_hlptr(&mut self, mmu: &mut Mmu, reg: R8) {
        let addr = self.registers.get_r16(&R16::Hl);
        let value = self.read_byte(mmu, addr);
        self.registers.set_r8(&reg, value);
    }

    pub fn load_r16ptr_a(&mut self, mmu: &mut Mmu, reg: R16) {
        let addr = self.registers.get_r16(&reg);
        self.write_byte(mmu, addr, self.registers.get_r8(&R8::A));
    }

    pub fn load_n16ptr_a(&mut self, mmu: &mut Mmu, addr: N16) {
        self.write_byte(mmu, addr, self.registers.get_r8(&R8::A));
    }

    pub fn loadhigh_cptr_a(&mut self, mmu: &mut Mmu) {
        let addr = u16::wrapping_add(0xFF00, self.registers.get_r8(&R8::C) as u16);
        self.write_byte(mmu, addr, self.registers.get_r8(&R8::A));
    }

    pub fn load_a_r16ptr(&mut self, mmu: &mut Mmu, reg: R16) {
        let addr = self.registers.get_r16(&reg);
        let value = self.read_byte(mmu, addr);
        self.registers.set_r8(&R8::A, value);
    }

    pub fn load_a_n16ptr(&mut self, mmu: &mut Mmu, addr: N16) {
        let value = self.read_byte(mmu, addr);
        self.registers.set_r8(&R8::A, value);
    }

    pub fn loadhigh_a_cptr(&mut self, mmu: &mut Mmu) {
        let addr = u16::wrapping_add(0xFF00, self.registers.get_r8(&R8::C) as u16);
        let value = self.read_byte(mmu, addr);
        self.registers.set_r8(&R8::A, value);
    }

    pub fn load_hli_a(&mut self, mmu: &mut Mmu) {
        let addr = self.registers.get_r16(&R16::Hl);
        self.write_byte(mmu, addr, self.registers.get_r8(&R8::A));
        self.registers.set_r16(&R16::Hl, addr.wrapping_add(1));
    }

    pub fn load_hld_a(&mut self, mmu: &mut Mmu) {
        let addr = self.registers.get_r16(&R16::Hl);
        self.write_byte(mmu, addr, self.registers.get_r8(&R8::A));
        self.registers.set_r16(&R16::Hl, addr.wrapping_sub(1));
    }

    pub fn load_a_hli(&mut self, mmu: &mut Mmu) {
        let addr = self.registers.get_r16(&R16::Hl);
        let value = self.read_byte(mmu, addr);
        self.registers.set_r8(&R8::A, value);
        self.registers.set_r16(&R16::Hl, addr.wrapping_add(1));
    }

    pub fn load_a_hld(&mut self, mmu: &mut Mmu) {
        let addr = self.registers.get_r16(&R16::Hl);
        let value = self.read_byte(mmu, addr);
        self.registers.set_r8(&R8::A, value);
        self.registers.set_r16(&R16::Hl, addr.wrapping_sub(1));
    }

    pub fn load_sp_n16(&mut self, value: N16) {
        self.registers.set_r16(&R16::Sp, value);
    }

    pub fn load_n16ptr_sp(&mut self, mmu: &mut Mmu, value: N16) {
        let sp = self.registers.get_r16(&R16::Sp);

        let addr1 = value;
        let value1 = sp as u8;

        let addr2 = value.wrapping_add(1);
        let value2 = (sp >> 8) as u8;

        self.write_byte(mmu, addr1, value1);
        self.write_byte(mmu, addr2, value2);
    }

    pub fn load_hl_spe8(&mut self, mmu: &mut Mmu, value: E8) {
        let sp = self.registers.get_r16(&R16::Sp);
        let sp_low_byte = sp as u8;
        let unsigned_value = value as u8;

        let half_carry = (sp_low_byte & 0x0F) + (unsigned_value & 0x0F) > 0x0F;
        let carry = sp_low_byte as u16 + unsigned_value as u16 > 0xFF;

        let flags = flags::from(false, false, half_carry, carry);
        self.registers.set_flags(flags);

        self.registers
            .set_r16(&R16::Hl, sp.wrapping_add_signed(value as i16));

        self.tick(mmu);
    }

    pub fn load_sp_hl(&mut self, mmu: &mut Mmu) {
        let value = self.registers.get_r16(&R16::Hl);
        self.registers.set_r16(&R16::Sp, value);
        self.tick(mmu);
    }
}
