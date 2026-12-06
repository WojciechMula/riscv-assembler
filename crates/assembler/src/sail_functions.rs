// Sail types
use crate::assembler::Signedness;
use crate::assembler::VectorHalf;
use crate::assembler::mul_op;
use crate::assembler::rounding_mode;
//

use crate::LabelResolverTrait;
use crate::bitvector::BitVector;
use crate::err;
use crate::parser::Parser;
use crate::sail_types::*;

pub fn encdec_reg(reg: regidx) -> BitVector<5> {
    BitVector::<5>::new(reg.0 as u32)
}

pub fn encdec_vreg(reg: vregidx) -> BitVector<5> {
    BitVector::<5>::new(reg.0 as u32)
}

pub fn encdec_freg(reg: fregidx) -> BitVector<5> {
    BitVector::<5>::new(reg.0 as u32)
}

pub fn bool_bit(f: bool) -> BitVector<1> {
    if f {
        BitVector::<1>::new(1)
    } else {
        BitVector::<1>::new(0)
    }
}

pub fn width_enc(v: word_width) -> BitVector<2> {
    match v {
        1 => BitVector::<2>::new(0b00),
        2 => BitVector::<2>::new(0b01),
        4 => BitVector::<2>::new(0b10),
        8 => BitVector::<2>::new(0b11),
        _ => unreachable!(),
    }
}

pub fn width_enc_wide(v: word_width_wide) -> BitVector<3> {
    match v {
        1 => BitVector::<3>::new(0b000),
        2 => BitVector::<3>::new(0b001),
        4 => BitVector::<3>::new(0b010),
        8 => BitVector::<3>::new(0b011),
        16 => BitVector::<3>::new(0b100),
        _ => unreachable!(),
    }
}

pub fn encdec_mul_op(val: mul_op) -> BitVector<3> {
    match val {
        mul_op {
            result_part: VectorHalf::Low,
            signed_rs1: Signedness::Signed,
            signed_rs2: Signedness::Signed,
        } => BitVector::<3>::new(0b000),
        mul_op {
            result_part: VectorHalf::High,
            signed_rs1: Signedness::Signed,
            signed_rs2: Signedness::Signed,
        } => BitVector::<3>::new(0b001),
        mul_op {
            result_part: VectorHalf::High,
            signed_rs1: Signedness::Signed,
            signed_rs2: Signedness::Unsigned,
        } => BitVector::<3>::new(0b010),
        mul_op {
            result_part: VectorHalf::High,
            signed_rs1: Signedness::Unsigned,
            signed_rs2: Signedness::Unsigned,
        } => BitVector::<3>::new(0b011),
        _ => unreachable!(),
    }
}

pub fn encdec_nfields(v: nfields) -> BitVector<3> {
    match v {
        1 => BitVector::<3>::new(0),
        2 => BitVector::<3>::new(1),
        3 => BitVector::<3>::new(2),
        4 => BitVector::<3>::new(3),
        5 => BitVector::<3>::new(4),
        6 => BitVector::<3>::new(5),
        7 => BitVector::<3>::new(6),
        8 => BitVector::<3>::new(7),
        _ => unreachable!(),
    }
}

pub fn encdec_nfields_pow2(v: nfields_pow2) -> BitVector<4> {
    match v {
        1 => BitVector::<4>::new(0b000),
        2 => BitVector::<4>::new(0b001),
        4 => BitVector::<4>::new(0b011),
        8 => BitVector::<4>::new(0b111),
        _ => unreachable!(),
    }
}

pub fn encdec_creg(reg: cregidx) -> BitVector<5> {
    BitVector::new(reg.0 as u32 | 0b01_000)
}

pub fn encdec_nreg(nreg: usize) -> BitVector<5> {
    match nreg {
        1 => BitVector::new(0b0_0000),
        2 => BitVector::new(0b0_0001),
        4 => BitVector::new(0b0_0011),
        8 => BitVector::new(0b0_0111),
        _ => unreachable!(),
    }
}

pub fn encdec_cfreg(reg: cfregidx) -> BitVector<5> {
    BitVector::new(reg.0 as u32 | 0b01_000)
}

