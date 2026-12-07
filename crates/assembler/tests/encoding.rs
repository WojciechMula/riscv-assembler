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

/// A negative immediate must not set the bits above its field.
#[test]
fn test_negative_immediates() {
    check(
        Context::xlen64(),
        &[
            ("vadd.vi v3, v28, -16", 0x03c831d7),
            ("vadd.vi v3, v28, -1, v0.t", 0x01cfb1d7),
            ("vmv.v.i v24, -16", 0x5e083c57),
        ],
    );
}

/// These pseudoinstructions encode the immediate minus 1.
#[test]
fn test_immediate_minus_one() {
    check(
        Context::xlen64(),
        &[
            ("vmsge.vi v1, v3, 1", 0x7e3030d7),
            ("vmsge.vi v1, v3, -15", 0x7e3830d7),
            ("vmsge.vi v1, v3, 16", 0x7e37b0d7),
            ("vmslt.vi v1, v3, 1", 0x763030d7),
            ("vmslt.vi v1, v3, -15", 0x763830d7),
            ("vmsltu.vi v1, v3, 1", 0x723030d7),
        ],
    );

    for asm in ["vmsge.vi v1, v3, -16", "vmsge.vi v1, v3, 17"] {
        assert!(
            assemble(asm, &Context::xlen64(), &mut NoLabels).is_err(),
            "{asm}"
        );
    }
}

/// No immediate minus 1 gives "less than 0" for unsigned numbers, so another
/// instruction is used.
#[test]
fn test_unsigned_less_than_zero() {
    check(
        Context::xlen64(),
        &[
            ("vmsltu.vi v1, v3, 0", 0x663180d7),
            ("vmsltu.vi v1, v3, 0, v0.t", 0x643180d7),
        ],
    );
}

/// `vmsgeu.vi` encodes the immediate minus 1 too, except for 0.
#[test]
fn test_unsigned_greater_or_equal() {
    check(
        Context::xlen64(),
        &[
            ("vmsge.vi v1, v3, 1", 0x7e3030d7),
            ("vmsgeu.vi v1, v3, 1", 0x7a3030d7),
            ("vmsgeu.vi v1, v3, 16", 0x7a37b0d7),
            ("vmsgeu.vi v1, v3, 0", 0x623180d7),
            ("vmsgeu.vi v1, v3, 0, v0.t", 0x603180d7),
        ],
    );
}

/// Numbers are written as for GNU as: a leading zero means an octal number.
#[test]
fn test_number_bases() {
    check(
        Context::xlen64(),
        &[
            ("addi a0, a1, 010", 0x00858513),
            ("addi a0, a1, -010", 0xff858513),
            ("addi a0, a1, 00", 0x00058513),
            ("addi a0, a1, 0x10", 0x01058513),
            ("addi a0, a1, 0X10", 0x01058513),
            ("addi a0, a1, 0b11", 0x00358513),
            ("addi a0, a1, 0B11", 0x00358513),
            ("lw a0, 010(a1)", 0x0085a503),
            ("vmsltu.vi v1, v3, 010", 0x7233b0d7),
        ],
    );

    for asm in ["addi a0, a1, 08", "addi a0, a1, 0x", "addi a0, a1, 0b2"] {
        assert!(
            assemble(asm, &Context::xlen64(), &mut NoLabels).is_err(),
            "{asm}"
        );
    }
}

/// Any spelling of zero selects the other instruction, not only `0`.
#[test]
fn test_spellings_of_zero() {
    for zero in ["0", "-0", "+0", "00", "000", "0x0", "0X0", "0b0", "0B00"] {
        check(
            Context::xlen64(),
            &[
                (&format!("vmsltu.vi v1, v3, {zero}"), 0x663180d7),
                (&format!("vmsltu.vi v1, v3, {zero}, v0.t"), 0x643180d7),
                (&format!("vmsgeu.vi v1, v3, {zero}"), 0x623180d7),
                (&format!("vmsgeu.vi v1, v3, {zero}, v0.t"), 0x603180d7),
            ],
        );
    }
}

/// The variant for zero must not hide the errors about other numbers.
#[test]
fn test_error_of_immediate_which_is_not_zero() {
    for asm in ["vmsltu.vi v1, v3, 17", "vmsgeu.vi v1, v3, -16"] {
        let err = assemble(asm, &Context::xlen64(), &mut NoLabels)
            .err()
            .unwrap()
            .to_string();
        assert!(
            err.contains("expected number in range -15..16"),
            "{asm}: {err}"
        );
    }
}
