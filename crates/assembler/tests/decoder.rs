use assembler::Context;
use assembler::Instruction;
use assembler::decode;
use assembler::types::*;

fn name(word: u32, ctx: &Context) -> Option<String> {
    let text = format!("{:?}", decode(word, ctx)?);

    Some(text.split([' ', '{']).next()?.to_owned())
}

#[test]
fn test_addi() {
    let ctx = Context::xlen64();

    // addi a0, a1, 1
    let got = decode(0x0015_8513, &ctx).unwrap();

    let want = Instruction::ITYPE {
        imm: BitVector::new(1),
        rs1: regidx(11),
        rd: regidx(10),
        op: iop::ADDI,
    };
    assert_eq!(got, want);
}

#[test]
fn test_branch_keeps_the_implicit_zero() {
    let ctx = Context::xlen64();

    // beq x0, x0, 8
    let got = decode(0x0000_0463, &ctx).unwrap();

    let want = Instruction::BTYPE {
        imm: BitVector::new(8),
        rs2: regidx(0),
        rs1: regidx(0),
        op: bop::BEQ,
    };
    assert_eq!(got, want);
}

#[test]
fn test_no_fields() {
    assert_eq!(decode(0x73, &Context::xlen32()), Some(Instruction::ECALL));
}

#[test]
fn test_illegal() {
    for ctx in [Context::xlen32(), Context::xlen64()] {
        assert_eq!(decode(0x0000, &ctx), None);
        assert_eq!(decode(0xffff_ffff, &ctx), None);
        // bits 4:0 are 11111: longer than 32 bits
        assert_eq!(decode(0x0000_001f, &ctx), None);
    }
}

#[test]
fn test_upper_half_of_a_compressed_word_is_ignored() {
    let ctx = Context::xlen64();

    // c.addiw ra, 1
    let word = 0x2085;
    assert_eq!(name(word, &ctx).as_deref(), Some("C_ADDIW"));
    assert_eq!(decode(word | 0xabcd_0000, &ctx), decode(word, &ctx));
}

#[test]
fn test_depends_on_xlen() {
    // c.jal on RV32 is c.addiw on RV64
    let word = 0x2085;
    assert_eq!(name(word, &Context::xlen32()).as_deref(), Some("C_JAL"));
    assert_eq!(name(word, &Context::xlen64()).as_deref(), Some("C_ADDIW"));
}

#[test]
fn test_disabled_extension() {
    let mut ctx = Context::xlen64();
    // mul a0, a1, a2
    let word = 0x02c5_8533;
    assert_eq!(name(word, &ctx).as_deref(), Some("MUL"));

    // `mul` needs M or Zmmul
    ctx.extensions.set(assembler::Extension::Ext_M, false);
    ctx.extensions.set(assembler::Extension::Ext_Zmmul, false);
    assert_eq!(decode(word, &ctx), None);
}

#[test]
fn test_reserved_enum_value() {
    // fadd.s with the rounding mode 5
    let word = 0x00b5_5553;
    assert_eq!(decode(word, &Context::xlen64()), None);
}

#[path = "../benches/common/mod.rs"]
mod corpus;

/// The words produced by the assembler decode, and encode to the same word.
#[test]
fn test_assembled_words_round_trip() {
    let ctx = Context::xlen64();
    corpus::check_templates(&ctx);

    for line in corpus::corpus(20_000) {
        let word = assemble(&line, &ctx, &mut Labels).unwrap();
        let Some(instruction) = decode(word, &ctx) else {
            panic!("`{line}` ({word:#010x}) does not decode");
        };

        assert_eq!(
            instruction.encode(&ctx).unwrap(),
            word,
            "`{line}`: {instruction:?}"
        );
    }
}

struct Labels;

impl assembler::LabelResolverTrait for Labels {
    fn lookup(&mut self, _label: &str) -> i64 {
        0
    }
}

use assembler::assemble;

