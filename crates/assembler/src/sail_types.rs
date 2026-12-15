use crate::bitvector::BitVector;

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct regidx(pub u8);

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct vregidx(pub u8);

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct fregidx(pub u8);

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct cfregidx(pub u8);

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct cregidx(pub u8);

#[allow(non_camel_case_types)]
pub type word_width = u8;

#[allow(non_camel_case_types)]
pub type word_width_wide = u8;

#[allow(non_camel_case_types)]
pub type nfields = u8;

#[allow(non_camel_case_types)]
pub type nfields_pow2 = u8;

#[allow(non_camel_case_types)]
pub type shamt_zba = BitVector<2>;

#[allow(non_camel_case_types)]
pub type csreg = BitVector<12>;

#[allow(non_upper_case_globals)]
pub const zreg: regidx = regidx(0);

#[allow(non_upper_case_globals)]
pub const x0: regidx = regidx(0);

#[allow(non_upper_case_globals)]
pub const x1: regidx = regidx(1);

#[allow(non_upper_case_globals)]
pub const sp: regidx = regidx(0b10);

#[allow(non_upper_case_globals)]
pub const ra: regidx = regidx(1);

#[allow(non_upper_case_globals)]
pub const t0: regidx = regidx(5);
