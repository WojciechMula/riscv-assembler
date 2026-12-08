use assembler::Context;
use assembler::Extension;
use assembler::LabelResolverTrait;
use assembler::assemble;
use assembler::is_extension_enabled;
use assembler::is_extension_supported;

struct NoLabels;

impl LabelResolverTrait for NoLabels {
    fn lookup(&mut self, _label: &str) -> i64 {
        0
    }
}

/// `cbo.zero` has a single binary form.
#[test]
fn test_single_form_instruction_requires_extension() {
    let mut ctx = Context::xlen64();
    assert!(assemble("cbo.zero (x1)", &ctx, &mut NoLabels).is_ok());

    ctx.extensions.set(Extension::Ext_Zicboz, false);
    assert!(assemble("cbo.zero (x1)", &ctx, &mut NoLabels).is_err());
}

/// The condition of a vector instruction is an `or` of `and`s which also
/// mention the current vector configuration. The extensions are still checked.
/// In Sail `Zve64x` is enabled only together with `Zve32x`.
#[test]
fn test_vector_instruction_requires_one_of_extensions() {
    let mut ctx = Context::xlen64();
    assert!(assemble("vadd.vv v1, v2, v3", &ctx, &mut NoLabels).is_ok());

    ctx.extensions.set(Extension::Ext_Zve64x, false);
    assert!(assemble("vadd.vv v1, v2, v3", &ctx, &mut NoLabels).is_ok());

    ctx.extensions.set(Extension::Ext_Zve32x, false);
    assert!(assemble("vadd.vv v1, v2, v3", &ctx, &mut NoLabels).is_err());
}

/// `Zba` is enabled by `B` alone, `Ext_Zba = hartSupports(Zba) | currentlyEnabled(B)`.
#[test]
fn test_extension_enabled_by_another_one() {
    let mut ctx = Context::xlen64();
    ctx.extensions.set(Extension::Ext_Zba, false);
    assert!(is_extension_enabled(&ctx, Extension::Ext_B));
    assert!(is_extension_enabled(&ctx, Extension::Ext_Zba));
    assert!(assemble("sh1add x1, x2, x3", &ctx, &mut NoLabels).is_ok());

    ctx.extensions.set(Extension::Ext_B, false);
    assert!(!is_extension_enabled(&ctx, Extension::Ext_Zba));
    assert!(assemble("sh1add x1, x2, x3", &ctx, &mut NoLabels).is_err());
}

/// `Zca` requires `C` only if the hart supports `C`.
#[test]
fn test_extension_depending_on_another_one() {
    let mut ctx = Context::xlen64();
    assert!(is_extension_enabled(&ctx, Extension::Ext_Zca));

    ctx.extensions.set(Extension::Ext_C, false);
    assert!(is_extension_enabled(&ctx, Extension::Ext_Zca));

    ctx.extensions.set(Extension::Ext_Zca, false);
    assert!(!is_extension_enabled(&ctx, Extension::Ext_Zca));
    assert!(assemble("c.addi x1, 1", &ctx, &mut NoLabels).is_err());
}

/// `slli` is available in the 32-bit mode for shift amounts below 32.
#[test]
fn test_slli_in_32bit_mode() {
    let ctx = Context::xlen32();
    assert!(assemble("slli x1, x2, 3", &ctx, &mut NoLabels).is_ok());
    assert!(assemble("slli x1, x2, 31", &ctx, &mut NoLabels).is_ok());

    let err = assemble("slli x1, x2, 32", &ctx, &mut NoLabels).unwrap_err();
    assert_eq!(
        err.to_string(),
        "requires 64-bit mode (the context is 32-bit) or bit #5 of argument `shamt` has to be 0b0"
    );

    let ctx = Context::xlen64();
    assert!(assemble("slli x1, x2, 32", &ctx, &mut NoLabels).is_ok());
}

/// Conditions on arguments of an instruction.
#[test]
fn test_conditions_on_arguments() {
    let ctx = Context::xlen64();

    // `rnum < 0xB`
    assert!(assemble("aes64ks1i x1, x2, 10", &ctx, &mut NoLabels).is_ok());
    let err = assemble("aes64ks1i x1, x2, 11", &ctx, &mut NoLabels).unwrap_err();
    assert_eq!(err.to_string(), "argument `rnum` must be less than 11");

    // `rs1 == ra | rs1 == t0`
    assert!(assemble("sspopchk x1", &ctx, &mut NoLabels).is_ok());
    assert!(assemble("sspopchk x5", &ctx, &mut NoLabels).is_ok());
    let err = assemble("sspopchk x3", &ctx, &mut NoLabels).unwrap_err();
    assert_eq!(err.to_string(), "argument `rs1` must be ra or t0");
}

