//! Pseudoinstructions of `assets/pseudoinstructions.sail`. The expected words
//! come from GNU as, except for Zvabd. The immediates of the vector comparisons are tested in
//! `encoding.rs`.

use assembler::Context;
use assembler::LabelResolverTrait;
use assembler::assemble;

/// Every label is 16 bytes ahead.
struct Labels;

impl LabelResolverTrait for Labels {
    fn lookup(&mut self, _label: &str) -> i64 {
        16
    }
}

fn check(cases: &[(&str, u32)]) {
    for &(asm, expected) in cases {
        match assemble(asm, &Context::xlen64(), &mut Labels) {
            Ok(got) => assert_eq!(got, expected, "{asm}: got {got:08x}, not {expected:08x}"),
            Err(err) => panic!("{asm}: {err}"),
        }
    }
}

#[test]
fn test_integer() {
    check(&[
        ("nop", 0x00000013),
        ("mv a0, a1", 0x00058513),
        ("not a0, a1", 0xfff5c513),
        ("neg a0, a1", 0x40b00533),
        ("negw a0, a1", 0x40b0053b),
        ("sext.w a0, a1", 0x0005851b),
        ("zext.b a0, a1", 0x0ff5f513),
        ("seqz a0, a1", 0x0015b513),
        ("snez a0, a1", 0x00b03533),
        ("sltz a0, a1", 0x0005a533),
        ("sgtz a0, a1", 0x00b02533),
        ("sgt a0, a1, a2", 0x00b62533),
        ("sgtu a0, a1, a2", 0x00b63533),
        ("zext.w a0, a1", 0x0805853b),
    ]);
}

#[test]
fn test_floating_point() {
    check(&[
        ("fmv.h fa0, fa1", 0x24b58553),
        ("fabs.h fa0, fa1", 0x24b5a553),
        ("fneg.h fa0, fa1", 0x24b59553),
        ("fgt.h a0, fa1, fa2", 0xa4b61553),
        ("fge.h a0, fa1, fa2", 0xa4b60553),
        ("fmv.s fa0, fa1", 0x20b58553),
        ("fabs.s fa0, fa1", 0x20b5a553),
        ("fneg.s fa0, fa1", 0x20b59553),
        ("fgt.s a0, fa1, fa2", 0xa0b61553),
        ("fge.s a0, fa1, fa2", 0xa0b60553),
        ("fmv.d fa0, fa1", 0x22b58553),
        ("fabs.d fa0, fa1", 0x22b5a553),
        ("fneg.d fa0, fa1", 0x22b59553),
        ("fgt.d a0, fa1, fa2", 0xa2b61553),
        ("fge.d a0, fa1, fa2", 0xa2b60553),
    ]);
}

/// The label is 16 bytes ahead.
#[test]
fn test_branches_and_jumps() {
    check(&[
        ("beqz a0, target", 0x00050863),
        ("bnez a0, target", 0x00051863),
        ("blez a0, target", 0x00a05863),
        ("bgez a0, target", 0x00055863),
        ("bltz a0, target", 0x00054863),
        ("bgtz a0, target", 0x00a04863),
        ("bgt a0, a1, target", 0x00a5c863),
        ("ble a0, a1, target", 0x00a5d863),
        ("bgtu a0, a1, target", 0x00a5e863),
        ("bleu a0, a1, target", 0x00a5f863),
        ("j target", 0x0100006f),
        ("jr a0", 0x00050067),
        ("jr 8(a0)", 0x00850067),
        ("jalr a0", 0x000500e7),
        ("jalr 8(a0)", 0x008500e7),
        ("jalr (a0)", 0x000500e7),
        ("jalr a0, a1", 0x00058567),
        ("jalr a0, 8(a1)", 0x00858567),
        ("jal target", 0x010000ef),
        ("ret", 0x00008067),
    ]);
}