/// All words of both modes, see `src/bin/check_decoder.rs`. It takes about a
/// minute with the release profile, so run it after changing the generator or
/// refreshing the Sail dump:
///
///     cargo test --release -p assembler --test decoder -- --ignored
#[test]
#[ignore = "slow, run with --release"]
fn test_all_words() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_check_decoder"))
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}

#[test]
fn test_vtype_is_one_field() {
    let ctx = Context::xlen64();

    let word = assemble("vsetvli a0, a1, e32, m2, ta, ma", &ctx, &mut Labels).unwrap();
    let Some(Instruction::VSETVLI { vtype, rs1, rd }) = decode(word, &ctx) else {
        panic!("not vsetvli");
    };

    assert_eq!((rd, rs1), (regidx(10), regidx(11)));
    assert_eq!(vtype.vtr().val, 0);
    assert_eq!(vtype.ma().val, 1);
    assert_eq!(vtype.ta().val, 1);
    assert_eq!(vtype.sew().val, 0b010);
    assert_eq!(vtype.lmul().val, 0b001);
    assert_eq!(instruction_encode(word, &ctx), word);

    let word = assemble("vsetivli a0, 3, e8, m1, tu, mu", &ctx, &mut Labels).unwrap();
    let Some(Instruction::VSETIVLI { vtype, uimm, rd }) = decode(word, &ctx) else {
        panic!("not vsetivli");
    };

    assert_eq!((rd, uimm.val), (regidx(10), 3));
    assert_eq!(vtype.ma().val, 0);
    assert_eq!(vtype.ta().val, 0);
    assert_eq!(vtype.sew().val, 0);
    assert_eq!(vtype.lmul().val, 0);
    assert_eq!(instruction_encode(word, &ctx), word);
}

#[test]
fn test_size_of_an_instruction() {
    // The largest variants used to have 25 and 14 bytes of fields. The tag has 2
    // bytes (there are more than 256 variants), so 12 bytes are left for the
    // variants with up to 10 bytes of fields: `VSETVLI`, `VSETIVLI` and `FENCE`
    // are packed, and the bits such as `vm` are `bool`.
    assert!(std::mem::size_of::<Instruction>() <= 12);
}

fn instruction_encode(word: u32, ctx: &Context) -> u32 {
    decode(word, ctx).unwrap().encode(ctx).unwrap()
}

#[test]
fn test_fence_operands_are_one_field() {
    let ctx = Context::xlen64();

    let word = assemble("fence rw, ow", &ctx, &mut Labels).unwrap();
    let Some(Instruction::FENCE { operands, rs, rd }) = decode(word, &ctx) else {
        panic!("not fence");
    };

    assert_eq!((rs, rd), (regidx(0), regidx(0)));
    assert_eq!(operands.fm().val, 0);
    assert_eq!(operands.pred().val, 0b0011);
    assert_eq!(operands.succ().val, 0b0101);
    assert_eq!(instruction_encode(word, &ctx), word);

    // `fence` with a reserved field set is a fence, as in Sail
    let word = word | 3 << 7 | 0b1000 << 28;
    let Some(Instruction::FENCE { operands, rd, .. }) = decode(word, &ctx) else {
        panic!("not fence");
    };
    assert_eq!((rd, operands.fm().val), (regidx(3), 0b1000));
    assert_eq!(instruction_encode(word, &ctx), word);
}

#[test]
fn test_a_bit_is_a_bool() {
    let ctx = Context::xlen64();

    // `vm` is 1 if the instruction is not masked
    let word = assemble("vadd.vv v1, v2, v3", &ctx, &mut Labels).unwrap();
    let Some(Instruction::VVTYPE { vm, .. }) = decode(word, &ctx) else {
        panic!("not vadd.vv");
    };
    assert!(vm);
    assert_eq!(instruction_encode(word, &ctx), word);

    let word = assemble("vadd.vv v1, v2, v3, v0.t", &ctx, &mut Labels).unwrap();
    let Some(Instruction::VVTYPE { vm, .. }) = decode(word, &ctx) else {
        panic!("not vadd.vv");
    };
    assert!(!vm);
    assert_eq!(instruction_encode(word, &ctx), word);
}