/// `D` needs `F`, an extension whose requirements are not met is not supported.
#[test]
fn test_inconsistent_extensions() {
    let mut ctx = Context::xlen64();
    assert!(ctx.inconsistent_extensions().is_empty());
    assert!(assemble("fmv.d f1, f2", &ctx, &mut NoLabels).is_ok());

    ctx.extensions.set(Extension::Ext_F, false);
    let want = [(Extension::Ext_D, "Ext_D requires Ext_F".to_owned())];
    assert_eq!(ctx.inconsistent_extensions(), want);
    assert!(!is_extension_supported(&ctx, Extension::Ext_D));

    // double precision is also provided by `Zdinx`
    assert!(assemble("fmv.d f1, f2", &ctx, &mut NoLabels).is_ok());
    ctx.extensions.set(Extension::Ext_Zdinx, false);
    assert!(assemble("fmv.d f1, f2", &ctx, &mut NoLabels).is_err());
}

/// Some extensions exist only in one mode, the default context has the others.
#[test]
fn test_extensions_depend_on_xlen() {
    let ctx32 = Context::xlen32();
    assert!(ctx32.inconsistent_extensions().is_empty());
    assert!(!ctx32.extensions.has(Extension::Ext_Sv39));
    assert!(ctx32.extensions.has(Extension::Ext_Sv32));

    let ctx64 = Context::xlen64();
    assert!(ctx64.inconsistent_extensions().is_empty());
    assert!(ctx64.extensions.has(Extension::Ext_Sv39));
    assert!(!ctx64.extensions.has(Extension::Ext_Zcf));
}

/// A message about an immediate whose lowest bits have to be zero.
#[test]
fn test_message_of_misaligned_immediate() {
    let ctx = Context::xlen64();
    assert!(assemble("c.lw x8, 8(x9)", &ctx, &mut NoLabels).is_ok());

    let err = assemble("c.lw x8, 6(x9)", &ctx, &mut NoLabels).unwrap_err();
    assert_eq!(
        err.to_string(),
        "immediate must be a multiple of 4 (bits [1:0] have to be 0b00, got 0b10)"
    );
}

/// `beqi` has two variants, the message comes from the one which got furthest.
#[test]
fn test_message_of_instruction_with_alternative_forms() {
    let ctx = Context::xlen64();
    let message = |s: &str| assemble(s, &ctx, &mut NoLabels).err().unwrap().to_string();

    assert!(assemble("beqi x1, 5, 8", &ctx, &mut NoLabels).is_ok());

    // all the arguments are read, then a condition fails
    assert_eq!(message("beqi x1, 0, 8"), "argument `cimm` must not be zero");

    // the input ends too early
    assert_eq!(message("beqi x1, 5"), "too few operands: got 2");
}

#[test]
fn test_trailing_input_is_rejected() {
    let ctx = Context::xlen64();
    let message = |s: &str| assemble(s, &ctx, &mut NoLabels).err().unwrap().to_string();

    assert_eq!(message("add x1, x2, x3 junk"), "unexpected `junk`");
    assert_eq!(message("add x1, x2, x3, x4"), "unexpected `, x4`");
    assert_eq!(message("nop x1"), "unexpected `x1`");
    assert_eq!(message("lw x1, 4(x2)x"), "unexpected `x`");
    assert_eq!(message("ret x1"), "unexpected `x1`");

    // trailing spaces are fine, comments are not recognized
    assert!(assemble("add x1, x2, x3  ", &ctx, &mut NoLabels).is_ok());
    assert_eq!(message("nop # nothing"), "unexpected `# nothing`");
}

#[test]
fn test_no_spaces_around_parentheses() {
    let ctx = Context::xlen64();

    for ok in [
        "lw x1, 4(x2)",
        "flw f1, 4(x2)",
        "sw x1, 4(x2)",
        "fsw f1, 4(x2)",
    ] {
        assert!(assemble(ok, &ctx, &mut NoLabels).is_ok(), "{ok}");
    }

    for bad in [
        "lw x1, 4 (x2)",
        "lw x1, 4( x2)",
        "lw x1, 4(x2 )",
        "flw f1, 4 (x2)",
        "flw f1, 4( x2 )",
        "sw x1, 4 (x2)",
        "sw x1, 4(x2 )",
        "fsw f1, 4( x2)",
    ] {
        assert!(assemble(bad, &ctx, &mut NoLabels).is_err(), "{bad}");
    }
}