/// Parses a register number written in decimal: `0`..`max`, without leading zeros.
fn register_number(digits: &[u8], max: u8) -> Option<u8> {
    let number = match *digits {
        [d @ b'0'..=b'9'] => d - b'0',
        [d1 @ b'1'..=b'9', d2 @ b'0'..=b'9'] => (d1 - b'0') * 10 + (d2 - b'0'),
        _ => return None,
    };

    (number <= max).then_some(number)
}

/// The number of an integer register given by its architectural name (`x7`) or
/// its ABI name (`t2`, `fp`).
///
/// The names are decoded instead of being looked up in a table of strings, which
/// is about 100 comparisons.
fn gpr_number(name: &str) -> Option<u8> {
    let (&first, rest) = name.as_bytes().split_first()?;

    match (first, rest) {
        (b'x', digits) => register_number(digits, 31),
        (b'a', digits) => register_number(digits, 7).map(|n| 10 + n),
        (b't', b"p") => Some(4),
        (b't', digits) => match register_number(digits, 6)? {
            n @ 0..=2 => Some(5 + n),
            n => Some(28 + n - 3),
        },
        (b's', b"p") => Some(2),
        (b's', digits) => match register_number(digits, 11)? {
            n @ 0..=1 => Some(8 + n),
            n => Some(18 + n - 2),
        },
        (b'z', b"ero") => Some(0),
        (b'r', b"a") => Some(1),
        (b'g', b"p") => Some(3),
        (b'f', b"p") => Some(8),
        _ => None,
    }
}

/// The number of a floating-point register given by its architectural name
/// (`f7`) or its ABI name (`ft7`, `fs0`, `fa3`).
fn fpr_number(name: &str) -> Option<u8> {
    let (b'f', rest) = name.as_bytes().split_first()? else {
        return None;
    };

    match rest.split_first() {
        Some((b't', digits)) => match register_number(digits, 11)? {
            n @ 0..=7 => Some(n),
            n => Some(28 + n - 8),
        },
        Some((b's', digits)) => match register_number(digits, 11)? {
            n @ 0..=1 => Some(8 + n),
            n => Some(18 + n - 2),
        },
        Some((b'a', digits)) => register_number(digits, 7).map(|n| 10 + n),
        _ => register_number(rest, 31),
    }
}

pub fn reg_name(parser: &mut Parser) -> crate::Result<regidx> {
    let ident = parser.expect_alpha_num()?;

    match gpr_number(ident) {
        Some(number) => Ok(regidx(number)),
        None => err!("expected a GPR register, got `{ident}`"),
    }
}

pub fn freg_name(parser: &mut Parser) -> crate::Result<fregidx> {
    let ident = parser.expect_alpha_num()?;

    match fpr_number(ident) {
        Some(number) => Ok(fregidx(number)),
        None => err!("expected an FP register, got `{ident}`"),
    }
}

pub fn cfreg_name(p: &mut Parser) -> crate::Result<cfregidx> {
    let fregidx(id) = freg_name(p)?;

    if (id & 0b11_000) != 0b01_000 {
        return err!("instruction does not support this register");
    }

    Ok(cfregidx(id))
}

pub fn creg_name(parser: &mut Parser) -> crate::Result<cregidx> {
    let regidx(id) = reg_name(parser)?;

    if (id & 0b11_000) != 0b01_000 {
        return err!("instruction does not support this register");
    }

    Ok(cregidx(id))
}

pub fn vreg_name(parser: &mut Parser) -> crate::Result<vregidx> {
    let ident = parser.expect_alpha_num()?;

    match ident
        .strip_prefix('v')
        .and_then(|n| register_number(n.as_bytes(), 31))
    {
        Some(number) => Ok(vregidx(number)),
        None => err!("expected a vector register, got `{ident}`"),
    }
}

pub fn sp_reg_name(parser: &mut Parser) -> crate::Result<()> {
    let reg = reg_name(parser)?;

    if reg != sp {
        return err!("expected stack pointer (sp or x2)");
    }

    Ok(())
}

pub fn freg_or_reg_name(parser: &mut Parser) -> crate::Result<fregidx> {
    let ident = parser.expect_alpha_num()?;

    match gpr_number(ident).or_else(|| fpr_number(ident)) {
        Some(number) => Ok(fregidx(number)),
        None => err!("expected a GPR or FP register, got `{ident}`"),
    }
}

