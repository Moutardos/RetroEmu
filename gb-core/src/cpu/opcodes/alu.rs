use crate::cpu::{
    Cpu, Mmu,
    opcodes::{E8, R8, R8Hl, R16, U3},
    registers::flags,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Add,
    Adc,
    Sub,
    Sbc,
    Cp,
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
    pub fn from_bits(bits: U3) -> Self {
        match bits {
            0 => Self::Add,
            1 => Self::Adc,
            2 => Self::Sub,
            3 => Self::Sbc,
            4 => Self::And,
            5 => Self::Xor,
            6 => Self::Or,
            7 => Self::Cp,
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum StepOp {
    Inc,
    Dec,
}

impl StepOp {
    pub fn from_bits(bits: U3) -> Self {
        if bits == 4 { Self::Inc } else { Self::Dec }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Arith {
    Add,
    Sub,
}

impl Cpu {
    pub fn alu(&mut self, op: Op, value: u8) {
        let a = self.registers.get_r8(R8::A);
        let carry = u8::from(op.uses_carry() && self.registers.get_flag(flags::FLAG_C));

        let (result, flags) = match op {
            Op::Add | Op::Adc => arith(Arith::Add, a, value, carry),
            Op::Sub | Op::Sbc | Op::Cp => arith(Arith::Sub, a, value, carry),
            Op::And | Op::Or | Op::Xor => bitwise(op, a, value),
        };

        if !op.discards_result() {
            self.registers.set_r8(R8::A, result);
        }

        self.registers.set_flags(flags);
    }

    pub fn step8(&mut self, op: StepOp, reg: R8Hl, mmu: &mut Mmu) {
        let value = self.read_r8(mmu, reg);

        let result = match op {
            StepOp::Inc => self.arith_step8(Arith::Add, value),
            StepOp::Dec => self.arith_step8(Arith::Sub, value),
        };

        match reg {
            R8Hl::Reg(reg) => self.registers.set_r8(reg, result),
            R8Hl::Hl => {
                let hl = self.registers.get_r16(R16::Hl);
                self.write_byte(mmu, hl, result);
            }
        }
    }

    pub fn add_hl_r16(&mut self, src: R16, mmu: &mut Mmu) {
        let value = self.registers.get_r16(src);
        let hl = self.registers.get_r16(R16::Hl);
        let (res, overflow) = hl.overflowing_add(value);

        self.registers.set_flags(flags::from(
            self.registers.get_flag(flags::FLAG_Z),
            false,
            half_overflowing_add(hl, value, 0, 0xFFF),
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
            half_overflowing_add(sp, value_u16, 0, 0xF),
            half_overflowing_add(sp, value_u16, 0, 0xFF),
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
        let a = self.registers.get_r8(R8::A);
        let n = self.registers.get_flag(flags::FLAG_N);
        let h = self.registers.get_flag(flags::FLAG_H);
        let c = self.registers.get_flag(flags::FLAG_C);

        let (result, flags) = decimal_adjust(a, n, h, c);

        self.registers.set_r8(R8::A, result);
        self.registers.set_flags(flags);
    }

    fn arith_step8(&mut self, ari: Arith, value: u8) -> u8 {
        let (result, flags) = arith(ari, value, 1, 0);
        let carry = self.registers.get_flag(flags::FLAG_C);
        self.registers.set_flags(flags);
        self.registers.set_flag(flags::FLAG_C, carry);
        result
    }

    fn arith_step16(&mut self, arith: Arith, reg: R16, mmu: &mut Mmu) {
        let value = self.registers.get_r16(reg);
        let wrapping_op = [u16::wrapping_add, u16::wrapping_sub][usize::from(arith == Arith::Sub)];
        self.registers.set_r16(reg, wrapping_op(value, 1));
        self.tick(mmu);
    }

    fn xcf(&mut self, value: bool) {
        self.registers.set_flags(flags::from(
            self.registers.get_flag(flags::FLAG_Z),
            false,
            false,
            value,
        ));
    }
}

// Adds `value` to `a`, or subtracts it from `a`, depending on `arith`
fn arith(arith: Arith, a: u8, value: u8, carry: u8) -> (u8, u8) {
    let sub = arith == Arith::Sub;
    let overflow_op = [u8::overflowing_add, u8::overflowing_sub][usize::from(sub)];
    let half_overflow_op = [half_overflowing_add, half_overflowing_sub][usize::from(sub)];

    let (tmp, overflow1) = overflow_op(a, value);
    let (result, overflow2) = overflow_op(tmp, carry);

    let flags = flags::from(
        result == 0,
        sub,
        half_overflow_op(a, value, carry, 0xF),
        overflow1 || overflow2,
    );

    (result, flags)
}

fn bitwise(op: Op, a: u8, value: u8) -> (u8, u8) {
    let result = match op {
        Op::And => a & value,
        Op::Or => a | value,
        Op::Xor => a ^ value,
        _ => unreachable!("{op:?} is not a valid bitwise instruction"),
    };

    let flags = flags::from(result == 0, false, op == Op::And, false);

    (result, flags)
}

fn decimal_adjust(mut value: u8, n: bool, h: bool, mut c: bool) -> (u8, u8) {
    let mut adjustment = 0;

    if n {
        if h {
            adjustment += 6;
        }
        if c {
            adjustment += 0x60;
        }
        value = value.wrapping_sub(adjustment);
    } else {
        if h || value & 0xF > 9 {
            adjustment += 6;
        }
        if c || value > 0x99 {
            adjustment += 0x60;
            c = true;
        }
        value = value.wrapping_add(adjustment);
    }

    (value, flags::from(value == 0, n, false, c))
}

fn half_overflowing_add<T: Into<u16>>(a: T, b: T, c: T, mask: T) -> bool {
    let (a, b, c, mask) = (a.into(), b.into(), c.into(), mask.into());
    (a & mask) + (b & mask) + c > mask
}

fn half_overflowing_sub(a: u8, b: u8, c: u8, mask: u8) -> bool {
    (a & mask) < (b & mask) + c
}
