use crate::bitvector::BitVector;

/// The `vtype` operand of `vsetvli` and `vsetivli`: the fields of the setting of
/// the vector unit in one value, as they are in the instruction word.
///
/// The names of the fields are the ones of Sail; `vtr` is the reserved bits
/// above `vma`. They are zero in a valid setting, but an instruction with other
/// values is not illegal here, it is the hart which sets `vill`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vtype(pub BitVector<11>);

impl Vtype {
    pub const fn new(bits: BitVector<11>) -> Self {
        Self(bits)
    }

    /// Reserved bits, 10:8
    pub const fn vtr(&self) -> BitVector<3> {
        BitVector::from_subword(self.0.val >> 8)
    }

    /// Mask agnostic, bit 7
    pub const fn ma(&self) -> BitVector<1> {
        BitVector::from_subword(self.0.val >> 7)
    }

    /// Tail agnostic, bit 6
    pub const fn ta(&self) -> BitVector<1> {
        BitVector::from_subword(self.0.val >> 6)
    }

    /// The selected element width, bits 5:3
    pub const fn sew(&self) -> BitVector<3> {
        BitVector::from_subword(self.0.val >> 3)
    }

    /// The vector register group multiplier, bits 2:0
    pub const fn lmul(&self) -> BitVector<3> {
        BitVector::from_subword(self.0.val)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_fields() {
        // vtr = 0b101, ma = 1, ta = 0, sew = 0b011, lmul = 0b110
        let vtype = Vtype(BitVector::new(0b101_1001_1110));

        assert_eq!(vtype.vtr().val, 0b101);
        assert_eq!(vtype.ma().val, 1);
        assert_eq!(vtype.ta().val, 0);
        assert_eq!(vtype.sew().val, 0b011);
        assert_eq!(vtype.lmul().val, 0b110);
    }
}