/// The predecessor or successor set of `fence`: `0` or a non-empty selection of
/// the letters `i`, `o`, `r`, `w` (in this order).
pub fn fence_bits(p: &mut Parser) -> crate::Result<BitVector<4>> {
    let set = p.expect_alpha_num()?;
    if set == "0" {
        return Ok(BitVector::<4>::zero());
    }

    let mut bits = 0_u32;
    let mut rest = set;
    for (index, letter) in ['i', 'o', 'r', 'w'].into_iter().enumerate() {
        if let Some(suffix) = rest.strip_prefix(letter) {
            bits |= 1 << (3 - index);
            rest = suffix;
        }
    }

    if rest.is_empty() {
        Ok(BitVector::<4>::new(bits))
    } else {
        err!(
            "`{set}` is not a valid set of fence operands, expected `0` or letters from `iorw` in this order"
        )
    }
}

pub fn maybe_vmask(p: &mut Parser) -> crate::Result<BitVector<1>> {
    if p.try_consume(",") {
        p.skip_ws();
        p.expect("v0.t")?;

        Ok(BitVector::<1>::new(0))
    } else {
        Ok(BitVector::<1>::new(1))
    }
}

pub fn frm_mnemonic(p: &mut Parser) -> crate::Result<rounding_mode> {
    let ident = p.expect_alpha_num()?;
    match ident {
        "rne" => Ok(rounding_mode::RM_RNE),
        "rtz" => Ok(rounding_mode::RM_RTZ),
        "rdn" => Ok(rounding_mode::RM_RDN),
        "rup" => Ok(rounding_mode::RM_RUP),
        "rmm" => Ok(rounding_mode::RM_RMM),
        "dyn" => Ok(rounding_mode::RM_DYN),
        _ => err!("`{ident}` is not a valid rouding mode"),
    }
}

pub fn resolve_label<const N: usize>(
    p: &mut Parser,
    l: &mut dyn LabelResolverTrait,
) -> crate::Result<BitVector<N>> {
    let k = 1_i64 << (N - 1);
    let min = -k;
    let max = k - 1;

    let offset = if let Some(offset) = p.try_number()? {
        if offset < min || offset > max {
            return err!("offset '{offset}' outside range {min}..{max}");
        }

        offset
    } else {
        let ident = p.expect_label()?;
        let offset = l.lookup(ident);
        if offset < min || offset > max {
            return err!(
                "label '{ident}' resolved to offset {offset} which is outside range {min}..{max}"
            );
        }

        offset
    };

    Ok(BitVector::<N>::new_safe(offset as u32))
}

pub fn vtype_assembly(p: &mut Parser) -> crate::Result<u32> {
    p.skip_ws();
    let ident = p.expect_alpha_num()?;
    let sew = match ident {
        "e8" => 0b000,
        "e16" => 0b001,
        "e32" => 0b010,
        "e64" => 0b011,
        _ => return err!("`{ident}` is not a valid SEW"),
    };

    let mut lmul: Option<u32> = None;
    let mut mask: Option<u32> = None;
    let mut tail: Option<u32> = None;
    for _ in 0..3 {
        p.skip_ws();
        if !p.try_consume(",") {
            break;
        }
        p.skip_ws();

        match vtype_assembly_aux(p)? {
            (VTypeField::Lmul, val) => {
                if lmul.is_none() {
                    lmul = Some(val);
                } else {
                    return err!(
                        "unexpected LMUL; fields have be in the following order: SEW, LMUL, tail, mask"
                    );
                }
            }
            (VTypeField::Tail, val) => {
                if mask.is_none() {
                    tail = Some(val);
                    if lmul.is_none() {
                        lmul = Some(0);
                    }
                } else {
                    return err!(
                        "unexpected tail policy; fields have be in the follwing order: SEW, LMUL, tail, mask"
                    );
                }
            }
            (VTypeField::Mask, val) => {
                if mask.is_none() {
                    mask = Some(val);
                    if lmul.is_none() {
                        lmul = Some(0);
                    }
                    if tail.is_none() {
                        tail = Some(0);
                    }
                } else {
                    return err!(
                        "unexpected mask policy; fields have be in the follwing order: SEW, LMUL, tail, mask"
                    );
                }
            }
        }
    }

    let mask = mask.unwrap_or(0);
    let tail = tail.unwrap_or(0);
    let lmul = lmul.unwrap_or(0);

    Ok((mask << 7) | (tail << 6) | (sew << 3) | lmul)
}

