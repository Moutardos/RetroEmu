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

    macro_rules! assert_regs {
        ($case:expr; $( $reg:ident ) , *) => {
            $(
                assert_eq!(
                    $reg, $case.expected.$reg,
                    "{}  pc={} expected={}",
                    $case.name, $reg, $case.expected.$reg
                );
            )*
        };
    }

    fn set_register(cpu: &mut Cpu, state: &State) {
        let registers = cpu.registers();
        registers.set_r16(R16::Pc, state.pc);
        registers.set_r16(R16::Sp, state.sp);
        registers.set_r8(R8::A, state.a);
        registers.set_r8(R8::B, state.b);
        registers.set_r8(R8::C, state.c);
        registers.set_r8(R8::D, state.d);
        registers.set_r8(R8::E, state.e);
        registers.set_r8(R8::F, state.f);
        registers.set_r8(R8::H, state.h);
        registers.set_r8(R8::L, state.l);
    }

    fn set_ram(mmu: &mut Mmu, state: &State) {
        let ram = &mut mmu.mem;
        for (addr, value) in &state.ram {
            ram[*addr as usize] = *value;
        }
    }

    #[allow(clippy::many_single_char_names)]
    fn test_op(file_name: &str) {
        let path = Path::new("tests/sm83/v1/").join(file_name);
        let file = fs::read_to_string(&path).unwrap_or_else(|_| panic!("file not found {path:?}"));
        let cases: Vec<Test> =
            serde_json::from_str(&file).expect("error while deserializing {file_path}");
        for case in cases {
            let mut cpu = Cpu::default();
            let mut mmu = Mmu::new(HardwareType::Dmg);

            set_register(&mut cpu, &case.initial);
            set_ram(&mut mmu, &case.initial);

            // single step
            cpu.step(&mut mmu);

            // checking registers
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

            // compares each register with its case.expected one
            assert_regs!(case; pc, sp, a, b, c, d, e, f, h, l);

            // checking ram
            let ram = &mmu.mem;
            for (addr, value) in case.expected.ram {
                assert_eq!(
                    ram[addr as usize], value,
                    "{}  byte at address {} is {}, expected {}",
                    case.name, addr, ram[addr as usize], value
                );
            }

            // checking cycles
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