#[test]
fn test_csr() {
    check(&[
        ("csrr a0, mscratch", 0x34002573),
        ("csrw mscratch, a0", 0x34051073),
        ("csrs mscratch, a0", 0x34052073),
        ("csrc mscratch, a0", 0x34053073),
        ("csrwi mscratch, 5", 0x3402d073),
        ("csrsi mscratch, 5", 0x3402e073),
        ("csrci mscratch, 5", 0x3402f073),
        ("frcsr a0", 0x00302573),
        ("fscsr a0, a1", 0x00359573),
        ("fscsr a1", 0x00359073),
        ("frrm a0", 0x00202573),
        ("fsrm a0, a1", 0x00259573),
        ("fsrm a1", 0x00259073),
        ("fsrmi a0, 3", 0x0021d573),
        ("fsrmi 3", 0x0021d073),
        ("frflags a0", 0x00102573),
        ("fsflags a0, a1", 0x00159573),
        ("fsflags a1", 0x00159073),
        ("fsflagsi a0, 3", 0x0011d573),
        ("fsflagsi 3", 0x0011d073),
        ("rdcycle a0", 0xc0002573),
        ("rdtime a0", 0xc0102573),
        ("rdinstret a0", 0xc0202573),
        ("unimp", 0xc0001073),
    ]);
}

/// The upper halves of the counters exist only in the 32-bit mode.
#[test]
fn test_upper_halves_of_counters() {
    for (asm, expected) in [
        ("rdcycleh a0", 0xc8002573),
        ("rdtimeh a0", 0xc8102573),
        ("rdinstreth a0", 0xc8202573),
    ] {
        let got = assemble(asm, &Context::xlen32(), &mut Labels).unwrap();
        assert_eq!(got, expected, "{asm}");
        assert!(assemble(asm, &Context::xlen64(), &mut Labels).is_err());
    }
}

#[test]
fn test_vector() {
    check(&[
        ("vfneg.v v1, v2", 0x262110d7),
        ("vfabs.v v1, v2, v0.t", 0x282110d7),
        ("vneg.v v1, v2", 0x0e2040d7),
        ("vnot.v v1, v2, v0.t", 0x2c2fb0d7),
        ("vncvt.x.x.w v2, v4", 0xb2404157),
        ("vwcvt.x.x.v v2, v4", 0xc6406157),
        ("vwcvtu.x.x.v v2, v4, v0.t", 0xc0406157),
        ("vl1r.v v8, (a0)", 0x02850407),
        ("vl2r.v v8, (a0)", 0x22850407),
        ("vl4r.v v8, (a0)", 0x62850407),
        ("vl8r.v v8, (a0)", 0xe2850407),
    ]);
}

/// The expected words follow Zvabd 0.9. GNU as 2.47 implements 0.7, where
/// `vabs.v` is a separate instruction.
#[test]
fn test_vector_absolute_value() {
    check(&[
        ("vabs.v v1, v2", 0x562060d7),
        ("vabs.v v1, v2, v0.t", 0x542060d7),
        ("vabd.vx v1, v2, zero", 0x562060d7),
        ("vabd.vx v1, v2, zero, v0.t", 0x542060d7),
    ]);
}

#[test]
fn test_vector_masks() {
    check(&[
        ("vmmv.m v1, v2", 0x662120d7),
        ("vmclr.m v1", 0x6e10a0d7),
        ("vmnot.m v1, v2", 0x762120d7),
        ("vmset.m v1", 0x7e10a0d7),
    ]);
}

/// These are encoded as the opposite comparison of the swapped registers.
#[test]
fn test_vector_swapped_sources() {
    check(&[
        ("vmsge.vv v1, v2, v3", 0x763100d7),
        ("vmsge.vv v1, v2, v3, v0.t", 0x743100d7),
        ("vmsgeu.vv v1, v2, v3", 0x723100d7),
        ("vmsgeu.vv v1, v2, v3, v0.t", 0x703100d7),
        ("vmsgt.vv v1, v2, v3", 0x6e3100d7),
        ("vmsgt.vv v1, v2, v3, v0.t", 0x6c3100d7),
        ("vmsgtu.vv v1, v2, v3", 0x6a3100d7),
        ("vmsgtu.vv v1, v2, v3, v0.t", 0x683100d7),
        ("vmfge.vv v1, v2, v3", 0x663110d7),
        ("vmfge.vv v1, v2, v3, v0.t", 0x643110d7),
        ("vmfgt.vv v1, v2, v3", 0x6e3110d7),
        ("vmfgt.vv v1, v2, v3, v0.t", 0x6c3110d7),
    ]);
}

#[test]
fn test_fence() {
    check(&[("fence", 0x0ff0000f), ("fence rw, w", 0x0310000f)]);
}