enum VTypeField {
    Lmul,
    Mask,
    Tail,
}

fn vtype_assembly_aux(p: &mut Parser) -> crate::Result<(VTypeField, u32)> {
    let ident = p.expect_alpha_num()?;
    match ident {
        "mf8" => Ok((VTypeField::Lmul, 0b101)),
        "mf4" => Ok((VTypeField::Lmul, 0b110)),
        "mf2" => Ok((VTypeField::Lmul, 0b111)),
        "m1" => Ok((VTypeField::Lmul, 0b000)),
        "m2" => Ok((VTypeField::Lmul, 0b001)),
        "m4" => Ok((VTypeField::Lmul, 0b010)),
        "m8" => Ok((VTypeField::Lmul, 0b011)),

        "ma" => Ok((VTypeField::Mask, 1)),
        "mu" => Ok((VTypeField::Mask, 0)),

        "ta" => Ok((VTypeField::Tail, 1)),
        "tu" => Ok((VTypeField::Tail, 0)),

        _ => err!("`{ident}` is not a valid LMUL, mask or tail agnostic symbol"),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const GPR_ABI_NAMES: [&str; 32] = [
        "zero", "ra", "sp", "gp", "tp", "t0", "t1", "t2", "s0", "s1", "a0", "a1", "a2", "a3", "a4",
        "a5", "a6", "a7", "s2", "s3", "s4", "s5", "s6", "s7", "s8", "s9", "s10", "s11", "t3", "t4",
        "t5", "t6",
    ];

    const FPR_ABI_NAMES: [&str; 32] = [
        "ft0", "ft1", "ft2", "ft3", "ft4", "ft5", "ft6", "ft7", "fs0", "fs1", "fa0", "fa1", "fa2",
        "fa3", "fa4", "fa5", "fa6", "fa7", "fs2", "fs3", "fs4", "fs5", "fs6", "fs7", "fs8", "fs9",
        "fs10", "fs11", "ft8", "ft9", "ft10", "ft11",
    ];

    #[test]
    fn test_integer_register_names() {
        for (number, name) in GPR_ABI_NAMES.iter().enumerate() {
            assert_eq!(gpr_number(name), Some(number as u8), "{name}");
            assert_eq!(gpr_number(&format!("x{number}")), Some(number as u8));
        }

        assert_eq!(gpr_number("fp"), Some(8));
    }

    #[test]
    fn test_floating_point_register_names() {
        for (number, name) in FPR_ABI_NAMES.iter().enumerate() {
            assert_eq!(fpr_number(name), Some(number as u8), "{name}");
            assert_eq!(fpr_number(&format!("f{number}")), Some(number as u8));
        }
    }

    #[test]
    fn test_invalid_register_names() {
        for name in [
            "", "x", "x32", "x01", "x007", "x-1", "X1", "s12", "t7", "a8", "tp1", "sp1", "zero1",
            "zer", "ra0", "gp0", "fp0", "f", "f32", "f01", "ft12", "fs12", "fa8", "fx1", "F1",
            "v1", "xf", "é", "x1é",
        ] {
            assert_eq!(gpr_number(name), None, "{name}");
        }

        for name in [
            "", "f", "f32", "f01", "ft12", "fs12", "fa8", "fp", "fx1", "F1", "x1", "t0",
        ] {
            assert_eq!(fpr_number(name), None, "{name}");
        }
    }

    #[test]
    fn test_vector_register_names() {
        let parse = |s: &str| vreg_name(&mut Parser::new(s)).ok().map(|r| r.0);

        assert_eq!(parse("v0"), Some(0));
        assert_eq!(parse("v31"), Some(31));
        assert_eq!(parse("v32"), None);
        assert_eq!(parse("v01"), None);
        assert_eq!(parse("x1"), None);
    }
}