#[test]
fn test_signed_numeric_offsets_as_labels() {
    let ctx = Context::xlen64();
    let word = |s: &str| assemble(s, &ctx, &mut NoLabels).unwrap();

    assert_eq!(word("j -8"), word("jal x0, -8"));
    assert_eq!(word("beqz x1, -8"), word("beq x1, x0, -8"));
    assert_eq!(word("j +8"), word("j 8"));
    assert!(assemble("j -0x200000", &ctx, &mut NoLabels).is_err());
    assert!(assemble("j -", &ctx, &mut NoLabels).is_err());
}

#[test]
fn test_too_few_operands() {
    let ctx = Context::xlen64();
    let message = |s: &str| assemble(s, &ctx, &mut NoLabels).err().unwrap().to_string();

    assert_eq!(message("add x1, x2"), "too few operands: got 2");
    assert_eq!(message("add x1"), "too few operands: got 1");
    assert_eq!(message("fadd.s f1, f2, f3"), "too few operands: got 3");
}

#[test]
fn test_message_of_immediate_out_of_range() {
    let ctx = Context::xlen64();
    let message = |s: &str| assemble(s, &ctx, &mut NoLabels).err().unwrap().to_string();

    assert_eq!(
        message("addi x1, x2, 2048"),
        "2048 is outside the range -2048..2047"
    );
    assert_eq!(
        message("addi x1, x2, -2049"),
        "-2049 is outside the range -2048..2047"
    );
    assert!(assemble("addi x1, x2, -2048", &ctx, &mut NoLabels).is_ok());
    assert!(assemble("addi x1, x2, 2047", &ctx, &mut NoLabels).is_ok());
}

#[test]
fn test_lui_accepts_signed_and_unsigned_immediate() {
    let ctx = Context::xlen64();
    let word = |s: &str| assemble(s, &ctx, &mut NoLabels).unwrap();

    assert_eq!(word("lui x7, 774341"), 0xBD0C53B7);
    assert_eq!(word("lui x1, -1"), word("lui x1, 0xfffff"));
    assert_eq!(word("auipc x1, 1048575"), word("auipc x1, -1"));
    assert_eq!(word("lui x1, -524288"), word("lui x1, 0x80000"));

    let err = assemble("lui x1, 1048576", &ctx, &mut NoLabels).unwrap_err();
    assert_eq!(
        err.to_string(),
        "1048576 is outside the range -524288..1048575"
    );
    assert!(assemble("lui x1, -524289", &ctx, &mut NoLabels).is_err());
}

#[test]
fn test_optional_immediate_reports_errors() {
    let ctx = Context::xlen64();
    let message = |s: &str| assemble(s, &ctx, &mut NoLabels).err().unwrap().to_string();

    assert_eq!(message("c.nop 64"), "64 is outside the range -32..31");
    assert_eq!(
        message("lw x1, 4096(x2)"),
        "4096 is outside the range -2048..2047"
    );
    assert_eq!(message("jr x1, x2"), "unexpected `, x2`");
    assert_eq!(
        message("jr 4096(x1)"),
        "4096 is outside the range -2048..2047"
    );

    // the immediate can still be left out
    assert!(assemble("c.nop", &ctx, &mut NoLabels).is_ok());
    assert!(assemble("lw x1, (x2)", &ctx, &mut NoLabels).is_ok());
}

#[test]
fn test_jr_and_jalr_forms() {
    let ctx = Context::xlen64();
    let word = |s: &str| assemble(s, &ctx, &mut NoLabels).unwrap();

    assert_eq!(word("jr x1"), word("jalr x0, 0(x1)"));
    assert_eq!(word("jr (x1)"), word("jalr x0, 0(x1)"));
    assert_eq!(word("jr 8(x1)"), word("jalr x0, 8(x1)"));
    assert_eq!(word("jalr x2"), word("jalr x1, 0(x2)"));
    assert_eq!(word("jalr x1, (x2)"), word("jalr x1, 0(x2)"));
    assert_eq!(word("jalr x1, 4(x2)"), word("jalr x1, 4(x2)"));
    assert_ne!(word("jalr x1, 4(x2)"), word("jalr x1, 0(x2)"));
    assert_eq!(word("ret"), word("jr x1"));

    let message = |s: &str| assemble(s, &ctx, &mut NoLabels).err().unwrap().to_string();
    assert_eq!(message("jr x1, x2"), "unexpected `, x2`");
}

#[test]
fn test_fence_operands() {
    let ctx = Context::xlen64();
    let word = |s: &str| assemble(s, &ctx, &mut NoLabels).unwrap();
    let message = |s: &str| assemble(s, &ctx, &mut NoLabels).err().unwrap().to_string();

    assert_eq!(word("fence"), word("fence iorw, iorw"));
    assert_eq!(word("fence iorw, iorw"), 0x0FF0000F);
    assert_eq!(word("fence rw, rw"), 0x0330000F);
    assert_eq!(word("fence w, 0"), 0x0100000F);
    assert_eq!(word("fence i, o"), 0x0840000F);
    assert_eq!(word("fence r,w"), 0x0210000F);

    assert!(message("fence wr, rw").contains("not a valid set"));
    assert!(message("fence rw").contains("too few operands"));
    assert_eq!(message("fence rw, rw, rw"), "unexpected `, rw`");
}

