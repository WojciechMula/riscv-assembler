use crate::bitvector::BitVector;

/// The operands of `fence`: `fm`, `pred` and `succ`, as they are in the
/// instruction word (bits 31:20). Kept together in 2 bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FenceOperands(u16);

impl FenceOperands {
    pub const fn new(bits: BitVector<12>) -> Self {
        Self(bits.val as u16)
    }

    /// All the 12 bits
    pub const fn bits(&self) -> BitVector<12> {
        BitVector::new(self.0 as u32)
    }

    /// The fence mode, bits 11:8; 0b1000 is `fence.tso`
    pub const fn fm(&self) -> BitVector<4> {
        BitVector::from_subword((self.0 >> 8) as u32)
    }

    /// The predecessor set, bits 7:4: I, O, R, W
    pub const fn pred(&self) -> BitVector<4> {
        BitVector::from_subword((self.0 >> 4) as u32)
    }

    /// The successor set, bits 3:0: I, O, R, W
    pub const fn succ(&self) -> BitVector<4> {
        BitVector::from_subword(self.0 as u32)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_fields() {
        // fm = 0b1000, pred = 0b0011, succ = 0b0101
        let operands = FenceOperands::new(BitVector::new(0b1000_0011_0101));

        assert_eq!(operands.fm().val, 0b1000);
        assert_eq!(operands.pred().val, 0b0011);
        assert_eq!(operands.succ().val, 0b0101);
        assert_eq!(operands.bits().val, 0b1000_0011_0101);
        assert_eq!(std::mem::size_of::<FenceOperands>(), 2);
    }
}
