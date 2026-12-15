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
fn test_decoder_with_a_table_agrees_with_decode() {
    for ctx in [Context::xlen32(), Context::xlen64()] {
        let decoder = assembler::Decoder::new(ctx.clone());

        for word in 0..1_u32 << 16 {
            assert_eq!(decoder.decode(word), decode(word, &ctx), "{word:#x}");
            // the upper half is ignored for a compressed word
            assert_eq!(
                decoder.decode(word | 0x1234_0000),
                decode(word | 0x1234_0000, &ctx),
                "{word:#x}"
            );
        }

        for word in (0..u32::MAX).step_by(65_537) {
            assert_eq!(decoder.decode(word), decode(word, &ctx), "{word:#x}");
        }
    }
}

#[test]
fn test_table_follows_the_context() {
    // c.jal on RV32 is c.addiw on RV64
    let word = 0x2085;

    let rv32 = assembler::Decoder::new(Context::xlen32());
    let rv64 = assembler::Decoder::new(Context::xlen64());
    assert_eq!(name_of(rv32.decode(word)).as_deref(), Some("C_JAL"));
    assert_eq!(name_of(rv64.decode(word)).as_deref(), Some("C_ADDIW"));
}

fn name_of(instruction: Option<Instruction>) -> Option<String> {
    let text = format!("{:?}", instruction?);

    Some(text.split([' ', '{']).next()?.to_owned())
}
