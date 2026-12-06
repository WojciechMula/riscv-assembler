use assembler::Context;
use assembler::LabelResolverTrait;
use assembler::assemble;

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

    ctx.extensions.Ext_Zicboz = false;
    assert!(assemble("cbo.zero (x1)", &ctx, &mut NoLabels).is_err());
}

/// The condition of a vector instruction is an `or` of `and`s which also
/// mention the current vector configuration. The extensions are still checked.
#[test]
fn test_vector_instruction_requires_one_of_extensions() {
    let mut ctx = Context::xlen64();
    assert!(assemble("vadd.vv v1, v2, v3", &ctx, &mut NoLabels).is_ok());

    ctx.extensions.Ext_Zve32x = false;
    assert!(assemble("vadd.vv v1, v2, v3", &ctx, &mut NoLabels).is_ok());

    ctx.extensions.Ext_Zve64x = false;
    assert!(assemble("vadd.vv v1, v2, v3", &ctx, &mut NoLabels).is_err());
}

/// `slli` is available in the 32-bit mode for shift amounts below 32.
#[test]
fn test_slli_in_32bit_mode() {
    let ctx = Context::xlen32();
    assert!(assemble("slli x1, x2, 3", &ctx, &mut NoLabels).is_ok());
}
