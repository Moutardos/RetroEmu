use crate::cpu::{
    Cpu, Mmu,
    opcodes::{E8, R8, R16},
    registers::flags,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Add,
    Adc,
    Sub,
    Sbc,
    Cp,
    Inc,
    Dec,
    And,
    Xor,
    Or,
}

impl Op {
    fn uses_carry(self) -> bool {
        self == Self::Adc || self == Self::Sbc
    }
    fn discards_result(self) -> bool {
        self == Self::Cp
    }
    pub fn from_opcode(opcode: u8) -> Self {
        if opcode >= 0x80 {
            return match (opcode >> 3) % 8 {
                0 => Self::Add,
                1 => Self::Adc,
                2 => Self::Sub,
                3 => Self::Sbc,
                4 => Self::And,
                5 => Self::Xor,
                6 => Self::Or,
                7 => Self::Cp,
                _ => unreachable!(),
            };
        }
        let is_inc = matches!(opcode & 0xF, 0x4 | 0xC);
        if is_inc { Self::Inc } else { Self::Dec }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Src {
    R8(R8),
    Hl,
    N8(u8),
}

impl Src {
    pub fn from_opcode(mut opcode: u8) -> Self {
        if opcode < 0x80 {
            opcode >>= 3;
        }
        match opcode % 8 {
            0 => Self::R8(R8::B),
            1 => Self::R8(R8::C),
            2 => Self::R8(R8::D),
            3 => Self::R8(R8::E),
            4 => Self::R8(R8::H),
            5 => Self::R8(R8::L),
            6 => Self::Hl,
            7 => Self::R8(R8::A),
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Arith {
    Add,
    Sub,
}

impl Cpu {
    pub fn alu(&mut self, op: Op, src: Src, mmu: &mut Mmu) {
        let a = self.registers.get_r8(R8::A);
        let value = self.read_src(src, mmu);
        let carry = u8::from(op.uses_carry() && self.registers.get_flag(flags::FLAG_C));

        let result = match op {
            Op::Add | Op::Adc => self.arith(Arith::Add, a, value, carry),
            Op::Sub | Op::Sbc | Op::Cp => self.arith(Arith::Sub, a, value, carry),
            Op::Inc => self.arith_step8(Arith::Add, value),
            Op::Dec => self.arith_step8(Arith::Sub, value),
            Op::And | Op::Or | Op::Xor => self.bitwise(op, a, value),
        };

        self.set_result(result, op, src, mmu);
    }

    pub fn add_hl_r16(&mut self, src: R16, mmu: &mut Mmu) {
        let value = self.registers.get_r16(src);
        let hl = self.registers.get_r16(R16::Hl);
        let (res, overflow) = hl.overflowing_add(value);

        self.registers.set_flags(flags::from(
            self.registers.get_flag(flags::FLAG_Z),
            false,
            Self::half_overflowing_add(hl, value, 0, 0xFFF),
            overflow,
        ));
        self.registers.set_r16(R16::Hl, res);

        self.tick(mmu);
    }

    pub fn add_sp_e8(&mut self, value: E8, mmu: &mut Mmu) {
        let sp = self.registers.get_r16(R16::Sp);
        let res = sp.wrapping_add_signed(i16::from(value));
        let value_u16 = u16::from(value.cast_unsigned());

        self.registers.set_flags(flags::from(
            false,
            false,
            Self::half_overflowing_add(sp, value_u16, 0, 0xF),
            Self::half_overflowing_add(sp, value_u16, 0, 0xFF),
        ));
        self.registers.set_r16(R16::Sp, res);

        self.tick(mmu);
        self.tick(mmu);
    }

    pub fn inc_r16(&mut self, reg: R16, mmu: &mut Mmu) {
        self.arith_step16(Arith::Add, reg, mmu);
    }

    pub fn dec_r16(&mut self, reg: R16, mmu: &mut Mmu) {
        self.arith_step16(Arith::Sub, reg, mmu);
    }

    pub fn cpl(&mut self) {
        self.registers.set_r8(R8::A, !self.registers.get_r8(R8::A));
        self.registers.set_flag(flags::FLAG_N | flags::FLAG_H, true);
    }

    pub fn ccf(&mut self) {
        self.xcf(!self.registers.get_flag(flags::FLAG_C));
    }

    pub fn scf(&mut self) {
        self.xcf(true);
    }

    pub fn daa(&mut self) {
        let mut a = self.registers.get_r8(R8::A);
        let n = self.registers.get_flag(flags::FLAG_N);
        let h = self.registers.get_flag(flags::FLAG_H);
        let c = self.registers.get_flag(flags::FLAG_C);
        let mut adjustment = 0;

        if n {
            if h {
                adjustment += 6;
            }
            if c {
                adjustment += 0x60;
            }
            a = a.wrapping_sub(adjustment);
        } else {
            if h || a & 0xF > 9 {
                adjustment += 6;
            }
            if c || a > 0x99 {
                adjustment += 0x60;
                self.registers.set_flag(flags::FLAG_C, true);
            }
            a = a.wrapping_add(adjustment);
        }

        self.registers.set_r8(R8::A, a);
        self.registers.set_flag(flags::FLAG_Z, a == 0);
        self.registers.set_flag(flags::FLAG_H, false);
    }

    fn arith(&mut self, arith: Arith, a: u8, value: u8, carry: u8) -> u8 {
        let sub = arith == Arith::Sub;
        let overflow_op = [u8::overflowing_add, u8::overflowing_sub][usize::from(sub)];
        let half_overflow_op =
            [Self::half_overflowing_add, Self::half_overflowing_sub][usize::from(sub)];

        let (tmp, overflow1) = overflow_op(a, value);
        let (result, overflow2) = overflow_op(tmp, carry);

        self.registers.set_flags(flags::from(
            result == 0,
            sub,
            half_overflow_op(a, value, carry, 0xF),
            overflow1 || overflow2,
        ));
        result
    }

    fn arith_step8(&mut self, arith: Arith, value: u8) -> u8 {
        let carry = self.registers.get_flag(flags::FLAG_C);
        let result = self.arith(arith, value, 1, 0);
        self.registers.set_flag(flags::FLAG_C, carry);
        result
    }

    fn arith_step16(&mut self, arith: Arith, reg: R16, mmu: &mut Mmu) {
        let value = self.registers.get_r16(reg);
        let wrapping_op = [u16::wrapping_add, u16::wrapping_sub][usize::from(arith == Arith::Sub)];
        self.registers.set_r16(reg, wrapping_op(value, 1));
        self.tick(mmu);
    }

    fn bitwise(&mut self, op: Op, a: u8, value: u8) -> u8 {
        let result = match op {
            Op::And => a & value,
            Op::Or => a | value,
            Op::Xor => a ^ value,
            _ => unreachable!("{op:?} is not a valid bitwise instruction"),
        };

        self.registers
            .set_flags(flags::from(result == 0, false, op == Op::And, false));
        result
    }

    fn read_src(&mut self, src: Src, mmu: &mut Mmu) -> u8 {
        match src {
            Src::R8(r) => self.registers.get_r8(r),
            Src::Hl => self.read_byte(mmu, self.registers.get_r16(R16::Hl)),
            Src::N8(v) => v,
        }
    }

    fn set_result(&mut self, result: u8, op: Op, src: Src, mmu: &mut Mmu) {
        if op.discards_result() {
            return;
        }
        if op == Op::Inc || op == Op::Dec {
            match src {
                Src::R8(reg) => self.registers.set_r8(reg, result),
                Src::Hl => {
                    let hl = self.registers.get_r16(R16::Hl);
                    self.write_byte(mmu, hl, result);
                }
                Src::N8(_) => unreachable!("No INC/DEC operation for n8"),
            }
        } else {
            self.registers.set_r8(R8::A, result);
        }
    }

    fn xcf(&mut self, value: bool) {
        self.registers.set_flags(flags::from(
            self.registers.get_flag(flags::FLAG_Z),
            false,
            false,
            value,
        ));
    }

    fn half_overflowing_add<T: Into<u16>>(a: T, b: T, c: T, mask: T) -> bool {
        let (a, b, c, mask) = (a.into(), b.into(), c.into(), mask.into());
        (a & mask) + (b & mask) + c > mask
    }

    fn half_overflowing_sub(a: u8, b: u8, c: u8, mask: u8) -> bool {
        (a & mask) < (b & mask) + c
    }
}