/// A former bug of the model: https://github.com/riscv/sail-riscv/issues/2179
/// it separates the last two operands with a space instead of a comma.
#[test]
fn test_vfwmaccbf16_operands_are_separated_with_comma() {
    let mut ctx = Context::xlen64();
    ctx.extensions.set(Extension::Ext_Zvfbfwma, true);

    for s in ["vfwmaccbf16.vf v1, f2, v3", "vfwmaccbf16.vv v1, v2, v3"] {
        assert!(assemble(s, &ctx, &mut NoLabels).is_ok(), "{s}");
    }

    for s in ["vfwmaccbf16.vf v1, f2 v3", "vfwmaccbf16.vv v1, v2 v3"] {
        assert!(assemble(s, &ctx, &mut NoLabels).is_err(), "{s}");
    }
}

/// `rev8` has different encodings in the 32-bit and 64-bit modes, both require
/// `Zbb` or `Zbkb`.
#[test]
fn test_rev8_requires_one_of_extensions() {
    for (mut ctx, expected) in [
        (Context::xlen32(), 0x6985d513),
        (Context::xlen64(), 0x6b85d513),
    ] {
        let rev8 = |ctx: &Context| assemble("rev8 a0, a1", ctx, &mut NoLabels);

        ctx.extensions.set(Extension::Ext_B, false);
        ctx.extensions.set(Extension::Ext_Zbb, false);
        assert_eq!(rev8(&ctx).ok(), Some(expected));

        ctx.extensions.set(Extension::Ext_Zbkb, false);
        assert_eq!(
            rev8(&ctx).err().unwrap().to_string(),
            "required at least one of extension: Zbb or Zbkb"
        );

        ctx.extensions.set(Extension::Ext_Zbb, true);
        assert_eq!(rev8(&ctx).ok(), Some(expected));
    }
}

#[test]
fn test_amo_requires_extensions() {
    let run = |line: &str, ctx: &Context| assemble(line, ctx, &mut NoLabels).is_ok();

    let mut ctx = Context::xlen64();
    for line in ["amoadd.w a0, a2, (a1)", "amoadd.b a0, a2, (a1)"] {
        assert!(run(line, &ctx), "{line}");
    }

    ctx.extensions.set(Extension::Ext_Zabha, false);
    assert!(run("amoadd.w a0, a2, (a1)", &ctx));
    assert!(!run("amoadd.b a0, a2, (a1)", &ctx));

    ctx.extensions.set(Extension::Ext_A, false);
    ctx.extensions.set(Extension::Ext_Zaamo, false);
    assert!(!run("amoadd.w a0, a2, (a1)", &ctx));
    // Zacas depends on Zaamo
    assert!(!run("amocas.w a0, a2, (a1)", &ctx));

    ctx.extensions.set(Extension::Ext_Zaamo, true);
    assert!(run("amocas.w a0, a2, (a1)", &ctx));

    ctx.extensions.set(Extension::Ext_Zacas, false);
    assert!(run("amoadd.w a0, a2, (a1)", &ctx));
    assert!(!run("amocas.w a0, a2, (a1)", &ctx));
}

#[test]
fn test_amo_width_is_limited_by_xlen() {
    let run = |line: &str, ctx: &Context| assemble(line, ctx, &mut NoLabels).ok();
    let (rv32, rv64) = (Context::xlen32(), Context::xlen64());

    assert_eq!(run("amoadd.d a0, a2, (a1)", &rv32), None);
    assert_eq!(run("amoadd.d a0, a2, (a1)", &rv64), Some(0x00c5b52f));
    assert_eq!(run("amoadd.q a0, a2, (a1)", &rv64), None);

    // twice as wide as the registers: pairs, which start at even registers
    assert_eq!(run("amocas.d a0, a2, (a1)", &rv32), Some(0x28c5b52f));
    assert_eq!(run("amocas.d a1, a2, (a1)", &rv32), None);
    assert_eq!(run("amocas.d a0, a3, (a1)", &rv32), None);
    assert_eq!(run("amocas.d a1, a3, (a1)", &rv64), Some(0x28d5b5af));
    assert_eq!(run("amocas.q a0, a2, (a1)", &rv32), None);
    assert!(run("amocas.q a0, a2, (a1)", &rv64).is_some());
    assert_eq!(run("amocas.q a1, a2, (a1)", &rv64), None);
}
