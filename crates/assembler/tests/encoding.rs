//! Encodings which were wrong once. The expected words come from GNU as.

use assembler::Context;
use assembler::LabelResolverTrait;
use assembler::assemble;

struct NoLabels;

impl LabelResolverTrait for NoLabels {
    fn lookup(&mut self, _label: &str) -> i64 {
        0
    }
}

fn check(ctx: Context, cases: &[(&str, u32)]) {
    for &(asm, expected) in cases {
        match assemble(asm, &ctx, &mut NoLabels) {
            Ok(got) => assert_eq!(got, expected, "{asm}: got {got:08x}, not {expected:08x}"),
            Err(err) => panic!("{asm}: {err}"),
        }
    }
}

/// The registers x8..x15 and f8..f15 take 3 bits, the neighbouring field must
/// not be changed.
#[test]
fn test_compressed_registers() {
    check(
        Context::xlen64(),
        &[
            ("c.lw a0, 0(a1)", 0x4188),
            ("c.sw a2, 0(a0)", 0xc110),
            ("c.addi4spn s0, sp, 4", 0x0040),
            ("c.ld a5, 8(s1)", 0x649c),
            ("c.fld fa0, 0(a1)", 0x2188),
            ("c.fsd fs1, 8(a5)", 0xa784),
        ],
    );
    check(
        Context::xlen32(),
        &[("c.flw fa0, 4(a1)", 0x61c8), ("c.fsw fs1, 8(a5)", 0xe784)],
    );
}
