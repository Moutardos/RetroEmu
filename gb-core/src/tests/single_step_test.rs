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

    // One test case for each instruction
    test_instructions!(
        op_00, op_01, op_02, op_03, op_04, op_05, op_06, op_07, op_08, op_09, op_0a, op_0b, op_0c,
        op_0d, op_0e, op_0f, /*op_10 STOP,*/ op_11, op_12, op_13, op_14, op_15, op_16, op_17, op_18, op_19,
        op_1a, op_1b, op_1c, op_1d, op_1e, op_1f, op_20, op_21, op_22, op_23, op_24, op_25, op_26,
        op_27, op_28, op_29, op_2a, op_2b, op_2c, op_2d, op_2e, op_2f, op_30, op_31, op_32, op_33,
        op_34, op_35, op_36, op_37, op_38, op_39, op_3a, op_3b, op_3c, op_3d, op_3e, op_3f, op_40,
        op_41, op_42, op_43, op_44, op_45, op_46, op_47, op_48, op_49, op_4a, op_4b, op_4c, op_4d,
        op_4e, op_4f, op_50, op_51, op_52, op_53, op_54, op_55, op_56, op_57, op_58, op_59, op_5a,
        op_5b, op_5c, op_5d, op_5e, op_5f, op_60, op_61, op_62, op_63, op_64, op_65, op_66, op_67,
        op_68, op_69, op_6a, op_6b, op_6c, op_6d, op_6e, op_6f, op_70, op_71, op_72, op_73, op_74,
        op_75, op_76, op_77, op_78, op_79, op_7a, op_7b, op_7c, op_7d, op_7e, op_7f, op_80, op_81,
        op_82, op_83, op_84, op_85, op_86, op_87, op_88, op_89, op_8a, op_8b, op_8c, op_8d, op_8e,
        op_8f, op_90, op_91, op_92, op_93, op_94, op_95, op_96, op_97, op_98, op_99, op_9a, op_9b,
        op_9c, op_9d, op_9e, op_9f, op_a0, op_a1, op_a2, op_a3, op_a4, op_a5, op_a6, op_a7, op_a8,
        op_a9, op_aa, op_ab, op_ac, op_ad, op_ae, op_af, op_b0, op_b1, op_b2, op_b3, op_b4, op_b5,
        op_b6, op_b7, op_b8, op_b9, op_ba, op_bb, op_bc, op_bd, op_be, op_bf, op_c0, op_c1, op_c2,
        op_c3, op_c4, op_c5, op_c6, op_c7, op_c8, op_c9, op_ca, op_cc, op_cd, op_ce, op_cf, op_d0,
        op_d1, op_d2, op_d4, op_d5, op_d6, op_d7, op_d8, op_d9, op_da, op_dc, op_de, op_df, op_e0,
        op_e1, op_e2, op_e5, op_e6, op_e7, op_e8, op_e9, op_ea, op_ee, op_ef, op_f0, op_f1, op_f2,
        op_f3, op_f5, op_f6, op_f7, op_f8, op_f9, op_fa, op_fb, op_fe, op_ff
    );
}
