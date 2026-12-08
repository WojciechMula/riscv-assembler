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

/// Sail prints the sources of these in the wrong order.
#[test]
fn test_widening_multiply_add() {
    check(
        Context::xlen64(),
        &[
            ("vfwmacc.vv v1, v2, v3", 0xf23110d7),
            ("vfwnmacc.vv v1, v2, v3", 0xf63110d7),
            ("vfwmsac.vv v1, v2, v3", 0xfa3110d7),
            ("vfwnmsac.vv v1, v2, v3", 0xfe3110d7),
            ("vfwmacc.vv v1, v2, v3, v0.t", 0xf03110d7),
        ],
    );
}

/// In Sail all these immediates are signed.
#[test]
fn test_unsigned_vector_immediates() {
    check(
        Context::xlen64(),
        &[
            ("vsll.vi v1, v2, 31", 0x962fb0d7),
            ("vsrl.vi v1, v2, 31", 0xa22fb0d7),
            ("vsra.vi v1, v2, 31", 0xa62fb0d7),
            ("vssrl.vi v1, v2, 31", 0xaa2fb0d7),
            ("vssra.vi v1, v2, 31", 0xae2fb0d7),
            ("vslideup.vi v1, v2, 31", 0x3a2fb0d7),
            ("vslidedown.vi v1, v2, 31", 0x3e2fb0d7),
            ("vrgather.vi v1, v2, 31", 0x322fb0d7),
            ("vsll.vi v1, v2, 0, v0.t", 0x942030d7),
        ],
    );

    for mnemonic in [
        "vsll.vi",
        "vsrl.vi",
        "vsra.vi",
        "vssrl.vi",
        "vssra.vi",
        "vslideup.vi",
        "vslidedown.vi",
        "vrgather.vi",
    ] {
        check_rejected(&[
            &format!("{mnemonic} v1, v2, -1"),
            &format!("{mnemonic} v1, v2, 32"),
        ]);
    }
}

/// Sail requires a separator too many before the mask.
#[test]
fn test_bf16_conversions() {
    check(
        Context::xlen64(),
        &[
            ("vfncvtbf16.f.f.w v8, v16", 0x4b0e9457),
            ("vfncvtbf16.f.f.w v8, v16, v0.t", 0x490e9457),
            ("vfwcvtbf16.f.f.v v8, v16", 0x4b069457),
            ("vfwcvtbf16.f.f.v v8, v16, v0.t", 0x49069457),
        ],
    );

    check_rejected(&[
        "vfncvtbf16.f.f.w v8, v16,",
        "vfwcvtbf16.f.f.v v8, v16, , v0.t",
    ]);
}

/// In Sail the offset is unsigned.
#[test]
fn test_prefetch_offset() {
    check(
        Context::xlen64(),
        &[
            ("prefetch.i 0(a0)", 0x00056013),
            ("prefetch.r 2016(a0)", 0x7e156013),
            ("prefetch.w -32(a0)", 0xfe356013),
            ("prefetch.w -2048(a0)", 0x80356013),
        ],
    );

    check_rejected(&[
        "prefetch.w 2048(a0)",
        "prefetch.w 4064(a0)",
        "prefetch.w -2080(a0)",
        "prefetch.w 16(a0)",
    ]);
}

fn check_rejected(cases: &[&str]) {
    for asm in cases {
        assert!(
            assemble(asm, &Context::xlen64(), &mut NoLabels).is_err(),
            "{asm}"
        );
    }
}

/// The immediate of `c.nop` is signed and can be left out, but it isn't zero.
#[test]
fn test_compressed_nop() {
    check(
        Context::xlen64(),
        &[
            ("c.nop", 0x0001),
            ("c.nop 1", 0x0005),
            ("c.nop 31", 0x007d),
            ("c.nop -1", 0x107d),
            ("c.nop -32", 0x1001),
        ],
    );

    check_rejected(&["c.nop 0", "c.nop 32", "c.nop 63", "c.nop -33", "c.nop a0"]);
}

/// Sail defines the syntax of `fence.i` in one-directional entries.
#[test]
fn test_fence_i() {
    check(Context::xlen64(), &[("fence.i", 0x0000100f)]);
    check(Context::xlen32(), &[("fence.i", 0x0000100f)]);

    check_rejected(&["fence.i a0"]);
}

/// `zext.h` has a different encoding in each mode.
#[test]
fn test_zero_extend_halfword() {
    check(Context::xlen32(), &[("zext.h a0, a1", 0x0805c533)]);
    check(Context::xlen64(), &[("zext.h a0, a1", 0x0805c53b)]);
}
