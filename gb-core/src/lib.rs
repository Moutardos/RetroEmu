// tmp: pour pas avoir pleins de warnings
#![allow(dead_code, unused)]
#![warn(
    // clippy::panic,
    clippy::unwrap_used,
    clippy::all,
    clippy::pedantic,
    clippy::nursery
)]
#![allow(
    clippy::missing_const_for_fn,
    clippy::needless_pass_by_value,
    clippy::missing_errors_doc,
    clippy::match_same_arms
)]

pub use crate::engine::Engine;

mod cartridge;
mod cpu;
pub mod engine;
mod mmu;
mod ppu;
mod wram;

#[derive(Debug, Clone, Copy)]
pub enum HardwareType {
    Dmg,
    Cgb,
}

#[cfg(test)]
mod single_step_tests {
    use serde::Deserialize;
    use std::{env, fs, path::Path};

    use crate::{
        HardwareType,
        cpu::{
            Cpu,
            opcodes::{R8, R16},
        },
        mmu::Mmu,
    };

    #[derive(Deserialize)]
    struct State {
        pc: u16,
        sp: u16,
        a: u8,
        b: u8,
        c: u8,
        d: u8,
        e: u8,
        f: u8,
        h: u8,
        l: u8,
        ram: Vec<(u16, u8)>,
    }

    #[derive(Deserialize)]
    struct Test {
        name: String,
        initial: State,
        #[serde(rename = "final")]
        expected: State,
        cycles: Vec<(Option<u16>, Option<u8>, String)>,
    }

    fn test_op(file_name: &str) {
        let path = Path::new("tests/sm83/v1/").join(file_name);
        let file = fs::read_to_string(&path).expect(&format!("file not found {path:?}"));
        let cases: Vec<Test> =
            serde_json::from_str(&file).expect("error while deserializing {file_path}");
        for case in cases {
            let mut cpu = Cpu::default();
            let mut mmu = Mmu::new(HardwareType::Dmg);

            {
                let registers = cpu.registers();
                registers.set_r16(R16::Pc, case.initial.pc);
                registers.set_r16(R16::Sp, case.initial.sp);
                registers.set_r8(R8::A, case.initial.a);
                registers.set_r8(R8::B, case.initial.b);
                registers.set_r8(R8::C, case.initial.c);
                registers.set_r8(R8::D, case.initial.d);
                registers.set_r8(R8::E, case.initial.e);
                registers.set_r8(R8::F, case.initial.f);
                registers.set_r8(R8::H, case.initial.h);
                registers.set_r8(R8::L, case.initial.l);
            }

            let ram = mmu.mem.as_mut();
            for (addr, value) in case.initial.ram {
                ram[addr as usize] = value;
            }

            // single step
            cpu.step(&mut mmu);

            let registers = cpu.registers();
            let pc = registers.get_r16(R16::Pc);
            let sp = registers.get_r16(R16::Sp);
            let a = registers.get_r8(R8::A);
            let b = registers.get_r8(R8::B);
            let c = registers.get_r8(R8::C);
            let d = registers.get_r8(R8::D);
            let e = registers.get_r8(R8::E);
            let f = registers.get_r8(R8::F);
            let h = registers.get_r8(R8::H);
            let l = registers.get_r8(R8::L);
            assert_eq!(
                pc, case.expected.pc,
                "{}  pc={} expected={}",
                case.name, pc, case.expected.pc
            );
            assert_eq!(
                sp, case.expected.sp,
                "{}  sp={} expected={}",
                case.name, sp, case.expected.sp
            );
            assert_eq!(
                a, case.expected.a,
                "{}  a={} expected={}",
                case.name, a, case.expected.a
            );
            assert_eq!(
                b, case.expected.b,
                "{}  b={} expected={}",
                case.name, b, case.expected.b
            );
            assert_eq!(
                c, case.expected.c,
                "{}  c={} expected={}",
                case.name, c, case.expected.c
            );
            assert_eq!(
                d, case.expected.d,
                "{}  d={} expected={}",
                case.name, d, case.expected.d
            );
            assert_eq!(
                e, case.expected.e,
                "{}  e={} expected={}",
                case.name, e, case.expected.e
            );
            assert_eq!(
                f, case.expected.f,
                "{}  f={} expected={}",
                case.name, f, case.expected.f
            );
            assert_eq!(
                h, case.expected.h,
                "{}  h={} expected={}",
                case.name, h, case.expected.h
            );
            assert_eq!(
                l, case.expected.l,
                "{}  l={} expected={}",
                case.name, l, case.expected.l
            );

            let ram = mmu.mem.as_ref();
            for (addr, value) in case.expected.ram {
                assert_eq!(
                    ram[addr as usize], value,
                    "{}  byte at address {} is {}, expected {}",
                    case.name, addr, ram[addr as usize], value
                )
            }

            assert_eq!(
                mmu.cycles.len(),
                case.cycles.len(),
                "number of cycles: {}, expected {}",
                mmu.cycles.len(),
                case.cycles.len()
            );
        }
    }

    macro_rules! test_instructions {
        ( $( $op:ident ) , * ) => {
            $(
                #[test]
                fn $op() {
                    let mut hex = stringify!($op).strip_prefix("op_").unwrap();
                    test_op(&format!("{hex}.json"));
                }
            )*
        };
    }

    test_instructions![op_00];
}
