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
