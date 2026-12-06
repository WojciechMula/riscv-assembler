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

/// `beqi` has two variants with three operands each, the message comes from
/// the one which parsed more of them.
#[test]
fn test_message_of_instruction_with_alternative_forms() {
    let ctx = Context::xlen64();
    let message = |s: &str| assemble(s, &ctx, &mut NoLabels).err().unwrap().to_string();

    assert!(assemble("beqi x1, 5, 8", &ctx, &mut NoLabels).is_ok());
    assert!(assemble("beqi x1, -1, 8", &ctx, &mut NoLabels).is_ok());

    // all the operands are read, then a condition fails
    assert_eq!(message("beqi x1, 0, 8"), "argument `cimm` must not be zero");

    assert_eq!(message("beqi x1, 5"), "`beqi` takes 3 operands, got 2");
}

#[test]
fn test_number_of_operands() {
    let ctx = Context::xlen64();
    let message = |s: &str| assemble(s, &ctx, &mut NoLabels).err().unwrap().to_string();

    assert_eq!(message("nop x1"), "`nop` takes no operands, got 1");
    assert_eq!(message("add x1, x2"), "`add` takes 3 operands, got 2");
    assert_eq!(message("add x1, x2, x3,"), "`add` takes 3 operands, got 4");

    // the mask is optional
    assert!(assemble("vadd.vv v1, v2, v3", &ctx, &mut NoLabels).is_ok());
    assert!(assemble("vadd.vv v1, v2, v3, v0.t", &ctx, &mut NoLabels).is_ok());
    assert_eq!(
        message("vadd.vv v1, v2"),
        "`vadd.vv` takes 3 or 4 operands, got 2"
    );
    assert_eq!(message("vadd.vv v1, v2, v3, v0.x"), "expected 'v0.t'");

    // the vector type has up to four operands
    assert!(assemble("vsetvli x1, x2, e32", &ctx, &mut NoLabels).is_ok());
    assert!(assemble("vsetvli x1, x2, e32, m1, ta, ma", &ctx, &mut NoLabels).is_ok());
    assert_eq!(
        message("vsetvli x1, x2, e32, m1, ta, ma, x"),
        "`vsetvli` takes 3, 4, 5 or 6 operands, got 7"
    );
}

#[test]
fn test_input_must_be_consumed() {
    let ctx = Context::xlen64();
    let message = |s: &str| assemble(s, &ctx, &mut NoLabels).err().unwrap().to_string();

    assert_eq!(message("add x1, x2, x3 junk"), "unexpected ` junk`");
    assert_eq!(message("lw x1, 4(x2)x"), "unexpected `x`");
    // an immediate which can be omitted is still checked
    assert_eq!(message("c.nop 64"), "64 exceedes 2^6)");

    // comments and spaces are fine
    assert!(assemble("add x1,x2 ,  x3 # x4, x5", &ctx, &mut NoLabels).is_ok());
    assert!(assemble("lw x1, (x2)", &ctx, &mut NoLabels).is_ok());
}
