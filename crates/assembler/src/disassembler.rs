#![allow(clippy::identity_op)]
#![allow(clippy::redundant_field_names)]
#![allow(clippy::upper_case_acronyms)]
// Code generated automatically; DO NOT EDIT
use crate::assembler::*;
use crate::helpers::*;
/// The types of the fields of `Instruction`.
pub mod types {
    pub use crate::assembler::Signedness;
    pub use crate::assembler::VectorHalf;
    pub use crate::assembler::amoop;
    pub use crate::assembler::biop;
    pub use crate::assembler::biop_zbs;
    pub use crate::assembler::bop;
    pub use crate::assembler::brop_zbb;
    pub use crate::assembler::brop_zbkb;
    pub use crate::assembler::brop_zbs;
    pub use crate::assembler::bropw_zbb;
    pub use crate::assembler::cbop_zicbom;
    pub use crate::assembler::cbop_zicbop;
    pub use crate::assembler::csrop;
    pub use crate::assembler::extop_zbb;
    pub use crate::assembler::f_bin_f_op_D;
    pub use crate::assembler::f_bin_f_op_H;
    pub use crate::assembler::f_bin_op_f_S;
    pub use crate::assembler::f_bin_op_x_S;
    pub use crate::assembler::f_bin_rm_op_D;
    pub use crate::assembler::f_bin_rm_op_H;
    pub use crate::assembler::f_bin_rm_op_S;
    pub use crate::assembler::f_bin_x_op_D;
    pub use crate::assembler::f_bin_x_op_H;
    pub use crate::assembler::f_madd_op_D;
    pub use crate::assembler::f_madd_op_H;
    pub use crate::assembler::f_madd_op_S;
    pub use crate::assembler::f_un_f_op_D;
    pub use crate::assembler::f_un_f_op_H;
    pub use crate::assembler::f_un_op_f_S;
    pub use crate::assembler::f_un_op_x_S;
    pub use crate::assembler::f_un_rm_ff_op_D;
    pub use crate::assembler::f_un_rm_ff_op_H;
    pub use crate::assembler::f_un_rm_ff_op_S;
    pub use crate::assembler::f_un_rm_fx_op_D;
    pub use crate::assembler::f_un_rm_fx_op_H;
    pub use crate::assembler::f_un_rm_fx_op_S;
    pub use crate::assembler::f_un_rm_xf_op_D;
    pub use crate::assembler::f_un_rm_xf_op_H;
    pub use crate::assembler::f_un_rm_xf_op_S;
    pub use crate::assembler::f_un_x_op_D;
    pub use crate::assembler::f_un_x_op_H;
    pub use crate::assembler::fvffunct6;
    pub use crate::assembler::fvfmafunct6;
    pub use crate::assembler::fvfmfunct6;
    pub use crate::assembler::fvvfunct6;
    pub use crate::assembler::fvvmafunct6;
    pub use crate::assembler::fvvmfunct6;
    pub use crate::assembler::fwffunct6;
    pub use crate::assembler::fwvffunct6;
    pub use crate::assembler::fwvfmafunct6;
    pub use crate::assembler::fwvfunct6;
    pub use crate::assembler::fwvvfunct6;
    pub use crate::assembler::fwvvmafunct6;
    pub use crate::assembler::hlvop;
    pub use crate::assembler::indexed_mop;
    pub use crate::assembler::iop;
    pub use crate::assembler::mmfunct6;
    pub use crate::assembler::mul_op;
    pub use crate::assembler::mvvfunct6;
    pub use crate::assembler::mvvmafunct6;
    pub use crate::assembler::mvxfunct6;
    pub use crate::assembler::mvxmafunct6;
    pub use crate::assembler::nifunct6;
    pub use crate::assembler::nisfunct6;
    pub use crate::assembler::ntl_type;
    pub use crate::assembler::nvfunct6;
    pub use crate::assembler::nvsfunct6;
    pub use crate::assembler::nxfunct6;
    pub use crate::assembler::nxsfunct6;
    pub use crate::assembler::rfvvfunct6;
    pub use crate::assembler::rfwvvfunct6;
    pub use crate::assembler::rivvfunct6;
    pub use crate::assembler::rmvvfunct6;
    pub use crate::assembler::rop;
    pub use crate::assembler::ropw;
    pub use crate::assembler::rounding_mode;
    pub use crate::assembler::sop;
    pub use crate::assembler::sopw;
    pub use crate::assembler::uop;
    pub use crate::assembler::vextfunct6;
    pub use crate::assembler::vfnunary0;
    pub use crate::assembler::vfunary0;
    pub use crate::assembler::vfunary1;
    pub use crate::assembler::vfwunary0;
    pub use crate::assembler::vicmpfunct6;
    pub use crate::assembler::vifunct6;
    pub use crate::assembler::vimcfunct6;
    pub use crate::assembler::vimfunct6;
    pub use crate::assembler::vimsfunct6;
    pub use crate::assembler::visgfunct6;
    pub use crate::assembler::vlewidth;
    pub use crate::assembler::vmlsop;
    pub use crate::assembler::vvcmpfunct6;
    pub use crate::assembler::vvfunct6;
    pub use crate::assembler::vvmcfunct6;
    pub use crate::assembler::vvmfunct6;
    pub use crate::assembler::vvmsfunct6;
    pub use crate::assembler::vxcmpfunct6;
    pub use crate::assembler::vxfunct6;
    pub use crate::assembler::vxmcfunct6;
    pub use crate::assembler::vxmfunct6;
    pub use crate::assembler::vxmsfunct6;
    pub use crate::assembler::vxsgfunct6;
    pub use crate::assembler::wmvvfunct6;
    pub use crate::assembler::wmvxfunct6;
    pub use crate::assembler::wrsop;
    pub use crate::assembler::wvfunct6;
    pub use crate::assembler::wvvfunct6;
    pub use crate::assembler::wvxfunct6;
    pub use crate::assembler::wxfunct6;
    pub use crate::assembler::zicondop;
    pub use crate::assembler::zilx_mode;
    pub use crate::assembler::zvabd_vabd_func6;
    pub use crate::assembler::zvabd_vwabda_func6;
    pub use crate::assembler::zvk_vaesdf_funct6;
    pub use crate::assembler::zvk_vaesdm_funct6;
    pub use crate::assembler::zvk_vaesef_funct6;
    pub use crate::assembler::zvk_vaesem_funct6;
    pub use crate::assembler::zvk_vsha2_funct6;
    pub use crate::assembler::zvk_vsm4r_funct6;
    pub use crate::bitvector::BitVector;
    pub use crate::sail_types::*;
}
/// A decoded instruction. It mirrors `union instruction` of the Sail model:
/// the names of the variants and of their types are the same, and so are the
/// fields. Immediates are raw bits, not sign-extended, and they have the implicit
/// zeros at the bottom (a branch offset has 13 bits). Compressed instructions
/// are not expanded.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Instruction {
    ADDIW {
        imm: BitVector<12>,
        rs1: regidx,
        rd: regidx,
    },
    AES32DSI {
        bs: BitVector<2>,
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    AES32DSMI {
        bs: BitVector<2>,
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    AES32ESI {
        bs: BitVector<2>,
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    AES32ESMI {
        bs: BitVector<2>,
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    AES64DS {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    AES64DSM {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    AES64ES {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    AES64ESM {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    AES64IM {
        rs1: regidx,
        rd: regidx,
    },
    AES64KS1I {
        rnum: BitVector<4>,
        rs1: regidx,
        rd: regidx,
    },
    AES64KS2 {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    AMO {
        op: amoop,
        aq: bool,
        rl: bool,
        rs2: regidx,
        rs1: regidx,
        size: word_width_wide,
        rd: regidx,
    },
    BITYPE {
        imm: BitVector<13>,
        cimm: BitVector<5>,
        rs1: regidx,
        op: biop,
    },
    BREV8 {
        rs1: regidx,
        rd: regidx,
    },
    BTYPE {
        imm: BitVector<13>,
        rs2: regidx,
        rs1: regidx,
        op: bop,
    },
    CLMUL {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    CLMULH {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    CLMULR {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    CLZ {
        rs1: regidx,
        rd: regidx,
    },
    CLZW {
        rs1: regidx,
        rd: regidx,
    },
    CPOP {
        rs1: regidx,
        rd: regidx,
    },
    CPOPW {
        rs1: regidx,
        rd: regidx,
    },
    CSRImm {
        csr: csreg,
        imm: BitVector<5>,
        rd: regidx,
        op: csrop,
    },
    CSRReg {
        csr: csreg,
        rs1: regidx,
        rd: regidx,
        op: csrop,
    },
    CTZ {
        rs1: regidx,
        rd: regidx,
    },
    CTZW {
        rs1: regidx,
        rd: regidx,
    },
    C_ADD {
        rsd: regidx,
        rs2: regidx,
    },
    C_ADDI {
        imm: BitVector<6>,
        rsd: regidx,
    },
    C_ADDI16SP {
        nzimm: BitVector<6>,
    },
    C_ADDI4SPN {
        rd: cregidx,
        nzimm: BitVector<8>,
    },
    C_ADDIW {
        imm: BitVector<6>,
        rsd: regidx,
    },
    C_ADDW {
        rsd: cregidx,
        rs2: cregidx,
    },
    C_AND {
        rsd: cregidx,
        rs2: cregidx,
    },
    C_ANDI {
        imm: BitVector<6>,
        rsd: cregidx,
    },
    C_BEQZ {
        imm: BitVector<8>,
        rs: cregidx,
    },
    C_BNEZ {
        imm: BitVector<8>,
        rs: cregidx,
    },
    C_EBREAK,
    C_FLD {
        uimm: BitVector<5>,
        rs1: cregidx,
        rd: cfregidx,
    },
    C_FLDSP {
        uimm: BitVector<6>,
        rd: fregidx,
    },
    C_FLW {
        uimm: BitVector<5>,
        rs1: cregidx,
        rd: cfregidx,
    },
    C_FLWSP {
        uimm: BitVector<6>,
        rd: fregidx,
    },
    C_FSD {
        uimm: BitVector<5>,
        rs1: cregidx,
        rs2: cfregidx,
    },
    C_FSDSP {
        uimm: BitVector<6>,
        rs2: fregidx,
    },
    C_FSW {
        uimm: BitVector<5>,
        rs1: cregidx,
        rs2: cfregidx,
    },
    C_FSWSP {
        uimm: BitVector<6>,
        rs2: fregidx,
    },
    C_J {
        imm: BitVector<11>,
    },
    C_JAL {
        imm: BitVector<11>,
    },
    C_JALR {
        rs1: regidx,
    },
    C_JR {
        rs1: regidx,
    },
    C_LBU {
        uimm: BitVector<2>,
        rdc: cregidx,
        rsc1: cregidx,
    },
    C_LD {
        uimm: BitVector<5>,
        rs1: cregidx,
        rd: cregidx,
    },
    C_LDSP {
        uimm: BitVector<6>,
        rd: regidx,
    },
    C_LH {
        uimm1: BitVector<2>,
        rdc: cregidx,
        rsc1: cregidx,
    },
    C_LHU {
        uimm1: BitVector<2>,
        rdc: cregidx,
        rsc1: cregidx,
    },
    C_LI {
        imm: BitVector<6>,
        rd: regidx,
    },
    C_LUI {
        imm: BitVector<6>,
        rd: regidx,
    },
    C_LW {
        uimm: BitVector<5>,
        rs1: cregidx,
        rd: cregidx,
    },
    C_LWSP {
        uimm: BitVector<6>,
        rd: regidx,
    },
    C_MUL {
        rsdc: cregidx,
        rsc2: cregidx,
    },
    C_MV {
        rd: regidx,
        rs2: regidx,
    },
    C_NOP {
        imm: BitVector<6>,
    },
    C_NOT {
        rsdc: cregidx,
    },
    C_NTL {
        op: ntl_type,
    },
    C_OR {
        rsd: cregidx,
        rs2: cregidx,
    },
    C_SB {
        uimm: BitVector<2>,
        rsc1: cregidx,
        rsc2: cregidx,
    },
    C_SD {
        uimm: BitVector<5>,
        rs1: cregidx,
        rs2: cregidx,
    },
    C_SDSP {
        uimm: BitVector<6>,
        rs2: regidx,
    },
    C_SEXT_B {
        rsdc: cregidx,
    },
    C_SEXT_H {
        rsdc: cregidx,
    },
    C_SH {
        uimm1: BitVector<2>,
        rsc1: cregidx,
        rsc2: cregidx,
    },
    C_SLLI {
        shamt: BitVector<6>,
        rsd: regidx,
    },
    C_SRAI {
        shamt: BitVector<6>,
        rsd: cregidx,
    },
    C_SRLI {
        shamt: BitVector<6>,
        rsd: cregidx,
    },
    C_SSPOPCHK,
    C_SSPUSH,
    C_SUB {
        rsd: cregidx,
        rs2: cregidx,
    },
    C_SUBW {
        rsd: cregidx,
        rs2: cregidx,
    },
    C_SW {
        uimm: BitVector<5>,
        rs1: cregidx,
        rs2: cregidx,
    },
    C_SWSP {
        uimm: BitVector<6>,
        rs2: regidx,
    },
    C_XOR {
        rsd: cregidx,
        rs2: cregidx,
    },
    C_ZEXT_B {
        rsdc: cregidx,
    },
    C_ZEXT_H {
        rsdc: cregidx,
    },
    C_ZEXT_W {
        rsdc: cregidx,
    },
    DIV {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
        is_unsigned: bool,
    },
    DIVW {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
        is_unsigned: bool,
    },
    EBREAK,
    ECALL,
    FCVTMOD_W_D {
        rs1: fregidx,
        rd: regidx,
    },
    FCVT_BF16_S {
        rs1: fregidx,
        rm: rounding_mode,
        rd: fregidx,
    },
    FCVT_S_BF16 {
        rs1: fregidx,
        rm: rounding_mode,
        rd: fregidx,
    },
    FENCE {
        fm: BitVector<4>,
        pred: BitVector<4>,
        succ: BitVector<4>,
        rs: regidx,
        rd: regidx,
    },
    FENCEI {
        funct12: BitVector<12>,
        rs1: regidx,
        rd: regidx,
    },
    FENCE_TSO,
    FLEQ_D {
        rs2: fregidx,
        rs1: fregidx,
        rd: regidx,
    },
    FLEQ_H {
        rs2: fregidx,
        rs1: fregidx,
        rd: regidx,
    },
    FLEQ_S {
        rs2: fregidx,
        rs1: fregidx,
        rd: regidx,
    },
    FLI_D {
        constantidx: BitVector<5>,
        rd: fregidx,
    },
    FLI_H {
        constantidx: BitVector<5>,
        rd: fregidx,
    },
    FLI_S {
        constantidx: BitVector<5>,
        rd: fregidx,
    },
    FLTQ_D {
        rs2: fregidx,
        rs1: fregidx,
        rd: regidx,
    },
    FLTQ_H {
        rs2: fregidx,
        rs1: fregidx,
        rd: regidx,
    },
    FLTQ_S {
        rs2: fregidx,
        rs1: fregidx,
        rd: regidx,
    },
    FMAXM_D {
        rs2: fregidx,
        rs1: fregidx,
        rd: fregidx,
    },
    FMAXM_H {
        rs2: fregidx,
        rs1: fregidx,
        rd: fregidx,
    },
    FMAXM_S {
        rs2: fregidx,
        rs1: fregidx,
        rd: fregidx,
    },
    FMINM_D {
        rs2: fregidx,
        rs1: fregidx,
        rd: fregidx,
    },
    FMINM_H {
        rs2: fregidx,
        rs1: fregidx,
        rd: fregidx,
    },
    FMINM_S {
        rs2: fregidx,
        rs1: fregidx,
        rd: fregidx,
    },
    FMVH_X_D {
        rs1: fregidx,
        rd: regidx,
    },
    FMVP_D_X {
        rs2: regidx,
        rs1: regidx,
        rd: fregidx,
    },
    FROUNDNX_D {
        rs1: fregidx,
        rm: rounding_mode,
        rd: fregidx,
    },
    FROUNDNX_H {
        rs1: fregidx,
        rm: rounding_mode,
        rd: fregidx,
    },
    FROUNDNX_S {
        rs1: fregidx,
        rm: rounding_mode,
        rd: fregidx,
    },
    FROUND_D {
        rs1: fregidx,
        rm: rounding_mode,
        rd: fregidx,
    },
    FROUND_H {
        rs1: fregidx,
        rm: rounding_mode,
        rd: fregidx,
    },
    FROUND_S {
        rs1: fregidx,
        rm: rounding_mode,
        rd: fregidx,
    },
    FVFMATYPE {
        funct6: fvfmafunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: fregidx,
        vd: vregidx,
    },
    FVFMTYPE {
        funct6: fvfmfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: fregidx,
        vd: vregidx,
    },
    FVFTYPE {
        funct6: fvffunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: fregidx,
        vd: vregidx,
    },
    FVVMATYPE {
        funct6: fvvmafunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    FVVMTYPE {
        funct6: fvvmfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    FVVTYPE {
        funct6: fvvfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    FWFTYPE {
        funct6: fwffunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: fregidx,
        vd: vregidx,
    },
    FWVFMATYPE {
        funct6: fwvfmafunct6,
        vm: BitVector<1>,
        rs1: fregidx,
        vs2: vregidx,
        vd: vregidx,
    },
    FWVFTYPE {
        funct6: fwvffunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: fregidx,
        vd: vregidx,
    },
    FWVTYPE {
        funct6: fwvfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    FWVVMATYPE {
        funct6: fwvvmafunct6,
        vm: BitVector<1>,
        vs1: vregidx,
        vs2: vregidx,
        vd: vregidx,
    },
    FWVVTYPE {
        funct6: fwvvfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    F_BIN_F_TYPE_D {
        rs2: fregidx,
        rs1: fregidx,
        rd: fregidx,
        op: f_bin_f_op_D,
    },
    F_BIN_F_TYPE_H {
        rs2: fregidx,
        rs1: fregidx,
        rd: fregidx,
        op: f_bin_f_op_H,
    },
    F_BIN_RM_TYPE_D {
        rs2: fregidx,
        rs1: fregidx,
        rm: rounding_mode,
        rd: fregidx,
        op: f_bin_rm_op_D,
    },
    F_BIN_RM_TYPE_H {
        rs2: fregidx,
        rs1: fregidx,
        rm: rounding_mode,
        rd: fregidx,
        op: f_bin_rm_op_H,
    },
    F_BIN_RM_TYPE_S {
        rs2: fregidx,
        rs1: fregidx,
        rm: rounding_mode,
        rd: fregidx,
        op: f_bin_rm_op_S,
    },
    F_BIN_TYPE_F_S {
        rs2: fregidx,
        rs1: fregidx,
        rd: fregidx,
        op: f_bin_op_f_S,
    },
    F_BIN_TYPE_X_S {
        rs2: fregidx,
        rs1: fregidx,
        rd: regidx,
        op: f_bin_op_x_S,
    },
    F_BIN_X_TYPE_D {
        rs2: fregidx,
        rs1: fregidx,
        rd: regidx,
        op: f_bin_x_op_D,
    },
    F_BIN_X_TYPE_H {
        rs2: fregidx,
        rs1: fregidx,
        rd: regidx,
        op: f_bin_x_op_H,
    },
    F_MADD_TYPE_D {
        rs3: fregidx,
        rs2: fregidx,
        rs1: fregidx,
        rm: rounding_mode,
        rd: fregidx,
        op: f_madd_op_D,
    },
    F_MADD_TYPE_H {
        rs3: fregidx,
        rs2: fregidx,
        rs1: fregidx,
        rm: rounding_mode,
        rd: fregidx,
        op: f_madd_op_H,
    },
    F_MADD_TYPE_S {
        rs3: fregidx,
        rs2: fregidx,
        rs1: fregidx,
        rm: rounding_mode,
        rd: fregidx,
        op: f_madd_op_S,
    },
    F_UN_F_TYPE_D {
        rs1: regidx,
        rd: fregidx,
        op: f_un_f_op_D,
    },
    F_UN_F_TYPE_H {
        rs1: regidx,
        rd: fregidx,
        op: f_un_f_op_H,
    },
    F_UN_RM_FF_TYPE_D {
        rs1: fregidx,
        rm: rounding_mode,
        rd: fregidx,
        op: f_un_rm_ff_op_D,
    },
    F_UN_RM_FF_TYPE_H {
        rs1: fregidx,
        rm: rounding_mode,
        rd: fregidx,
        op: f_un_rm_ff_op_H,
    },
    F_UN_RM_FF_TYPE_S {
        rs1: fregidx,
        rm: rounding_mode,
        rd: fregidx,
        _arg3: f_un_rm_ff_op_S,
    },
    F_UN_RM_FX_TYPE_D {
        rs1: fregidx,
        rm: rounding_mode,
        rd: regidx,
        op: f_un_rm_fx_op_D,
    },
    F_UN_RM_FX_TYPE_H {
        rs1: fregidx,
        rm: rounding_mode,
        rd: regidx,
        op: f_un_rm_fx_op_H,
    },
    F_UN_RM_FX_TYPE_S {
        rs1: fregidx,
        rm: rounding_mode,
        rd: regidx,
        op: f_un_rm_fx_op_S,
    },
    F_UN_RM_XF_TYPE_D {
        rs1: regidx,
        rm: rounding_mode,
        rd: fregidx,
        op: f_un_rm_xf_op_D,
    },
    F_UN_RM_XF_TYPE_H {
        rs1: regidx,
        rm: rounding_mode,
        rd: fregidx,
        op: f_un_rm_xf_op_H,
    },
    F_UN_RM_XF_TYPE_S {
        rs1: regidx,
        rm: rounding_mode,
        rd: fregidx,
        op: f_un_rm_xf_op_S,
    },
    F_UN_TYPE_F_S {
        rs1: regidx,
        rd: fregidx,
        op: f_un_op_f_S,
    },
    F_UN_TYPE_X_S {
        rs1: fregidx,
        rd: regidx,
        op: f_un_op_x_S,
    },
    F_UN_X_TYPE_D {
        rs1: fregidx,
        rd: regidx,
        op: f_un_x_op_D,
    },
    F_UN_X_TYPE_H {
        rs1: fregidx,
        rd: regidx,
        op: f_un_x_op_H,
    },
    HFENCE_GVMA {
        rs1: regidx,
        rs2: regidx,
    },
    HFENCE_VVMA {
        rs1: regidx,
        rs2: regidx,
    },
    HINVAL_GVMA {
        rs1: regidx,
        rs2: regidx,
    },
    HINVAL_VVMA {
        rs1: regidx,
        rs2: regidx,
    },
    HLVTYPE {
        width: word_width,
        op: hlvop,
        is_unsigned: bool,
        rs1: regidx,
        rd: regidx,
    },
    HSV {
        width: word_width,
        rs1: regidx,
        rs2: regidx,
    },
    ITYPE {
        imm: BitVector<12>,
        rs1: regidx,
        rd: regidx,
        op: iop,
    },
    JAL {
        imm: BitVector<21>,
        rd: regidx,
    },
    JALR {
        imm: BitVector<12>,
        rs1: regidx,
        rd: regidx,
    },
    LOAD {
        imm: BitVector<12>,
        rs1: regidx,
        rd: regidx,
        is_unsigned: bool,
        width: word_width,
    },
    LOADRES {
        aq: bool,
        rl: bool,
        rs1: regidx,
        width: word_width,
        rd: regidx,
    },
    LOAD_FP {
        imm: BitVector<12>,
        rs1: regidx,
        rd: fregidx,
        width: word_width,
    },
    LPAD {
        lpl: BitVector<20>,
    },
    MASKTYPEI {
        vs2: vregidx,
        simm: BitVector<5>,
        vd: vregidx,
    },
    MASKTYPEV {
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    MASKTYPEX {
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
    MMTYPE {
        funct6: mmfunct6,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    MOVETYPEI {
        vd: vregidx,
        simm: BitVector<5>,
    },
    MOVETYPEV {
        vs1: vregidx,
        vd: vregidx,
    },
    MOVETYPEX {
        rs1: regidx,
        vd: vregidx,
    },
    MRET,
    MUL {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
        mul_op: mul_op,
    },
    MULW {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    MVVCOMPRESS {
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    MVVMATYPE {
        funct6: mvvmafunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    MVVTYPE {
        funct6: mvvfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    MVXMATYPE {
        funct6: mvxmafunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
    MVXTYPE {
        funct6: mvxfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
    NISTYPE {
        funct6: nisfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        uimm: BitVector<5>,
        vd: vregidx,
    },
    NITYPE {
        funct6: nifunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        uimm: BitVector<5>,
        vd: vregidx,
    },
    NTL {
        op: ntl_type,
    },
    NVSTYPE {
        funct6: nvsfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    NVTYPE {
        funct6: nvfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    NXSTYPE {
        funct6: nxsfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
    NXTYPE {
        funct6: nxfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
    ORCB {
        rs1: regidx,
        rd: regidx,
    },
    PAUSE,
    REM {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
        is_unsigned: bool,
    },
    REMW {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
        is_unsigned: bool,
    },
    REV8 {
        rs1: regidx,
        rd: regidx,
    },
    RFVVTYPE {
        funct6: rfvvfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    RFWVVTYPE {
        funct6: rfwvvfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    RIVVTYPE {
        funct6: rivvfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    RMVVTYPE {
        funct6: rmvvfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    RORI {
        shamt: BitVector<6>,
        rs1: regidx,
        rd: regidx,
    },
    RORIW {
        shamt: BitVector<5>,
        rs1: regidx,
        rd: regidx,
    },
    RTYPE {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
        op: rop,
    },
    RTYPEW {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
        op: ropw,
    },
    SFENCE_INVAL_IR,
    SFENCE_VMA {
        rs1: regidx,
        rs2: regidx,
    },
    SFENCE_W_INVAL,
    SHA256SIG0 {
        rs1: regidx,
        rd: regidx,
    },
    SHA256SIG1 {
        rs1: regidx,
        rd: regidx,
    },
    SHA256SUM0 {
        rs1: regidx,
        rd: regidx,
    },
    SHA256SUM1 {
        rs1: regidx,
        rd: regidx,
    },
    SHA512SIG0 {
        rs1: regidx,
        rd: regidx,
    },
    SHA512SIG0H {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    SHA512SIG0L {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    SHA512SIG1 {
        rs1: regidx,
        rd: regidx,
    },
    SHA512SIG1H {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    SHA512SIG1L {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    SHA512SUM0 {
        rs1: regidx,
        rd: regidx,
    },
    SHA512SUM0R {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    SHA512SUM1 {
        rs1: regidx,
        rd: regidx,
    },
    SHA512SUM1R {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    SHIFTIOP {
        shamt: BitVector<6>,
        rs1: regidx,
        rd: regidx,
        op: sop,
    },
    SHIFTIWOP {
        shamt: BitVector<5>,
        rs1: regidx,
        rd: regidx,
        op: sopw,
    },
    SINVAL_VMA {
        rs1: regidx,
        rs2: regidx,
    },
    SLLIUW {
        shamt: BitVector<6>,
        rs1: regidx,
        rd: regidx,
    },
    SM3P0 {
        rs1: regidx,
        rd: regidx,
    },
    SM3P1 {
        rs1: regidx,
        rd: regidx,
    },
    SM4ED {
        bs: BitVector<2>,
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    SM4KS {
        bs: BitVector<2>,
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    SRET,
    SSAMOSWAP {
        aq: bool,
        rl: bool,
        rs2: regidx,
        rs1: regidx,
        width: word_width,
        rd: regidx,
    },
    SSPOPCHK {
        rs1: regidx,
    },
    SSPUSH {
        rs2: regidx,
    },
    SSRDP {
        rd: regidx,
    },
    STORE {
        imm: BitVector<12>,
        rs2: regidx,
        rs1: regidx,
        width: word_width,
    },
    STORECON {
        aq: bool,
        rl: bool,
        rs2: regidx,
        rs1: regidx,
        width: word_width,
        rd: regidx,
    },
    STORE_FP {
        imm: BitVector<12>,
        rs2: fregidx,
        rs1: regidx,
        width: word_width,
    },
    UNZIP {
        rs1: regidx,
        rd: regidx,
    },
    UTYPE {
        imm: BitVector<20>,
        rd: regidx,
        op: uop,
    },
    VAESDF {
        funct6: zvk_vaesdf_funct6,
        vs2: vregidx,
        vd: vregidx,
    },
    VAESDM {
        funct6: zvk_vaesdm_funct6,
        vs2: vregidx,
        vd: vregidx,
    },
    VAESEF {
        funct6: zvk_vaesef_funct6,
        vs2: vregidx,
        vd: vregidx,
    },
    VAESEM {
        funct6: zvk_vaesem_funct6,
        vs2: vregidx,
        vd: vregidx,
    },
    VAESKF1_VI {
        vs2: vregidx,
        rnd: BitVector<5>,
        vd: vregidx,
    },
    VAESKF2_VI {
        vs2: vregidx,
        rnd: BitVector<5>,
        vd: vregidx,
    },
    VAESZ_VS {
        vs2: vregidx,
        vd: vregidx,
    },
    VANDN_VV {
        vm: BitVector<1>,
        vs1: vregidx,
        vs2: vregidx,
        vd: vregidx,
    },
    VANDN_VX {
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
    VBREV8_V {
        vm: BitVector<1>,
        vs2: vregidx,
        vd: vregidx,
    },
    VBREV_V {
        vm: BitVector<1>,
        vs2: vregidx,
        vd: vregidx,
    },
    VCLMULH_VV {
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    VCLMULH_VX {
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
    VCLMUL_VV {
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    VCLMUL_VX {
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
    VCLZ_V {
        vm: BitVector<1>,
        vs2: vregidx,
        vd: vregidx,
    },
    VCPOP_M {
        vm: BitVector<1>,
        vs2: vregidx,
        rd: regidx,
    },
    VCPOP_V {
        vm: BitVector<1>,
        vs2: vregidx,
        vd: vregidx,
    },
    VCTZ_V {
        vm: BitVector<1>,
        vs2: vregidx,
        vd: vregidx,
    },
    VEXTTYPE {
        funct6: vextfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        vd: vregidx,
    },
    VFIRST_M {
        vm: BitVector<1>,
        vs2: vregidx,
        rd: regidx,
    },
    VFMERGE {
        vs2: vregidx,
        rs1: fregidx,
        vd: vregidx,
    },
    VFMV {
        rs1: fregidx,
        vd: vregidx,
    },
    VFMVFS {
        vs2: vregidx,
        rd: fregidx,
    },
    VFMVSF {
        rs1: fregidx,
        vd: vregidx,
    },
    VFNCVTBF16_F_F_W {
        vm: BitVector<1>,
        vs2: vregidx,
        vd: vregidx,
    },
    VFNUNARY0 {
        vm: BitVector<1>,
        vs2: vregidx,
        vfnunary0: vfnunary0,
        vd: vregidx,
    },
    VFUNARY0 {
        vm: BitVector<1>,
        vs2: vregidx,
        vfunary0: vfunary0,
        vd: vregidx,
    },
    VFUNARY1 {
        vm: BitVector<1>,
        vs2: vregidx,
        vfunary1: vfunary1,
        vd: vregidx,
    },
    VFWCVTBF16_F_F_V {
        vm: BitVector<1>,
        vs2: vregidx,
        vd: vregidx,
    },
    VFWMACCBF16_VF {
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: fregidx,
        vd: vregidx,
    },
    VFWMACCBF16_VV {
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    VFWUNARY0 {
        vm: BitVector<1>,
        vs2: vregidx,
        vfwunary0: vfwunary0,
        vd: vregidx,
    },
    VGHSH_VV {
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    VGMUL_VV {
        vs2: vregidx,
        vd: vregidx,
    },
    VICMPTYPE {
        funct6: vicmpfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        simm: BitVector<5>,
        vd: vregidx,
    },
    VID_V {
        vm: BitVector<1>,
        vd: vregidx,
    },
    VIMCTYPE {
        funct6: vimcfunct6,
        vs2: vregidx,
        simm: BitVector<5>,
        vd: vregidx,
    },
    VIMSTYPE {
        funct6: vimsfunct6,
        vs2: vregidx,
        simm: BitVector<5>,
        vd: vregidx,
    },
    VIMTYPE {
        funct6: vimfunct6,
        vs2: vregidx,
        simm: BitVector<5>,
        vd: vregidx,
    },
    VIOTA_M {
        vm: BitVector<1>,
        vs2: vregidx,
        vd: vregidx,
    },
    VISG {
        funct6: visgfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        simm: BitVector<5>,
        vd: vregidx,
    },
    VITYPE {
        funct6: vifunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        simm: BitVector<5>,
        vd: vregidx,
    },
    VLRETYPE {
        nf: nfields_pow2,
        rs1: regidx,
        width: vlewidth,
        vd: vregidx,
    },
    VLSEGFFTYPE {
        nf: nfields,
        vm: BitVector<1>,
        rs1: regidx,
        width: vlewidth,
        vd: vregidx,
    },
    VLSEGTYPE {
        nf: nfields,
        vm: BitVector<1>,
        rs1: regidx,
        width: vlewidth,
        vd: vregidx,
    },
    VLSSEGTYPE {
        nf: nfields,
        vm: BitVector<1>,
        rs2: regidx,
        rs1: regidx,
        width: vlewidth,
        vd: vregidx,
    },
    VLXSEGTYPE {
        nf: nfields,
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: regidx,
        width: vlewidth,
        vd: vregidx,
        mop: indexed_mop,
    },
    VMSBF_M {
        vm: BitVector<1>,
        vs2: vregidx,
        vd: vregidx,
    },
    VMSIF_M {
        vm: BitVector<1>,
        vs2: vregidx,
        vd: vregidx,
    },
    VMSOF_M {
        vm: BitVector<1>,
        vs2: vregidx,
        vd: vregidx,
    },
    VMTYPE {
        rs1: regidx,
        vd_or_vs3: vregidx,
        op: vmlsop,
    },
    VMVRTYPE {
        vs2: vregidx,
        nreg: usize,
        vd: vregidx,
    },
    VMVSX {
        rs1: regidx,
        vd: vregidx,
    },
    VMVXS {
        vs2: vregidx,
        rd: regidx,
    },
    VREV8_V {
        vm: BitVector<1>,
        vs2: vregidx,
        vd: vregidx,
    },
    VROL_VV {
        vm: BitVector<1>,
        vs1: vregidx,
        vs2: vregidx,
        vd: vregidx,
    },
    VROL_VX {
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
    VROR_VI {
        vm: BitVector<1>,
        vs2: vregidx,
        uimm: BitVector<6>,
        vd: vregidx,
    },
    VROR_VV {
        vm: BitVector<1>,
        vs1: vregidx,
        vs2: vregidx,
        vd: vregidx,
    },
    VROR_VX {
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
    VSETIVLI {
        vtr: BitVector<3>,
        ma: BitVector<1>,
        ta: BitVector<1>,
        sew: BitVector<3>,
        lmul: BitVector<3>,
        uimm: BitVector<5>,
        rd: regidx,
    },
    VSETVL {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    VSETVLI {
        vtr: BitVector<3>,
        ma: BitVector<1>,
        ta: BitVector<1>,
        sew: BitVector<3>,
        lmul: BitVector<3>,
        rs1: regidx,
        rd: regidx,
    },
    VSHA2MS_VV {
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    VSM3C_VI {
        vs2: vregidx,
        uimm: BitVector<5>,
        vd: vregidx,
    },
    VSM3ME_VV {
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    VSM4K_VI {
        vs2: vregidx,
        uimm: BitVector<5>,
        vd: vregidx,
    },
    VSRETYPE {
        nf: nfields_pow2,
        rs1: regidx,
        vs3: vregidx,
    },
    VSSEGTYPE {
        nf: nfields,
        vm: BitVector<1>,
        rs1: regidx,
        width: vlewidth,
        vs3: vregidx,
    },
    VSSSEGTYPE {
        nf: nfields,
        vm: BitVector<1>,
        rs2: regidx,
        rs1: regidx,
        width: vlewidth,
        vs3: vregidx,
    },
    VSXSEGTYPE {
        nf: nfields,
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: regidx,
        width: vlewidth,
        vs3: vregidx,
        mop: indexed_mop,
    },
    VVCMPTYPE {
        funct6: vvcmpfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    VVMCTYPE {
        funct6: vvmcfunct6,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    VVMSTYPE {
        funct6: vvmsfunct6,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    VVMTYPE {
        funct6: vvmfunct6,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    VVTYPE {
        funct6: vvfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    VWSLL_VI {
        vm: BitVector<1>,
        vs2: vregidx,
        uimm: BitVector<5>,
        vd: vregidx,
    },
    VWSLL_VV {
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    VWSLL_VX {
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
    VXCMPTYPE {
        funct6: vxcmpfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
    VXMCTYPE {
        funct6: vxmcfunct6,
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
    VXMSTYPE {
        funct6: vxmsfunct6,
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
    VXMTYPE {
        funct6: vxmfunct6,
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
    VXSG {
        funct6: vxsgfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
    VXTYPE {
        funct6: vxfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
    WFI,
    WMVVTYPE {
        funct6: wmvvfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    WMVXTYPE {
        funct6: wmvxfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
    WRS {
        op: wrsop,
    },
    WVTYPE {
        funct6: wvfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    WVVTYPE {
        funct6: wvvfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    WVXTYPE {
        funct6: wvxfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
    WXTYPE {
        funct6: wxfunct6,
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
    XPERM4 {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    XPERM8 {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    ZBA_RTYPE {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
        shamt: shamt_zba,
    },
    ZBA_RTYPEUW {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
        shamt: shamt_zba,
    },
    ZBB_EXTOP {
        rs1: regidx,
        rd: regidx,
        op: extop_zbb,
    },
    ZBB_RTYPE {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
        op: brop_zbb,
    },
    ZBB_RTYPEW {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
        op: bropw_zbb,
    },
    ZBKB_PACKW {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    ZBKB_RTYPE {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
        op: brop_zbkb,
    },
    ZBS_IOP {
        shamt: BitVector<6>,
        rs1: regidx,
        rd: regidx,
        op: biop_zbs,
    },
    ZBS_RTYPE {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
        op: brop_zbs,
    },
    ZCMOP {
        mop: BitVector<3>,
    },
    ZICBOM {
        cbop: cbop_zicbom,
        rs1: regidx,
    },
    ZICBOP {
        cbop: cbop_zicbop,
        rs1: regidx,
        offset11_5: BitVector<12>,
    },
    ZICBOZ {
        rs1: regidx,
    },
    ZICOND_RTYPE {
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
        op: zicondop,
    },
    ZILX_LOAD {
        mode: zilx_mode,
        rs2: regidx,
        rs1: regidx,
        is_unsigned: bool,
        width: word_width,
        rd: regidx,
    },
    ZIMOP_MOP_R {
        mop: BitVector<5>,
        rs1: regidx,
        rd: regidx,
    },
    ZIMOP_MOP_RR {
        mop: BitVector<3>,
        rs2: regidx,
        rs1: regidx,
        rd: regidx,
    },
    ZIP {
        rs1: regidx,
        rd: regidx,
    },
    ZVABD_VV {
        funct6: zvabd_vabd_func6,
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    ZVABD_VX {
        funct6: zvabd_vabd_func6,
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
    ZVKSHA2TYPE {
        funct6: zvk_vsha2_funct6,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    ZVKSM4RTYPE {
        funct6: zvk_vsm4r_funct6,
        vs2: vregidx,
        vd: vregidx,
    },
    ZVWABDA_VV {
        funct6: zvabd_vwabda_func6,
        vm: BitVector<1>,
        vs2: vregidx,
        vs1: vregidx,
        vd: vregidx,
    },
    ZVWABDA_VX {
        funct6: zvabd_vwabda_func6,
        vm: BitVector<1>,
        vs2: vregidx,
        rs1: regidx,
        vd: vregidx,
    },
}
impl Instruction {
    /// Encodes the instruction, as the assembler does.
    ///
    /// The word may differ from the one which was decoded in bits which the
    /// instruction ignores. It fails if the instruction is not valid in `ctx`.
    pub fn encode(&self, ctx: &Context) -> crate::Result<u32> {
        let _ = ctx;
        match self {
            Instruction::ADDIW { imm, rs1, rd } => encode_addiw(*imm, *rs1, *rd, ctx),
            Instruction::AES32DSI { bs, rs2, rs1, rd } => {
                encode_aes32dsi(*bs, *rs2, *rs1, *rd, ctx)
            }
            Instruction::AES32DSMI { bs, rs2, rs1, rd } => {
                encode_aes32dsmi(*bs, *rs2, *rs1, *rd, ctx)
            }
            Instruction::AES32ESI { bs, rs2, rs1, rd } => {
                encode_aes32esi(*bs, *rs2, *rs1, *rd, ctx)
            }
            Instruction::AES32ESMI { bs, rs2, rs1, rd } => {
                encode_aes32esmi(*bs, *rs2, *rs1, *rd, ctx)
            }
            Instruction::AES64DS { rs2, rs1, rd } => encode_aes64ds(*rs2, *rs1, *rd, ctx),
            Instruction::AES64DSM { rs2, rs1, rd } => encode_aes64dsm(*rs2, *rs1, *rd, ctx),
            Instruction::AES64ES { rs2, rs1, rd } => encode_aes64es(*rs2, *rs1, *rd, ctx),
            Instruction::AES64ESM { rs2, rs1, rd } => encode_aes64esm(*rs2, *rs1, *rd, ctx),
            Instruction::AES64IM { rs1, rd } => encode_aes64im(*rs1, *rd, ctx),
            Instruction::AES64KS1I { rnum, rs1, rd } => encode_aes64ks1i(*rnum, *rs1, *rd, ctx),
            Instruction::AES64KS2 { rs2, rs1, rd } => encode_aes64ks2(*rs2, *rs1, *rd, ctx),
            Instruction::AMO {
                op,
                aq,
                rl,
                rs2,
                rs1,
                size,
                rd,
            } => encode_amo(*op, *aq, *rl, *rs2, *rs1, *size, *rd, ctx),
            Instruction::BITYPE { imm, cimm, rs1, op } => {
                encode_bitype(*imm, *cimm, *rs1, *op, ctx)
            }
            Instruction::BREV8 { rs1, rd } => encode_brev8(*rs1, *rd, ctx),
            Instruction::BTYPE { imm, rs2, rs1, op } => encode_btype(*imm, *rs2, *rs1, *op),
            Instruction::CLMUL { rs2, rs1, rd } => encode_clmul(*rs2, *rs1, *rd, ctx),
            Instruction::CLMULH { rs2, rs1, rd } => encode_clmulh(*rs2, *rs1, *rd, ctx),
            Instruction::CLMULR { rs2, rs1, rd } => encode_clmulr(*rs2, *rs1, *rd, ctx),
            Instruction::CLZ { rs1, rd } => encode_clz(*rs1, *rd, ctx),
            Instruction::CLZW { rs1, rd } => encode_clzw(*rs1, *rd, ctx),
            Instruction::CPOP { rs1, rd } => encode_cpop(*rs1, *rd, ctx),
            Instruction::CPOPW { rs1, rd } => encode_cpopw(*rs1, *rd, ctx),
            Instruction::CSRImm { csr, imm, rd, op } => encode_csrimm(*csr, *imm, *rd, *op, ctx),
            Instruction::CSRReg { csr, rs1, rd, op } => encode_csrreg(*csr, *rs1, *rd, *op, ctx),
            Instruction::CTZ { rs1, rd } => encode_ctz(*rs1, *rd, ctx),
            Instruction::CTZW { rs1, rd } => encode_ctzw(*rs1, *rd, ctx),
            Instruction::C_ADD { rsd, rs2 } => encode_c_add(*rsd, *rs2, ctx),
            Instruction::C_ADDI { imm, rsd } => encode_c_addi(*imm, *rsd, ctx),
            Instruction::C_ADDI16SP { nzimm } => encode_c_addi16sp(*nzimm, ctx),
            Instruction::C_ADDI4SPN { rd, nzimm } => encode_c_addi4spn(*rd, *nzimm, ctx),
            Instruction::C_ADDIW { imm, rsd } => encode_c_addiw(*imm, *rsd, ctx),
            Instruction::C_ADDW { rsd, rs2 } => encode_c_addw(*rsd, *rs2, ctx),
            Instruction::C_AND { rsd, rs2 } => encode_c_and(*rsd, *rs2, ctx),
            Instruction::C_ANDI { imm, rsd } => encode_c_andi(*imm, *rsd, ctx),
            Instruction::C_BEQZ { imm, rs } => encode_c_beqz(*imm, *rs, ctx),
            Instruction::C_BNEZ { imm, rs } => encode_c_bnez(*imm, *rs, ctx),
            Instruction::C_EBREAK => encode_c_ebreak(ctx),
            Instruction::C_FLD { uimm, rs1, rd } => encode_c_fld(*uimm, *rs1, *rd, ctx),
            Instruction::C_FLDSP { uimm, rd } => encode_c_fldsp(*uimm, *rd, ctx),
            Instruction::C_FLW { uimm, rs1, rd } => encode_c_flw(*uimm, *rs1, *rd, ctx),
            Instruction::C_FLWSP { uimm, rd } => encode_c_flwsp(*uimm, *rd, ctx),
            Instruction::C_FSD { uimm, rs1, rs2 } => encode_c_fsd(*uimm, *rs1, *rs2, ctx),
            Instruction::C_FSDSP { uimm, rs2 } => encode_c_fsdsp(*uimm, *rs2, ctx),
            Instruction::C_FSW { uimm, rs1, rs2 } => encode_c_fsw(*uimm, *rs1, *rs2, ctx),
            Instruction::C_FSWSP { uimm, rs2 } => encode_c_fswsp(*uimm, *rs2, ctx),
            Instruction::C_J { imm } => encode_c_j(*imm, ctx),
            Instruction::C_JAL { imm } => encode_c_jal(*imm, ctx),
            Instruction::C_JALR { rs1 } => encode_c_jalr(*rs1, ctx),
            Instruction::C_JR { rs1 } => encode_c_jr(*rs1, ctx),
            Instruction::C_LBU { uimm, rdc, rsc1 } => encode_c_lbu(*uimm, *rdc, *rsc1, ctx),
            Instruction::C_LD { uimm, rs1, rd } => encode_c_ld(*uimm, *rs1, *rd, ctx),
            Instruction::C_LDSP { uimm, rd } => encode_c_ldsp(*uimm, *rd, ctx),
            Instruction::C_LH { uimm1, rdc, rsc1 } => encode_c_lh(*uimm1, *rdc, *rsc1, ctx),
            Instruction::C_LHU { uimm1, rdc, rsc1 } => encode_c_lhu(*uimm1, *rdc, *rsc1, ctx),
            Instruction::C_LI { imm, rd } => encode_c_li(*imm, *rd, ctx),
            Instruction::C_LUI { imm, rd } => encode_c_lui(*imm, *rd, ctx),
            Instruction::C_LW { uimm, rs1, rd } => encode_c_lw(*uimm, *rs1, *rd, ctx),
            Instruction::C_LWSP { uimm, rd } => encode_c_lwsp(*uimm, *rd, ctx),
            Instruction::C_MUL { rsdc, rsc2 } => encode_c_mul(*rsdc, *rsc2, ctx),
            Instruction::C_MV { rd, rs2 } => encode_c_mv(*rd, *rs2, ctx),
            Instruction::C_NOP { imm } => encode_c_nop(*imm, ctx),
            Instruction::C_NOT { rsdc } => encode_c_not(*rsdc, ctx),
            Instruction::C_NTL { op } => encode_c_ntl(*op, ctx),
            Instruction::C_OR { rsd, rs2 } => encode_c_or(*rsd, *rs2, ctx),
            Instruction::C_SB { uimm, rsc1, rsc2 } => encode_c_sb(*uimm, *rsc1, *rsc2, ctx),
            Instruction::C_SD { uimm, rs1, rs2 } => encode_c_sd(*uimm, *rs1, *rs2, ctx),
            Instruction::C_SDSP { uimm, rs2 } => encode_c_sdsp(*uimm, *rs2, ctx),
            Instruction::C_SEXT_B { rsdc } => encode_c_sext_b(*rsdc, ctx),
            Instruction::C_SEXT_H { rsdc } => encode_c_sext_h(*rsdc, ctx),
            Instruction::C_SH { uimm1, rsc1, rsc2 } => encode_c_sh(*uimm1, *rsc1, *rsc2, ctx),
            Instruction::C_SLLI { shamt, rsd } => encode_c_slli(*shamt, *rsd, ctx),
            Instruction::C_SRAI { shamt, rsd } => encode_c_srai(*shamt, *rsd, ctx),
            Instruction::C_SRLI { shamt, rsd } => encode_c_srli(*shamt, *rsd, ctx),
            Instruction::C_SSPOPCHK => encode_c_sspopchk(ctx),
            Instruction::C_SSPUSH => encode_c_sspush(ctx),
            Instruction::C_SUB { rsd, rs2 } => encode_c_sub(*rsd, *rs2, ctx),
            Instruction::C_SUBW { rsd, rs2 } => encode_c_subw(*rsd, *rs2, ctx),
            Instruction::C_SW { uimm, rs1, rs2 } => encode_c_sw(*uimm, *rs1, *rs2, ctx),
            Instruction::C_SWSP { uimm, rs2 } => encode_c_swsp(*uimm, *rs2, ctx),
            Instruction::C_XOR { rsd, rs2 } => encode_c_xor(*rsd, *rs2, ctx),
            Instruction::C_ZEXT_B { rsdc } => encode_c_zext_b(*rsdc, ctx),
            Instruction::C_ZEXT_H { rsdc } => encode_c_zext_h(*rsdc, ctx),
            Instruction::C_ZEXT_W { rsdc } => encode_c_zext_w(*rsdc, ctx),
            Instruction::DIV {
                rs2,
                rs1,
                rd,
                is_unsigned,
            } => encode_div(*rs2, *rs1, *rd, *is_unsigned, ctx),
            Instruction::DIVW {
                rs2,
                rs1,
                rd,
                is_unsigned,
            } => encode_divw(*rs2, *rs1, *rd, *is_unsigned, ctx),
            Instruction::EBREAK => encode_ebreak(),
            Instruction::ECALL => encode_ecall(),
            Instruction::FCVTMOD_W_D { rs1, rd } => encode_fcvtmod_w_d(*rs1, *rd, ctx),
            Instruction::FCVT_BF16_S { rs1, rm, rd } => encode_fcvt_bf16_s(*rs1, *rm, *rd, ctx),
            Instruction::FCVT_S_BF16 { rs1, rm, rd } => encode_fcvt_s_bf16(*rs1, *rm, *rd, ctx),
            Instruction::FENCE {
                fm,
                pred,
                succ,
                rs,
                rd,
            } => encode_fence(*fm, *pred, *succ, *rs, *rd),
            Instruction::FENCEI { funct12, rs1, rd } => encode_fencei(*funct12, *rs1, *rd, ctx),
            Instruction::FENCE_TSO => encode_fence_tso(),
            Instruction::FLEQ_D { rs2, rs1, rd } => encode_fleq_d(*rs2, *rs1, *rd, ctx),
            Instruction::FLEQ_H { rs2, rs1, rd } => encode_fleq_h(*rs2, *rs1, *rd, ctx),
            Instruction::FLEQ_S { rs2, rs1, rd } => encode_fleq_s(*rs2, *rs1, *rd, ctx),
            Instruction::FLI_D { constantidx, rd } => encode_fli_d(*constantidx, *rd, ctx),
            Instruction::FLI_H { constantidx, rd } => encode_fli_h(*constantidx, *rd, ctx),
            Instruction::FLI_S { constantidx, rd } => encode_fli_s(*constantidx, *rd, ctx),
            Instruction::FLTQ_D { rs2, rs1, rd } => encode_fltq_d(*rs2, *rs1, *rd, ctx),
            Instruction::FLTQ_H { rs2, rs1, rd } => encode_fltq_h(*rs2, *rs1, *rd, ctx),
            Instruction::FLTQ_S { rs2, rs1, rd } => encode_fltq_s(*rs2, *rs1, *rd, ctx),
            Instruction::FMAXM_D { rs2, rs1, rd } => encode_fmaxm_d(*rs2, *rs1, *rd, ctx),
            Instruction::FMAXM_H { rs2, rs1, rd } => encode_fmaxm_h(*rs2, *rs1, *rd, ctx),
            Instruction::FMAXM_S { rs2, rs1, rd } => encode_fmaxm_s(*rs2, *rs1, *rd, ctx),
            Instruction::FMINM_D { rs2, rs1, rd } => encode_fminm_d(*rs2, *rs1, *rd, ctx),
            Instruction::FMINM_H { rs2, rs1, rd } => encode_fminm_h(*rs2, *rs1, *rd, ctx),
            Instruction::FMINM_S { rs2, rs1, rd } => encode_fminm_s(*rs2, *rs1, *rd, ctx),
            Instruction::FMVH_X_D { rs1, rd } => encode_fmvh_x_d(*rs1, *rd, ctx),
            Instruction::FMVP_D_X { rs2, rs1, rd } => encode_fmvp_d_x(*rs2, *rs1, *rd, ctx),
            Instruction::FROUNDNX_D { rs1, rm, rd } => encode_froundnx_d(*rs1, *rm, *rd, ctx),
            Instruction::FROUNDNX_H { rs1, rm, rd } => encode_froundnx_h(*rs1, *rm, *rd, ctx),
            Instruction::FROUNDNX_S { rs1, rm, rd } => encode_froundnx_s(*rs1, *rm, *rd, ctx),
            Instruction::FROUND_D { rs1, rm, rd } => encode_fround_d(*rs1, *rm, *rd, ctx),
            Instruction::FROUND_H { rs1, rm, rd } => encode_fround_h(*rs1, *rm, *rd, ctx),
            Instruction::FROUND_S { rs1, rm, rd } => encode_fround_s(*rs1, *rm, *rd, ctx),
            Instruction::FVFMATYPE {
                funct6,
                vm,
                vs2,
                rs1,
                vd,
            } => encode_fvfmatype(*funct6, *vm, *vs2, *rs1, *vd, ctx),
            Instruction::FVFMTYPE {
                funct6,
                vm,
                vs2,
                rs1,
                vd,
            } => encode_fvfmtype(*funct6, *vm, *vs2, *rs1, *vd, ctx),
            Instruction::FVFTYPE {
                funct6,
                vm,
                vs2,
                rs1,
                vd,
            } => encode_fvftype(*funct6, *vm, *vs2, *rs1, *vd, ctx),
            Instruction::FVVMATYPE {
                funct6,
                vm,
                vs2,
                vs1,
                vd,
            } => encode_fvvmatype(*funct6, *vm, *vs2, *vs1, *vd, ctx),
            Instruction::FVVMTYPE {
                funct6,
                vm,
                vs2,
                vs1,
                vd,
            } => encode_fvvmtype(*funct6, *vm, *vs2, *vs1, *vd, ctx),
            Instruction::FVVTYPE {
                funct6,
                vm,
                vs2,
                vs1,
                vd,
            } => encode_fvvtype(*funct6, *vm, *vs2, *vs1, *vd, ctx),
            Instruction::FWFTYPE {
                funct6,
                vm,
                vs2,
                rs1,
                vd,
            } => encode_fwftype(*funct6, *vm, *vs2, *rs1, *vd, ctx),
            Instruction::FWVFMATYPE {
                funct6,
                vm,
                rs1,
                vs2,
                vd,
            } => encode_fwvfmatype(*funct6, *vm, *rs1, *vs2, *vd, ctx),
            Instruction::FWVFTYPE {
                funct6,
                vm,
                vs2,
                rs1,
                vd,
            } => encode_fwvftype(*funct6, *vm, *vs2, *rs1, *vd, ctx),
            Instruction::FWVTYPE {
                funct6,
                vm,
                vs2,
                vs1,
                vd,
            } => encode_fwvtype(*funct6, *vm, *vs2, *vs1, *vd, ctx),
            Instruction::FWVVMATYPE {
                funct6,
                vm,
                vs1,
                vs2,
                vd,
            } => encode_fwvvmatype(*funct6, *vm, *vs1, *vs2, *vd, ctx),
            Instruction::FWVVTYPE {
                funct6,
                vm,
                vs2,
                vs1,
                vd,
            } => encode_fwvvtype(*funct6, *vm, *vs2, *vs1, *vd, ctx),
            Instruction::F_BIN_F_TYPE_D { rs2, rs1, rd, op } => {
                encode_f_bin_f_type_d(*rs2, *rs1, *rd, *op, ctx)
            }
            Instruction::F_BIN_F_TYPE_H { rs2, rs1, rd, op } => {
                encode_f_bin_f_type_h(*rs2, *rs1, *rd, *op, ctx)
            }
            Instruction::F_BIN_RM_TYPE_D {
                rs2,
                rs1,
                rm,
                rd,
                op,
            } => encode_f_bin_rm_type_d(*rs2, *rs1, *rm, *rd, *op, ctx),
            Instruction::F_BIN_RM_TYPE_H {
                rs2,
                rs1,
                rm,
                rd,
                op,
            } => encode_f_bin_rm_type_h(*rs2, *rs1, *rm, *rd, *op, ctx),
            Instruction::F_BIN_RM_TYPE_S {
                rs2,
                rs1,
                rm,
                rd,
                op,
            } => encode_f_bin_rm_type_s(*rs2, *rs1, *rm, *rd, *op, ctx),
            Instruction::F_BIN_TYPE_F_S { rs2, rs1, rd, op } => {
                encode_f_bin_type_f_s(*rs2, *rs1, *rd, *op, ctx)
            }
            Instruction::F_BIN_TYPE_X_S { rs2, rs1, rd, op } => {
                encode_f_bin_type_x_s(*rs2, *rs1, *rd, *op, ctx)
            }
            Instruction::F_BIN_X_TYPE_D { rs2, rs1, rd, op } => {
                encode_f_bin_x_type_d(*rs2, *rs1, *rd, *op, ctx)
            }
            Instruction::F_BIN_X_TYPE_H { rs2, rs1, rd, op } => {
                encode_f_bin_x_type_h(*rs2, *rs1, *rd, *op, ctx)
            }
            Instruction::F_MADD_TYPE_D {
                rs3,
                rs2,
                rs1,
                rm,
                rd,
                op,
            } => encode_f_madd_type_d(*rs3, *rs2, *rs1, *rm, *rd, *op, ctx),
            Instruction::F_MADD_TYPE_H {
                rs3,
                rs2,
                rs1,
                rm,
                rd,
                op,
            } => encode_f_madd_type_h(*rs3, *rs2, *rs1, *rm, *rd, *op, ctx),
            Instruction::F_MADD_TYPE_S {
                rs3,
                rs2,
                rs1,
                rm,
                rd,
                op,
            } => encode_f_madd_type_s(*rs3, *rs2, *rs1, *rm, *rd, *op, ctx),
            Instruction::F_UN_F_TYPE_D { rs1, rd, op } => encode_f_un_f_type_d(*rs1, *rd, *op, ctx),
            Instruction::F_UN_F_TYPE_H { rs1, rd, op } => encode_f_un_f_type_h(*rs1, *rd, *op, ctx),
            Instruction::F_UN_RM_FF_TYPE_D { rs1, rm, rd, op } => {
                encode_f_un_rm_ff_type_d(*rs1, *rm, *rd, *op, ctx)
            }
            Instruction::F_UN_RM_FF_TYPE_H { rs1, rm, rd, op } => {
                encode_f_un_rm_ff_type_h(*rs1, *rm, *rd, *op, ctx)
            }
            Instruction::F_UN_RM_FF_TYPE_S { rs1, rm, rd, _arg3 } => {
                encode_f_un_rm_ff_type_s(*rs1, *rm, *rd, *_arg3, ctx)
            }
            Instruction::F_UN_RM_FX_TYPE_D { rs1, rm, rd, op } => {
                encode_f_un_rm_fx_type_d(*rs1, *rm, *rd, *op, ctx)
            }
            Instruction::F_UN_RM_FX_TYPE_H { rs1, rm, rd, op } => {
                encode_f_un_rm_fx_type_h(*rs1, *rm, *rd, *op, ctx)
            }
            Instruction::F_UN_RM_FX_TYPE_S { rs1, rm, rd, op } => {
                encode_f_un_rm_fx_type_s(*rs1, *rm, *rd, *op, ctx)
            }
            Instruction::F_UN_RM_XF_TYPE_D { rs1, rm, rd, op } => {
                encode_f_un_rm_xf_type_d(*rs1, *rm, *rd, *op, ctx)
            }
            Instruction::F_UN_RM_XF_TYPE_H { rs1, rm, rd, op } => {
                encode_f_un_rm_xf_type_h(*rs1, *rm, *rd, *op, ctx)
            }
            Instruction::F_UN_RM_XF_TYPE_S { rs1, rm, rd, op } => {
                encode_f_un_rm_xf_type_s(*rs1, *rm, *rd, *op, ctx)
            }
            Instruction::F_UN_TYPE_F_S { rs1, rd, op } => encode_f_un_type_f_s(*rs1, *rd, *op, ctx),
            Instruction::F_UN_TYPE_X_S { rs1, rd, op } => encode_f_un_type_x_s(*rs1, *rd, *op, ctx),
            Instruction::F_UN_X_TYPE_D { rs1, rd, op } => encode_f_un_x_type_d(*rs1, *rd, *op, ctx),
            Instruction::F_UN_X_TYPE_H { rs1, rd, op } => encode_f_un_x_type_h(*rs1, *rd, *op, ctx),
            Instruction::HFENCE_GVMA { rs1, rs2 } => encode_hfence_gvma(*rs1, *rs2, ctx),
            Instruction::HFENCE_VVMA { rs1, rs2 } => encode_hfence_vvma(*rs1, *rs2, ctx),
            Instruction::HINVAL_GVMA { rs1, rs2 } => encode_hinval_gvma(*rs1, *rs2, ctx),
            Instruction::HINVAL_VVMA { rs1, rs2 } => encode_hinval_vvma(*rs1, *rs2, ctx),
            Instruction::HLVTYPE {
                width,
                op,
                is_unsigned,
                rs1,
                rd,
            } => encode_hlvtype(*width, *op, *is_unsigned, *rs1, *rd, ctx),
            Instruction::HSV { width, rs1, rs2 } => encode_hsv(*width, *rs1, *rs2, ctx),
            Instruction::ITYPE { imm, rs1, rd, op } => encode_itype(*imm, *rs1, *rd, *op),
            Instruction::JAL { imm, rd } => encode_jal(*imm, *rd),
            Instruction::JALR { imm, rs1, rd } => encode_jalr(*imm, *rs1, *rd),
            Instruction::LOAD {
                imm,
                rs1,
                rd,
                is_unsigned,
                width,
            } => encode_load(*imm, *rs1, *rd, *is_unsigned, *width, ctx),
            Instruction::LOADRES {
                aq,
                rl,
                rs1,
                width,
                rd,
            } => encode_loadres(*aq, *rl, *rs1, *width, *rd, ctx),
            Instruction::LOAD_FP {
                imm,
                rs1,
                rd,
                width,
            } => encode_load_fp(*imm, *rs1, *rd, *width, ctx),
            Instruction::LPAD { lpl } => encode_lpad(*lpl, ctx),
            Instruction::MASKTYPEI { vs2, simm, vd } => encode_masktypei(*vs2, *simm, *vd, ctx),
            Instruction::MASKTYPEV { vs2, vs1, vd } => encode_masktypev(*vs2, *vs1, *vd, ctx),
            Instruction::MASKTYPEX { vs2, rs1, vd } => encode_masktypex(*vs2, *rs1, *vd, ctx),
            Instruction::MMTYPE {
                funct6,
                vs2,
                vs1,
                vd,
            } => encode_mmtype(*funct6, *vs2, *vs1, *vd, ctx),
            Instruction::MOVETYPEI { vd, simm } => encode_movetypei(*vd, *simm, ctx),
            Instruction::MOVETYPEV { vs1, vd } => encode_movetypev(*vs1, *vd, ctx),
            Instruction::MOVETYPEX { rs1, vd } => encode_movetypex(*rs1, *vd, ctx),
            Instruction::MRET => encode_mret(),
            Instruction::MUL {
                rs2,
                rs1,
                rd,
                mul_op,
            } => encode_mul(*rs2, *rs1, *rd, *mul_op, ctx),
            Instruction::MULW { rs2, rs1, rd } => encode_mulw(*rs2, *rs1, *rd, ctx),
            Instruction::MVVCOMPRESS { vs2, vs1, vd } => encode_mvvcompress(*vs2, *vs1, *vd, ctx),
            Instruction::MVVMATYPE {
                funct6,
                vm,
                vs2,
                vs1,
                vd,
            } => encode_mvvmatype(*funct6, *vm, *vs2, *vs1, *vd, ctx),
            Instruction::MVVTYPE {
                funct6,
                vm,
                vs2,
                vs1,
                vd,
            } => encode_mvvtype(*funct6, *vm, *vs2, *vs1, *vd, ctx),
            Instruction::MVXMATYPE {
                funct6,
                vm,
                vs2,
                rs1,
                vd,
            } => encode_mvxmatype(*funct6, *vm, *vs2, *rs1, *vd, ctx),
            Instruction::MVXTYPE {
                funct6,
                vm,
                vs2,
                rs1,
                vd,
            } => encode_mvxtype(*funct6, *vm, *vs2, *rs1, *vd, ctx),
            Instruction::NISTYPE {
                funct6,
                vm,
                vs2,
                uimm,
                vd,
            } => encode_nistype(*funct6, *vm, *vs2, *uimm, *vd, ctx),
            Instruction::NITYPE {
                funct6,
                vm,
                vs2,
                uimm,
                vd,
            } => encode_nitype(*funct6, *vm, *vs2, *uimm, *vd, ctx),
            Instruction::NTL { op } => encode_ntl(*op, ctx),
            Instruction::NVSTYPE {
                funct6,
                vm,
                vs2,
                vs1,
                vd,
            } => encode_nvstype(*funct6, *vm, *vs2, *vs1, *vd, ctx),
            Instruction::NVTYPE {
                funct6,
                vm,
                vs2,
                vs1,
                vd,
            } => encode_nvtype(*funct6, *vm, *vs2, *vs1, *vd, ctx),
            Instruction::NXSTYPE {
                funct6,
                vm,
                vs2,
                rs1,
                vd,
            } => encode_nxstype(*funct6, *vm, *vs2, *rs1, *vd, ctx),
            Instruction::NXTYPE {
                funct6,
                vm,
                vs2,
                rs1,
                vd,
            } => encode_nxtype(*funct6, *vm, *vs2, *rs1, *vd, ctx),
            Instruction::ORCB { rs1, rd } => encode_orcb(*rs1, *rd, ctx),
            Instruction::PAUSE => encode_pause(ctx),
            Instruction::REM {
                rs2,
                rs1,
                rd,
                is_unsigned,
            } => encode_rem(*rs2, *rs1, *rd, *is_unsigned, ctx),
            Instruction::REMW {
                rs2,
                rs1,
                rd,
                is_unsigned,
            } => encode_remw(*rs2, *rs1, *rd, *is_unsigned, ctx),
            Instruction::REV8 { rs1, rd } => encode_rev8(*rs1, *rd, ctx),
            Instruction::RFVVTYPE {
                funct6,
                vm,
                vs2,
                vs1,
                vd,
            } => encode_rfvvtype(*funct6, *vm, *vs2, *vs1, *vd, ctx),
            Instruction::RFWVVTYPE {
                funct6,
                vm,
                vs2,
                vs1,
                vd,
            } => encode_rfwvvtype(*funct6, *vm, *vs2, *vs1, *vd, ctx),
            Instruction::RIVVTYPE {
                funct6,
                vm,
                vs2,
                vs1,
                vd,
            } => encode_rivvtype(*funct6, *vm, *vs2, *vs1, *vd, ctx),
            Instruction::RMVVTYPE {
                funct6,
                vm,
                vs2,
                vs1,
                vd,
            } => encode_rmvvtype(*funct6, *vm, *vs2, *vs1, *vd, ctx),
            Instruction::RORI { shamt, rs1, rd } => encode_rori(*shamt, *rs1, *rd, ctx),
            Instruction::RORIW { shamt, rs1, rd } => encode_roriw(*shamt, *rs1, *rd, ctx),
            Instruction::RTYPE { rs2, rs1, rd, op } => encode_rtype(*rs2, *rs1, *rd, *op),
            Instruction::RTYPEW { rs2, rs1, rd, op } => encode_rtypew(*rs2, *rs1, *rd, *op, ctx),
            Instruction::SFENCE_INVAL_IR => encode_sfence_inval_ir(ctx),
            Instruction::SFENCE_VMA { rs1, rs2 } => encode_sfence_vma(*rs1, *rs2, ctx),
            Instruction::SFENCE_W_INVAL => encode_sfence_w_inval(ctx),
            Instruction::SHA256SIG0 { rs1, rd } => encode_sha256sig0(*rs1, *rd, ctx),
            Instruction::SHA256SIG1 { rs1, rd } => encode_sha256sig1(*rs1, *rd, ctx),
            Instruction::SHA256SUM0 { rs1, rd } => encode_sha256sum0(*rs1, *rd, ctx),
            Instruction::SHA256SUM1 { rs1, rd } => encode_sha256sum1(*rs1, *rd, ctx),
            Instruction::SHA512SIG0 { rs1, rd } => encode_sha512sig0(*rs1, *rd, ctx),
            Instruction::SHA512SIG0H { rs2, rs1, rd } => encode_sha512sig0h(*rs2, *rs1, *rd, ctx),
            Instruction::SHA512SIG0L { rs2, rs1, rd } => encode_sha512sig0l(*rs2, *rs1, *rd, ctx),
            Instruction::SHA512SIG1 { rs1, rd } => encode_sha512sig1(*rs1, *rd, ctx),
            Instruction::SHA512SIG1H { rs2, rs1, rd } => encode_sha512sig1h(*rs2, *rs1, *rd, ctx),
            Instruction::SHA512SIG1L { rs2, rs1, rd } => encode_sha512sig1l(*rs2, *rs1, *rd, ctx),
            Instruction::SHA512SUM0 { rs1, rd } => encode_sha512sum0(*rs1, *rd, ctx),
            Instruction::SHA512SUM0R { rs2, rs1, rd } => encode_sha512sum0r(*rs2, *rs1, *rd, ctx),
            Instruction::SHA512SUM1 { rs1, rd } => encode_sha512sum1(*rs1, *rd, ctx),
            Instruction::SHA512SUM1R { rs2, rs1, rd } => encode_sha512sum1r(*rs2, *rs1, *rd, ctx),
            Instruction::SHIFTIOP { shamt, rs1, rd, op } => {
                encode_shiftiop(*shamt, *rs1, *rd, *op, ctx)
            }
            Instruction::SHIFTIWOP { shamt, rs1, rd, op } => {
                encode_shiftiwop(*shamt, *rs1, *rd, *op, ctx)
            }
            Instruction::SINVAL_VMA { rs1, rs2 } => encode_sinval_vma(*rs1, *rs2, ctx),
            Instruction::SLLIUW { shamt, rs1, rd } => encode_slliuw(*shamt, *rs1, *rd, ctx),
            Instruction::SM3P0 { rs1, rd } => encode_sm3p0(*rs1, *rd, ctx),
            Instruction::SM3P1 { rs1, rd } => encode_sm3p1(*rs1, *rd, ctx),
            Instruction::SM4ED { bs, rs2, rs1, rd } => encode_sm4ed(*bs, *rs2, *rs1, *rd, ctx),
            Instruction::SM4KS { bs, rs2, rs1, rd } => encode_sm4ks(*bs, *rs2, *rs1, *rd, ctx),
            Instruction::SRET => encode_sret(),
            Instruction::SSAMOSWAP {
                aq,
                rl,
                rs2,
                rs1,
                width,
                rd,
            } => encode_ssamoswap(*aq, *rl, *rs2, *rs1, *width, *rd, ctx),
            Instruction::SSPOPCHK { rs1 } => encode_sspopchk(*rs1, ctx),
            Instruction::SSPUSH { rs2 } => encode_sspush(*rs2, ctx),
            Instruction::SSRDP { rd } => encode_ssrdp(*rd, ctx),
            Instruction::STORE {
                imm,
                rs2,
                rs1,
                width,
            } => encode_store(*imm, *rs2, *rs1, *width, ctx),
            Instruction::STORECON {
                aq,
                rl,
                rs2,
                rs1,
                width,
                rd,
            } => encode_storecon(*aq, *rl, *rs2, *rs1, *width, *rd, ctx),
            Instruction::STORE_FP {
                imm,
                rs2,
                rs1,
                width,
            } => encode_store_fp(*imm, *rs2, *rs1, *width, ctx),
            Instruction::UNZIP { rs1, rd } => encode_unzip(*rs1, *rd, ctx),
            Instruction::UTYPE { imm, rd, op } => encode_utype(*imm, *rd, *op),
            Instruction::VAESDF { funct6, vs2, vd } => encode_vaesdf(*funct6, *vs2, *vd, ctx),
            Instruction::VAESDM { funct6, vs2, vd } => encode_vaesdm(*funct6, *vs2, *vd, ctx),
            Instruction::VAESEF { funct6, vs2, vd } => encode_vaesef(*funct6, *vs2, *vd, ctx),
            Instruction::VAESEM { funct6, vs2, vd } => encode_vaesem(*funct6, *vs2, *vd, ctx),
            Instruction::VAESKF1_VI { vs2, rnd, vd } => encode_vaeskf1_vi(*vs2, *rnd, *vd, ctx),
            Instruction::VAESKF2_VI { vs2, rnd, vd } => encode_vaeskf2_vi(*vs2, *rnd, *vd, ctx),
            Instruction::VAESZ_VS { vs2, vd } => encode_vaesz_vs(*vs2, *vd, ctx),
            Instruction::VANDN_VV { vm, vs1, vs2, vd } => {
                encode_vandn_vv(*vm, *vs1, *vs2, *vd, ctx)
            }
            Instruction::VANDN_VX { vm, vs2, rs1, vd } => {
                encode_vandn_vx(*vm, *vs2, *rs1, *vd, ctx)
            }
            Instruction::VBREV8_V { vm, vs2, vd } => encode_vbrev8_v(*vm, *vs2, *vd, ctx),
            Instruction::VBREV_V { vm, vs2, vd } => encode_vbrev_v(*vm, *vs2, *vd, ctx),
            Instruction::VCLMULH_VV { vm, vs2, vs1, vd } => {
                encode_vclmulh_vv(*vm, *vs2, *vs1, *vd, ctx)
            }
            Instruction::VCLMULH_VX { vm, vs2, rs1, vd } => {
                encode_vclmulh_vx(*vm, *vs2, *rs1, *vd, ctx)
            }
            Instruction::VCLMUL_VV { vm, vs2, vs1, vd } => {
                encode_vclmul_vv(*vm, *vs2, *vs1, *vd, ctx)
            }
            Instruction::VCLMUL_VX { vm, vs2, rs1, vd } => {
                encode_vclmul_vx(*vm, *vs2, *rs1, *vd, ctx)
            }
            Instruction::VCLZ_V { vm, vs2, vd } => encode_vclz_v(*vm, *vs2, *vd, ctx),
            Instruction::VCPOP_M { vm, vs2, rd } => encode_vcpop_m(*vm, *vs2, *rd, ctx),
            Instruction::VCPOP_V { vm, vs2, vd } => encode_vcpop_v(*vm, *vs2, *vd, ctx),
            Instruction::VCTZ_V { vm, vs2, vd } => encode_vctz_v(*vm, *vs2, *vd, ctx),
            Instruction::VEXTTYPE {
                funct6,
                vm,
                vs2,
                vd,
            } => encode_vexttype(*funct6, *vm, *vs2, *vd, ctx),
            Instruction::VFIRST_M { vm, vs2, rd } => encode_vfirst_m(*vm, *vs2, *rd, ctx),
            Instruction::VFMERGE { vs2, rs1, vd } => encode_vfmerge(*vs2, *rs1, *vd, ctx),
            Instruction::VFMV { rs1, vd } => encode_vfmv(*rs1, *vd, ctx),
            Instruction::VFMVFS { vs2, rd } => encode_vfmvfs(*vs2, *rd, ctx),
            Instruction::VFMVSF { rs1, vd } => encode_vfmvsf(*rs1, *vd, ctx),
            Instruction::VFNCVTBF16_F_F_W { vm, vs2, vd } => {
                encode_vfncvtbf16_f_f_w(*vm, *vs2, *vd, ctx)
            }
            Instruction::VFNUNARY0 {
                vm,
                vs2,
                vfnunary0,
                vd,
            } => encode_vfnunary0(*vm, *vs2, *vfnunary0, *vd, ctx),
            Instruction::VFUNARY0 {
                vm,
                vs2,
                vfunary0,
                vd,
            } => encode_vfunary0(*vm, *vs2, *vfunary0, *vd, ctx),
            Instruction::VFUNARY1 {
                vm,
                vs2,
                vfunary1,
                vd,
            } => encode_vfunary1(*vm, *vs2, *vfunary1, *vd, ctx),
            Instruction::VFWCVTBF16_F_F_V { vm, vs2, vd } => {
                encode_vfwcvtbf16_f_f_v(*vm, *vs2, *vd, ctx)
            }
            Instruction::VFWMACCBF16_VF { vm, vs2, rs1, vd } => {
                encode_vfwmaccbf16_vf(*vm, *vs2, *rs1, *vd, ctx)
            }
            Instruction::VFWMACCBF16_VV { vm, vs2, vs1, vd } => {
                encode_vfwmaccbf16_vv(*vm, *vs2, *vs1, *vd, ctx)
            }
            Instruction::VFWUNARY0 {
                vm,
                vs2,
                vfwunary0,
                vd,
            } => encode_vfwunary0(*vm, *vs2, *vfwunary0, *vd, ctx),
            Instruction::VGHSH_VV { vs2, vs1, vd } => encode_vghsh_vv(*vs2, *vs1, *vd, ctx),
            Instruction::VGMUL_VV { vs2, vd } => encode_vgmul_vv(*vs2, *vd, ctx),
            Instruction::VICMPTYPE {
                funct6,
                vm,
                vs2,
                simm,
                vd,
            } => encode_vicmptype(*funct6, *vm, *vs2, *simm, *vd, ctx),
            Instruction::VID_V { vm, vd } => encode_vid_v(*vm, *vd, ctx),
            Instruction::VIMCTYPE {
                funct6,
                vs2,
                simm,
                vd,
            } => encode_vimctype(*funct6, *vs2, *simm, *vd, ctx),
            Instruction::VIMSTYPE {
                funct6,
                vs2,
                simm,
                vd,
            } => encode_vimstype(*funct6, *vs2, *simm, *vd, ctx),
            Instruction::VIMTYPE {
                funct6,
                vs2,
                simm,
                vd,
            } => encode_vimtype(*funct6, *vs2, *simm, *vd, ctx),
            Instruction::VIOTA_M { vm, vs2, vd } => encode_viota_m(*vm, *vs2, *vd, ctx),
            Instruction::VISG {
                funct6,
                vm,
                vs2,
                simm,
                vd,
            } => encode_visg(*funct6, *vm, *vs2, *simm, *vd, ctx),
            Instruction::VITYPE {
                funct6,
                vm,
                vs2,
                simm,
                vd,
            } => encode_vitype(*funct6, *vm, *vs2, *simm, *vd, ctx),
            Instruction::VLRETYPE { nf, rs1, width, vd } => {
                encode_vlretype(*nf, *rs1, *width, *vd, ctx)
            }
            Instruction::VLSEGFFTYPE {
                nf,
                vm,
                rs1,
                width,
                vd,
            } => encode_vlsegfftype(*nf, *vm, *rs1, *width, *vd, ctx),
            Instruction::VLSEGTYPE {
                nf,
                vm,
                rs1,
                width,
                vd,
            } => encode_vlsegtype(*nf, *vm, *rs1, *width, *vd, ctx),
            Instruction::VLSSEGTYPE {
                nf,
                vm,
                rs2,
                rs1,
                width,
                vd,
            } => encode_vlssegtype(*nf, *vm, *rs2, *rs1, *width, *vd, ctx),
            Instruction::VLXSEGTYPE {
                nf,
                vm,
                vs2,
                rs1,
                width,
                vd,
                mop,
            } => encode_vlxsegtype(*nf, *vm, *vs2, *rs1, *width, *vd, *mop, ctx),
            Instruction::VMSBF_M { vm, vs2, vd } => encode_vmsbf_m(*vm, *vs2, *vd, ctx),
            Instruction::VMSIF_M { vm, vs2, vd } => encode_vmsif_m(*vm, *vs2, *vd, ctx),
            Instruction::VMSOF_M { vm, vs2, vd } => encode_vmsof_m(*vm, *vs2, *vd, ctx),
            Instruction::VMTYPE { rs1, vd_or_vs3, op } => encode_vmtype(*rs1, *vd_or_vs3, *op, ctx),
            Instruction::VMVRTYPE { vs2, nreg, vd } => encode_vmvrtype(*vs2, *nreg, *vd, ctx),
            Instruction::VMVSX { rs1, vd } => encode_vmvsx(*rs1, *vd, ctx),
            Instruction::VMVXS { vs2, rd } => encode_vmvxs(*vs2, *rd, ctx),
            Instruction::VREV8_V { vm, vs2, vd } => encode_vrev8_v(*vm, *vs2, *vd, ctx),
            Instruction::VROL_VV { vm, vs1, vs2, vd } => encode_vrol_vv(*vm, *vs1, *vs2, *vd, ctx),
            Instruction::VROL_VX { vm, vs2, rs1, vd } => encode_vrol_vx(*vm, *vs2, *rs1, *vd, ctx),
            Instruction::VROR_VI { vm, vs2, uimm, vd } => {
                encode_vror_vi(*vm, *vs2, *uimm, *vd, ctx)
            }
            Instruction::VROR_VV { vm, vs1, vs2, vd } => encode_vror_vv(*vm, *vs1, *vs2, *vd, ctx),
            Instruction::VROR_VX { vm, vs2, rs1, vd } => encode_vror_vx(*vm, *vs2, *rs1, *vd, ctx),
            Instruction::VSETIVLI {
                vtr,
                ma,
                ta,
                sew,
                lmul,
                uimm,
                rd,
            } => encode_vsetivli(*vtr, *ma, *ta, *sew, *lmul, *uimm, *rd, ctx),
            Instruction::VSETVL { rs2, rs1, rd } => encode_vsetvl(*rs2, *rs1, *rd, ctx),
            Instruction::VSETVLI {
                vtr,
                ma,
                ta,
                sew,
                lmul,
                rs1,
                rd,
            } => encode_vsetvli(*vtr, *ma, *ta, *sew, *lmul, *rs1, *rd, ctx),
            Instruction::VSHA2MS_VV { vs2, vs1, vd } => encode_vsha2ms_vv(*vs2, *vs1, *vd, ctx),
            Instruction::VSM3C_VI { vs2, uimm, vd } => encode_vsm3c_vi(*vs2, *uimm, *vd, ctx),
            Instruction::VSM3ME_VV { vs2, vs1, vd } => encode_vsm3me_vv(*vs2, *vs1, *vd, ctx),
            Instruction::VSM4K_VI { vs2, uimm, vd } => encode_vsm4k_vi(*vs2, *uimm, *vd, ctx),
            Instruction::VSRETYPE { nf, rs1, vs3 } => encode_vsretype(*nf, *rs1, *vs3, ctx),
            Instruction::VSSEGTYPE {
                nf,
                vm,
                rs1,
                width,
                vs3,
            } => encode_vssegtype(*nf, *vm, *rs1, *width, *vs3, ctx),
            Instruction::VSSSEGTYPE {
                nf,
                vm,
                rs2,
                rs1,
                width,
                vs3,
            } => encode_vsssegtype(*nf, *vm, *rs2, *rs1, *width, *vs3, ctx),
            Instruction::VSXSEGTYPE {
                nf,
                vm,
                vs2,
                rs1,
                width,
                vs3,
                mop,
            } => encode_vsxsegtype(*nf, *vm, *vs2, *rs1, *width, *vs3, *mop, ctx),
            Instruction::VVCMPTYPE {
                funct6,
                vm,
                vs2,
                vs1,
                vd,
            } => encode_vvcmptype(*funct6, *vm, *vs2, *vs1, *vd, ctx),
            Instruction::VVMCTYPE {
                funct6,
                vs2,
                vs1,
                vd,
            } => encode_vvmctype(*funct6, *vs2, *vs1, *vd, ctx),
            Instruction::VVMSTYPE {
                funct6,
                vs2,
                vs1,
                vd,
            } => encode_vvmstype(*funct6, *vs2, *vs1, *vd, ctx),
            Instruction::VVMTYPE {
                funct6,
                vs2,
                vs1,
                vd,
            } => encode_vvmtype(*funct6, *vs2, *vs1, *vd, ctx),
            Instruction::VVTYPE {
                funct6,
                vm,
                vs2,
                vs1,
                vd,
            } => encode_vvtype(*funct6, *vm, *vs2, *vs1, *vd, ctx),
            Instruction::VWSLL_VI { vm, vs2, uimm, vd } => {
                encode_vwsll_vi(*vm, *vs2, *uimm, *vd, ctx)
            }
            Instruction::VWSLL_VV { vm, vs2, vs1, vd } => {
                encode_vwsll_vv(*vm, *vs2, *vs1, *vd, ctx)
            }
            Instruction::VWSLL_VX { vm, vs2, rs1, vd } => {
                encode_vwsll_vx(*vm, *vs2, *rs1, *vd, ctx)
            }
            Instruction::VXCMPTYPE {
                funct6,
                vm,
                vs2,
                rs1,
                vd,
            } => encode_vxcmptype(*funct6, *vm, *vs2, *rs1, *vd, ctx),
            Instruction::VXMCTYPE {
                funct6,
                vs2,
                rs1,
                vd,
            } => encode_vxmctype(*funct6, *vs2, *rs1, *vd, ctx),
            Instruction::VXMSTYPE {
                funct6,
                vs2,
                rs1,
                vd,
            } => encode_vxmstype(*funct6, *vs2, *rs1, *vd, ctx),
            Instruction::VXMTYPE {
                funct6,
                vs2,
                rs1,
                vd,
            } => encode_vxmtype(*funct6, *vs2, *rs1, *vd, ctx),
            Instruction::VXSG {
                funct6,
                vm,
                vs2,
                rs1,
                vd,
            } => encode_vxsg(*funct6, *vm, *vs2, *rs1, *vd, ctx),
            Instruction::VXTYPE {
                funct6,
                vm,
                vs2,
                rs1,
                vd,
            } => encode_vxtype(*funct6, *vm, *vs2, *rs1, *vd, ctx),
            Instruction::WFI => encode_wfi(),
            Instruction::WMVVTYPE {
                funct6,
                vm,
                vs2,
                vs1,
                vd,
            } => encode_wmvvtype(*funct6, *vm, *vs2, *vs1, *vd, ctx),
            Instruction::WMVXTYPE {
                funct6,
                vm,
                vs2,
                rs1,
                vd,
            } => encode_wmvxtype(*funct6, *vm, *vs2, *rs1, *vd, ctx),
            Instruction::WRS { op } => encode_wrs(*op, ctx),
            Instruction::WVTYPE {
                funct6,
                vm,
                vs2,
                vs1,
                vd,
            } => encode_wvtype(*funct6, *vm, *vs2, *vs1, *vd, ctx),
            Instruction::WVVTYPE {
                funct6,
                vm,
                vs2,
                vs1,
                vd,
            } => encode_wvvtype(*funct6, *vm, *vs2, *vs1, *vd, ctx),
            Instruction::WVXTYPE {
                funct6,
                vm,
                vs2,
                rs1,
                vd,
            } => encode_wvxtype(*funct6, *vm, *vs2, *rs1, *vd, ctx),
            Instruction::WXTYPE {
                funct6,
                vm,
                vs2,
                rs1,
                vd,
            } => encode_wxtype(*funct6, *vm, *vs2, *rs1, *vd, ctx),
            Instruction::XPERM4 { rs2, rs1, rd } => encode_xperm4(*rs2, *rs1, *rd, ctx),
            Instruction::XPERM8 { rs2, rs1, rd } => encode_xperm8(*rs2, *rs1, *rd, ctx),
            Instruction::ZBA_RTYPE {
                rs2,
                rs1,
                rd,
                shamt,
            } => encode_zba_rtype(*rs2, *rs1, *rd, *shamt, ctx),
            Instruction::ZBA_RTYPEUW {
                rs2,
                rs1,
                rd,
                shamt,
            } => encode_zba_rtypeuw(*rs2, *rs1, *rd, *shamt, ctx),
            Instruction::ZBB_EXTOP { rs1, rd, op } => encode_zbb_extop(*rs1, *rd, *op, ctx),
            Instruction::ZBB_RTYPE { rs2, rs1, rd, op } => {
                encode_zbb_rtype(*rs2, *rs1, *rd, *op, ctx)
            }
            Instruction::ZBB_RTYPEW { rs2, rs1, rd, op } => {
                encode_zbb_rtypew(*rs2, *rs1, *rd, *op, ctx)
            }
            Instruction::ZBKB_PACKW { rs2, rs1, rd } => encode_zbkb_packw(*rs2, *rs1, *rd, ctx),
            Instruction::ZBKB_RTYPE { rs2, rs1, rd, op } => {
                encode_zbkb_rtype(*rs2, *rs1, *rd, *op, ctx)
            }
            Instruction::ZBS_IOP { shamt, rs1, rd, op } => {
                encode_zbs_iop(*shamt, *rs1, *rd, *op, ctx)
            }
            Instruction::ZBS_RTYPE { rs2, rs1, rd, op } => {
                encode_zbs_rtype(*rs2, *rs1, *rd, *op, ctx)
            }
            Instruction::ZCMOP { mop } => encode_zcmop(*mop, ctx),
            Instruction::ZICBOM { cbop, rs1 } => encode_zicbom(*cbop, *rs1, ctx),
            Instruction::ZICBOP {
                cbop,
                rs1,
                offset11_5,
            } => encode_zicbop(*cbop, *rs1, *offset11_5, ctx),
            Instruction::ZICBOZ { rs1 } => encode_zicboz(*rs1, ctx),
            Instruction::ZICOND_RTYPE { rs2, rs1, rd, op } => {
                encode_zicond_rtype(*rs2, *rs1, *rd, *op, ctx)
            }
            Instruction::ZILX_LOAD {
                mode,
                rs2,
                rs1,
                is_unsigned,
                width,
                rd,
            } => encode_zilx_load(*mode, *rs2, *rs1, *is_unsigned, *width, *rd, ctx),
            Instruction::ZIMOP_MOP_R { mop, rs1, rd } => encode_zimop_mop_r(*mop, *rs1, *rd, ctx),
            Instruction::ZIMOP_MOP_RR { mop, rs2, rs1, rd } => {
                encode_zimop_mop_rr(*mop, *rs2, *rs1, *rd, ctx)
            }
            Instruction::ZIP { rs1, rd } => encode_zip(*rs1, *rd, ctx),
            Instruction::ZVABD_VV {
                funct6,
                vm,
                vs2,
                vs1,
                vd,
            } => encode_zvabd_vv(*funct6, *vm, *vs2, *vs1, *vd, ctx),
            Instruction::ZVABD_VX {
                funct6,
                vm,
                vs2,
                rs1,
                vd,
            } => encode_zvabd_vx(*funct6, *vm, *vs2, *rs1, *vd, ctx),
            Instruction::ZVKSHA2TYPE {
                funct6,
                vs2,
                vs1,
                vd,
            } => encode_zvksha2type(*funct6, *vs2, *vs1, *vd, ctx),
            Instruction::ZVKSM4RTYPE { funct6, vs2, vd } => {
                encode_zvksm4rtype(*funct6, *vs2, *vd, ctx)
            }
            Instruction::ZVWABDA_VV {
                funct6,
                vm,
                vs2,
                vs1,
                vd,
            } => encode_zvwabda_vv(*funct6, *vm, *vs2, *vs1, *vd, ctx),
            Instruction::ZVWABDA_VX {
                funct6,
                vm,
                vs2,
                rs1,
                vd,
            } => encode_zvwabda_vx(*funct6, *vm, *vs2, *rs1, *vd, ctx),
        }
    }
}
/// Decodes an instruction.
///
/// An instruction of 16 bits is recognised by `word & 0b11 != 0b11`; the upper
/// half of such a word is ignored. Returns `None` for an illegal instruction,
/// for an instruction of an extension which is not enabled in `ctx`, and for the
/// instructions longer than 32 bits.
pub fn decode(word: u32, ctx: &Context) -> Option<Instruction> {
    decode_simple(word, ctx)
}

/// The decoder which tries the clauses of Sail one by one. It is slow, and
/// serves as the reference for `decode`.
#[doc(hidden)]
pub fn decode_simple(word: u32, ctx: &Context) -> Option<Instruction> {
    if word & 0b11 != 0b11 {
        decode16_simple(word, ctx)
    } else {
        decode32_simple(word, ctx)
    }
}
/// Decodes a 16-bit instruction, in the order of the clauses of Sail.
#[doc(hidden)]
pub fn decode16_simple(word: u32, ctx: &Context) -> Option<Instruction> {
    let word = word & 0xffff;
    'rule: {
        if word & 0xff83 != 0x9002 {
            break 'rule;
        }
        let Some(op) = encdec_ntl((word >> 2) & 0x1f) else {
            break 'rule;
        };
        if !(is_extension_enabled(ctx, Extension::Ext_Zihintntl)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_NTL { op: op });
    }
    'rule: {
        if word & 0xef83 != 0x1 {
            break 'rule;
        }
        let imm = BitVector::<6>::new(((word >> 2) & 0x1f) | (((word >> 12) & 0x1) << 5));
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_NOP { imm: imm });
    }
    'rule: {
        if word & 0xe003 != 0x0 {
            break 'rule;
        }
        let rd = cregidx(((word >> 2) & 0x7) as u8);
        let nzimm = BitVector::<8>::new(
            (((word >> 5) & 0x1) << 1)
                | ((word >> 6) & 0x1)
                | (((word >> 7) & 0xf) << 4)
                | (((word >> 11) & 0x3) << 2),
        );
        if !(nzimm != BitVector::<8>::new(0b00000000)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_ADDI4SPN {
            rd: rd,
            nzimm: nzimm,
        });
    }
    'rule: {
        if word & 0xe003 != 0x4000 {
            break 'rule;
        }
        let rd = cregidx(((word >> 2) & 0x7) as u8);
        let rs1 = cregidx(((word >> 7) & 0x7) as u8);
        let uimm = BitVector::<5>::new(
            (((word >> 5) & 0x1) << 4) | ((word >> 6) & 0x1) | (((word >> 10) & 0x7) << 1),
        );
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_LW {
            uimm: uimm,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xe003 != 0x6000 {
            break 'rule;
        }
        let rd = cregidx(((word >> 2) & 0x7) as u8);
        let rs1 = cregidx(((word >> 7) & 0x7) as u8);
        let uimm = BitVector::<5>::new((((word >> 5) & 0x3) << 3) | ((word >> 10) & 0x7));
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_LD {
            uimm: uimm,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xe003 != 0xc000 {
            break 'rule;
        }
        let rs2 = cregidx(((word >> 2) & 0x7) as u8);
        let rs1 = cregidx(((word >> 7) & 0x7) as u8);
        let uimm = BitVector::<5>::new(
            (((word >> 5) & 0x1) << 4) | ((word >> 6) & 0x1) | (((word >> 10) & 0x7) << 1),
        );
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_SW {
            uimm: uimm,
            rs1: rs1,
            rs2: rs2,
        });
    }
    'rule: {
        if word & 0xe003 != 0xe000 {
            break 'rule;
        }
        let rs2 = cregidx(((word >> 2) & 0x7) as u8);
        let rs1 = cregidx(((word >> 7) & 0x7) as u8);
        let uimm = BitVector::<5>::new((((word >> 5) & 0x3) << 3) | ((word >> 10) & 0x7));
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_SD {
            uimm: uimm,
            rs1: rs1,
            rs2: rs2,
        });
    }
    'rule: {
        if word & 0xe003 != 0x1 {
            break 'rule;
        }
        let rsd = regidx(((word >> 7) & 0x1f) as u8);
        let imm = BitVector::<6>::new(((word >> 2) & 0x1f) | (((word >> 12) & 0x1) << 5));
        if !(rsd != zreg) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_ADDI { imm: imm, rsd: rsd });
    }
    'rule: {
        if word & 0xe003 != 0x2001 {
            break 'rule;
        }
        let imm = BitVector::<11>::new(
            (((word >> 2) & 0x1) << 4)
                | ((word >> 3) & 0x7)
                | (((word >> 6) & 0x1) << 6)
                | (((word >> 7) & 0x1) << 5)
                | (((word >> 8) & 0x1) << 9)
                | (((word >> 9) & 0x3) << 7)
                | (((word >> 11) & 0x1) << 3)
                | (((word >> 12) & 0x1) << 10),
        );
        if !(ctx.is_32bit()) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_JAL { imm: imm });
    }
    'rule: {
        if word & 0xe003 != 0x2001 {
            break 'rule;
        }
        let rsd = regidx(((word >> 7) & 0x1f) as u8);
        let imm = BitVector::<6>::new(((word >> 2) & 0x1f) | (((word >> 12) & 0x1) << 5));
        if !(rsd != zreg) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_ADDIW { imm: imm, rsd: rsd });
    }
    'rule: {
        if word & 0xe003 != 0x4001 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let imm = BitVector::<6>::new(((word >> 2) & 0x1f) | (((word >> 12) & 0x1) << 5));
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_LI { imm: imm, rd: rd });
    }
    'rule: {
        if word & 0xef83 != 0x6101 {
            break 'rule;
        }
        let nzimm = BitVector::<6>::new(
            (((word >> 2) & 0x1) << 1)
                | (((word >> 3) & 0x3) << 3)
                | (((word >> 5) & 0x1) << 2)
                | ((word >> 6) & 0x1)
                | (((word >> 12) & 0x1) << 5),
        );
        if !(nzimm != BitVector::<6>::new(0b000000)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_ADDI16SP { nzimm: nzimm });
    }
    'rule: {
        if word & 0xe003 != 0x6001 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let imm = BitVector::<6>::new(((word >> 2) & 0x1f) | (((word >> 12) & 0x1) << 5));
        if !(rd != sp) {
            break 'rule;
        }
        if !(imm != BitVector::<6>::new(0b000000)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_LUI { imm: imm, rd: rd });
    }
    'rule: {
        if word & 0xec03 != 0x8001 {
            break 'rule;
        }
        let rsd = cregidx(((word >> 7) & 0x7) as u8);
        let shamt = BitVector::<6>::new(((word >> 2) & 0x1f) | (((word >> 12) & 0x1) << 5));
        if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_SRLI {
            shamt: shamt,
            rsd: rsd,
        });
    }
    'rule: {
        if word & 0xec03 != 0x8401 {
            break 'rule;
        }
        let rsd = cregidx(((word >> 7) & 0x7) as u8);
        let shamt = BitVector::<6>::new(((word >> 2) & 0x1f) | (((word >> 12) & 0x1) << 5));
        if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_SRAI {
            shamt: shamt,
            rsd: rsd,
        });
    }
    'rule: {
        if word & 0xec03 != 0x8801 {
            break 'rule;
        }
        let rsd = cregidx(((word >> 7) & 0x7) as u8);
        let imm = BitVector::<6>::new(((word >> 2) & 0x1f) | (((word >> 12) & 0x1) << 5));
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_ANDI { imm: imm, rsd: rsd });
    }
    'rule: {
        if word & 0xfc63 != 0x8c01 {
            break 'rule;
        }
        let rs2 = cregidx(((word >> 2) & 0x7) as u8);
        let rsd = cregidx(((word >> 7) & 0x7) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_SUB { rsd: rsd, rs2: rs2 });
    }
    'rule: {
        if word & 0xfc63 != 0x8c21 {
            break 'rule;
        }
        let rs2 = cregidx(((word >> 2) & 0x7) as u8);
        let rsd = cregidx(((word >> 7) & 0x7) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_XOR { rsd: rsd, rs2: rs2 });
    }
    'rule: {
        if word & 0xfc63 != 0x8c41 {
            break 'rule;
        }
        let rs2 = cregidx(((word >> 2) & 0x7) as u8);
        let rsd = cregidx(((word >> 7) & 0x7) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_OR { rsd: rsd, rs2: rs2 });
    }
    'rule: {
        if word & 0xfc63 != 0x8c61 {
            break 'rule;
        }
        let rs2 = cregidx(((word >> 2) & 0x7) as u8);
        let rsd = cregidx(((word >> 7) & 0x7) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_AND { rsd: rsd, rs2: rs2 });
    }
    'rule: {
        if word & 0xfc63 != 0x9c01 {
            break 'rule;
        }
        let rs2 = cregidx(((word >> 2) & 0x7) as u8);
        let rsd = cregidx(((word >> 7) & 0x7) as u8);
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_SUBW { rsd: rsd, rs2: rs2 });
    }
    'rule: {
        if word & 0xfc63 != 0x9c21 {
            break 'rule;
        }
        let rs2 = cregidx(((word >> 2) & 0x7) as u8);
        let rsd = cregidx(((word >> 7) & 0x7) as u8);
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_ADDW { rsd: rsd, rs2: rs2 });
    }
    'rule: {
        if word & 0xe003 != 0xa001 {
            break 'rule;
        }
        let imm = BitVector::<11>::new(
            (((word >> 2) & 0x1) << 4)
                | ((word >> 3) & 0x7)
                | (((word >> 6) & 0x1) << 6)
                | (((word >> 7) & 0x1) << 5)
                | (((word >> 8) & 0x1) << 9)
                | (((word >> 9) & 0x3) << 7)
                | (((word >> 11) & 0x1) << 3)
                | (((word >> 12) & 0x1) << 10),
        );
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_J { imm: imm });
    }
    'rule: {
        if word & 0xe003 != 0xc001 {
            break 'rule;
        }
        let rs = cregidx(((word >> 7) & 0x7) as u8);
        let imm = BitVector::<8>::new(
            (((word >> 2) & 0x1) << 4)
                | ((word >> 3) & 0x3)
                | (((word >> 5) & 0x3) << 5)
                | (((word >> 10) & 0x3) << 2)
                | (((word >> 12) & 0x1) << 7),
        );
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_BEQZ { imm: imm, rs: rs });
    }
    'rule: {
        if word & 0xe003 != 0xe001 {
            break 'rule;
        }
        let rs = cregidx(((word >> 7) & 0x7) as u8);
        let imm = BitVector::<8>::new(
            (((word >> 2) & 0x1) << 4)
                | ((word >> 3) & 0x3)
                | (((word >> 5) & 0x3) << 5)
                | (((word >> 10) & 0x3) << 2)
                | (((word >> 12) & 0x1) << 7),
        );
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_BNEZ { imm: imm, rs: rs });
    }
    'rule: {
        if word & 0xe003 != 0x2 {
            break 'rule;
        }
        let rsd = regidx(((word >> 7) & 0x1f) as u8);
        let shamt = BitVector::<6>::new(((word >> 2) & 0x1f) | (((word >> 12) & 0x1) << 5));
        if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_SLLI {
            shamt: shamt,
            rsd: rsd,
        });
    }
    'rule: {
        if word & 0xe003 != 0x4002 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let uimm = BitVector::<6>::new(
            (((word >> 2) & 0x3) << 4) | ((word >> 4) & 0x7) | (((word >> 12) & 0x1) << 3),
        );
        if !(rd != zreg) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_LWSP { uimm: uimm, rd: rd });
    }
    'rule: {
        if word & 0xe003 != 0x6002 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let uimm = BitVector::<6>::new(
            (((word >> 2) & 0x7) << 3) | ((word >> 5) & 0x3) | (((word >> 12) & 0x1) << 2),
        );
        if !(rd != zreg) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_LDSP { uimm: uimm, rd: rd });
    }
    'rule: {
        if word & 0xe003 != 0xc002 {
            break 'rule;
        }
        let rs2 = regidx(((word >> 2) & 0x1f) as u8);
        let uimm = BitVector::<6>::new((((word >> 7) & 0x3) << 4) | ((word >> 9) & 0xf));
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_SWSP {
            uimm: uimm,
            rs2: rs2,
        });
    }
    'rule: {
        if word & 0xe003 != 0xe002 {
            break 'rule;
        }
        let rs2 = regidx(((word >> 2) & 0x1f) as u8);
        let uimm = BitVector::<6>::new((((word >> 7) & 0x7) << 3) | ((word >> 10) & 0x7));
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_SDSP {
            uimm: uimm,
            rs2: rs2,
        });
    }
    'rule: {
        if word & 0xf07f != 0x8002 {
            break 'rule;
        }
        let rs1 = regidx(((word >> 7) & 0x1f) as u8);
        if !(rs1 != zreg) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_JR { rs1: rs1 });
    }
    'rule: {
        if word & 0xf07f != 0x9002 {
            break 'rule;
        }
        let rs1 = regidx(((word >> 7) & 0x1f) as u8);
        if !(rs1 != zreg) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_JALR { rs1: rs1 });
    }
    'rule: {
        if word & 0xf003 != 0x8002 {
            break 'rule;
        }
        let rs2 = regidx(((word >> 2) & 0x1f) as u8);
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        if !(rs2 != zreg) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_MV { rd: rd, rs2: rs2 });
    }
    'rule: {
        if word & 0xffff != 0x9002 {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_EBREAK);
    }
    'rule: {
        if word & 0xf003 != 0x9002 {
            break 'rule;
        }
        let rs2 = regidx(((word >> 2) & 0x1f) as u8);
        let rsd = regidx(((word >> 7) & 0x1f) as u8);
        if !(rs2 != zreg) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
            break 'rule;
        }
        return Some(Instruction::C_ADD { rsd: rsd, rs2: rs2 });
    }
    'rule: {
        if word & 0xfc03 != 0x8000 {
            break 'rule;
        }
        let rdc = cregidx(((word >> 2) & 0x7) as u8);
        let rsc1 = cregidx(((word >> 7) & 0x7) as u8);
        let uimm = BitVector::<2>::new((((word >> 5) & 0x1) << 1) | ((word >> 6) & 0x1));
        if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
            break 'rule;
        }
        return Some(Instruction::C_LBU {
            uimm: uimm,
            rdc: rdc,
            rsc1: rsc1,
        });
    }
    'rule: {
        if word & 0xfc43 != 0x8400 {
            break 'rule;
        }
        let rdc = cregidx(((word >> 2) & 0x7) as u8);
        let rsc1 = cregidx(((word >> 7) & 0x7) as u8);
        let uimm1 = BitVector::<1>::new((word >> 5) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
            break 'rule;
        }
        return Some(Instruction::C_LHU {
            uimm1: BitVector::<2>::new(0x0 | (uimm1.val << 1)),
            rdc: rdc,
            rsc1: rsc1,
        });
    }
    'rule: {
        if word & 0xfc43 != 0x8440 {
            break 'rule;
        }
        let rdc = cregidx(((word >> 2) & 0x7) as u8);
        let rsc1 = cregidx(((word >> 7) & 0x7) as u8);
        let uimm1 = BitVector::<1>::new((word >> 5) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
            break 'rule;
        }
        return Some(Instruction::C_LH {
            uimm1: BitVector::<2>::new(0x0 | (uimm1.val << 1)),
            rdc: rdc,
            rsc1: rsc1,
        });
    }
    'rule: {
        if word & 0xfc03 != 0x8800 {
            break 'rule;
        }
        let rsc2 = cregidx(((word >> 2) & 0x7) as u8);
        let rsc1 = cregidx(((word >> 7) & 0x7) as u8);
        let uimm = BitVector::<2>::new((((word >> 5) & 0x1) << 1) | ((word >> 6) & 0x1));
        if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
            break 'rule;
        }
        return Some(Instruction::C_SB {
            uimm: uimm,
            rsc1: rsc1,
            rsc2: rsc2,
        });
    }
    'rule: {
        if word & 0xfc43 != 0x8c00 {
            break 'rule;
        }
        let rsc2 = cregidx(((word >> 2) & 0x7) as u8);
        let rsc1 = cregidx(((word >> 7) & 0x7) as u8);
        let uimm1 = BitVector::<1>::new((word >> 5) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
            break 'rule;
        }
        return Some(Instruction::C_SH {
            uimm1: BitVector::<2>::new(0x0 | (uimm1.val << 1)),
            rsc1: rsc1,
            rsc2: rsc2,
        });
    }
    'rule: {
        if word & 0xfc7f != 0x9c61 {
            break 'rule;
        }
        let rsdc = cregidx(((word >> 7) & 0x7) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
            break 'rule;
        }
        return Some(Instruction::C_ZEXT_B { rsdc: rsdc });
    }
    'rule: {
        if word & 0xfc7f != 0x9c65 {
            break 'rule;
        }
        let rsdc = cregidx(((word >> 7) & 0x7) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            break 'rule;
        }
        return Some(Instruction::C_SEXT_B { rsdc: rsdc });
    }
    'rule: {
        if word & 0xfc7f != 0x9c69 {
            break 'rule;
        }
        let rsdc = cregidx(((word >> 7) & 0x7) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            break 'rule;
        }
        return Some(Instruction::C_ZEXT_H { rsdc: rsdc });
    }
    'rule: {
        if word & 0xfc7f != 0x9c6d {
            break 'rule;
        }
        let rsdc = cregidx(((word >> 7) & 0x7) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            break 'rule;
        }
        return Some(Instruction::C_SEXT_H { rsdc: rsdc });
    }
    'rule: {
        if word & 0xfc7f != 0x9c71 {
            break 'rule;
        }
        let rsdc = cregidx(((word >> 7) & 0x7) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zba)) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::C_ZEXT_W { rsdc: rsdc });
    }
    'rule: {
        if word & 0xfc7f != 0x9c75 {
            break 'rule;
        }
        let rsdc = cregidx(((word >> 7) & 0x7) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
            break 'rule;
        }
        return Some(Instruction::C_NOT { rsdc: rsdc });
    }
    'rule: {
        if word & 0xfc63 != 0x9c41 {
            break 'rule;
        }
        let rsc2 = cregidx(((word >> 2) & 0x7) as u8);
        let rsdc = cregidx(((word >> 7) & 0x7) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
            break 'rule;
        }
        if !((is_extension_enabled(ctx, Extension::Ext_M))
            || (is_extension_enabled(ctx, Extension::Ext_Zmmul)))
        {
            break 'rule;
        }
        return Some(Instruction::C_MUL {
            rsdc: rsdc,
            rsc2: rsc2,
        });
    }
    'rule: {
        if word & 0xe003 != 0x6002 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let uimm = BitVector::<6>::new(
            (((word >> 2) & 0x3) << 4) | ((word >> 4) & 0x7) | (((word >> 12) & 0x1) << 3),
        );
        if !(is_extension_enabled(ctx, Extension::Ext_Zcf)) {
            break 'rule;
        }
        return Some(Instruction::C_FLWSP { uimm: uimm, rd: rd });
    }
    'rule: {
        if word & 0xe003 != 0xe002 {
            break 'rule;
        }
        let rs2 = fregidx(((word >> 2) & 0x1f) as u8);
        let uimm = BitVector::<6>::new((((word >> 7) & 0x3) << 4) | ((word >> 9) & 0xf));
        if !(is_extension_enabled(ctx, Extension::Ext_Zcf)) {
            break 'rule;
        }
        return Some(Instruction::C_FSWSP {
            uimm: uimm,
            rs2: rs2,
        });
    }
    'rule: {
        if word & 0xe003 != 0x6000 {
            break 'rule;
        }
        let rd = cfregidx(((word >> 2) & 0x7) as u8);
        let rs1 = cregidx(((word >> 7) & 0x7) as u8);
        let uimm = BitVector::<5>::new(
            (((word >> 5) & 0x1) << 4) | ((word >> 6) & 0x1) | (((word >> 10) & 0x7) << 1),
        );
        if !(is_extension_enabled(ctx, Extension::Ext_Zcf)) {
            break 'rule;
        }
        return Some(Instruction::C_FLW {
            uimm: uimm,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xe003 != 0xe000 {
            break 'rule;
        }
        let rs2 = cfregidx(((word >> 2) & 0x7) as u8);
        let rs1 = cregidx(((word >> 7) & 0x7) as u8);
        let uimm = BitVector::<5>::new(
            (((word >> 5) & 0x1) << 4) | ((word >> 6) & 0x1) | (((word >> 10) & 0x7) << 1),
        );
        if !(is_extension_enabled(ctx, Extension::Ext_Zcf)) {
            break 'rule;
        }
        return Some(Instruction::C_FSW {
            uimm: uimm,
            rs1: rs1,
            rs2: rs2,
        });
    }
    'rule: {
        if word & 0xe003 != 0x2002 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let uimm = BitVector::<6>::new(
            (((word >> 2) & 0x7) << 3) | ((word >> 5) & 0x3) | (((word >> 12) & 0x1) << 2),
        );
        if !(is_extension_enabled(ctx, Extension::Ext_Zcd)) {
            break 'rule;
        }
        return Some(Instruction::C_FLDSP { uimm: uimm, rd: rd });
    }
    'rule: {
        if word & 0xe003 != 0xa002 {
            break 'rule;
        }
        let rs2 = fregidx(((word >> 2) & 0x1f) as u8);
        let uimm = BitVector::<6>::new((((word >> 7) & 0x7) << 3) | ((word >> 10) & 0x7));
        if !(is_extension_enabled(ctx, Extension::Ext_Zcd)) {
            break 'rule;
        }
        return Some(Instruction::C_FSDSP {
            uimm: uimm,
            rs2: rs2,
        });
    }
    'rule: {
        if word & 0xe003 != 0x2000 {
            break 'rule;
        }
        let rd = cfregidx(((word >> 2) & 0x7) as u8);
        let rs1 = cregidx(((word >> 7) & 0x7) as u8);
        let uimm = BitVector::<5>::new((((word >> 5) & 0x3) << 3) | ((word >> 10) & 0x7));
        if !(is_extension_enabled(ctx, Extension::Ext_Zcd)) {
            break 'rule;
        }
        return Some(Instruction::C_FLD {
            uimm: uimm,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xe003 != 0xa000 {
            break 'rule;
        }
        let rs2 = cfregidx(((word >> 2) & 0x7) as u8);
        let rs1 = cregidx(((word >> 7) & 0x7) as u8);
        let uimm = BitVector::<5>::new((((word >> 5) & 0x3) << 3) | ((word >> 10) & 0x7));
        if !(is_extension_enabled(ctx, Extension::Ext_Zcd)) {
            break 'rule;
        }
        return Some(Instruction::C_FSD {
            uimm: uimm,
            rs1: rs1,
            rs2: rs2,
        });
    }
    'rule: {
        if word & 0xffff != 0x6081 {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zicfiss)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zcmop)) {
            break 'rule;
        }
        return Some(Instruction::C_SSPUSH);
    }
    'rule: {
        if word & 0xffff != 0x6281 {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zicfiss)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zcmop)) {
            break 'rule;
        }
        return Some(Instruction::C_SSPOPCHK);
    }
    'rule: {
        if word & 0xf8ff != 0x6081 {
            break 'rule;
        }
        let mop = BitVector::<3>::new((word >> 8) & 0x7);
        if !(is_extension_enabled(ctx, Extension::Ext_Zcmop)) {
            break 'rule;
        }
        return Some(Instruction::ZCMOP { mop: mop });
    }
    let _ = (word, ctx);
    None
}
/// Decodes a 32-bit instruction, in the order of the clauses of Sail.
#[doc(hidden)]
pub fn decode32_simple(word: u32, ctx: &Context) -> Option<Instruction> {
    'rule: {
        if word & 0x7fff != 0x6013 {
            break 'rule;
        }
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let Some(cbop) = encdec_cbop_zicbop((word >> 20) & 0x1f) else {
            break 'rule;
        };
        let offset11_5 = BitVector::<7>::new((word >> 25) & 0x7f);
        if !(is_extension_enabled(ctx, Extension::Ext_Zicbop)) {
            break 'rule;
        }
        return Some(Instruction::ZICBOP {
            cbop: cbop,
            rs1: rs1,
            offset11_5: BitVector::<12>::new(0x0 | (offset11_5.val << 5)),
        });
    }
    'rule: {
        if word & 0xfe0fffff != 0x33 {
            break 'rule;
        }
        let Some(op) = encdec_ntl((word >> 20) & 0x1f) else {
            break 'rule;
        };
        if !(is_extension_enabled(ctx, Extension::Ext_Zihintntl)) {
            break 'rule;
        }
        return Some(Instruction::NTL { op: op });
    }
    'rule: {
        if word & 0xffffffff != 0x100000f {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zihintpause)) {
            break 'rule;
        }
        return Some(Instruction::PAUSE);
    }
    'rule: {
        if word & 0xfff != 0x17 {
            break 'rule;
        }
        let lpl = BitVector::<20>::new((word >> 12) & 0xfffff);
        if !(is_extension_enabled(ctx, Extension::Ext_Zicfilp)) {
            break 'rule;
        }
        return Some(Instruction::LPAD { lpl: lpl });
    }
    'rule: {
        let Some(op) = encdec_uop(word & 0x7f) else {
            break 'rule;
        };
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let imm = BitVector::<20>::new((word >> 12) & 0xfffff);
        return Some(Instruction::UTYPE {
            imm: imm,
            rd: rd,
            op: op,
        });
    }
    'rule: {
        if word & 0x7f != 0x6f {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let imm = BitVector::<20>::new(
            (((word >> 12) & 0xff) << 11)
                | (((word >> 20) & 0x1) << 10)
                | ((word >> 21) & 0x3ff)
                | (((word >> 31) & 0x1) << 19),
        );
        return Some(Instruction::JAL {
            imm: BitVector::<21>::new(0x0 | (imm.val << 1)),
            rd: rd,
        });
    }
    'rule: {
        if word & 0x707f != 0x67 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let imm = BitVector::<12>::new((word >> 20) & 0xfff);
        return Some(Instruction::JALR {
            imm: imm,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0x7f != 0x63 {
            break 'rule;
        }
        let Some(op) = encdec_bop((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        let imm = BitVector::<12>::new(
            (((word >> 7) & 0x1) << 10)
                | ((word >> 8) & 0xf)
                | (((word >> 25) & 0x3f) << 4)
                | (((word >> 31) & 0x1) << 11),
        );
        return Some(Instruction::BTYPE {
            imm: BitVector::<13>::new(0x0 | (imm.val << 1)),
            rs2: rs2,
            rs1: rs1,
            op: op,
        });
    }
    'rule: {
        if word & 0x7f != 0x13 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(op) = encdec_iop((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let imm = BitVector::<12>::new((word >> 20) & 0xfff);
        return Some(Instruction::ITYPE {
            imm: imm,
            rs1: rs1,
            rd: rd,
            op: op,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x1013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let shamt = BitVector::<6>::new((word >> 20) & 0x3f);
        if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
            break 'rule;
        }
        return Some(Instruction::SHIFTIOP {
            shamt: shamt,
            rs1: rs1,
            rd: rd,
            op: sop::SLLI,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x5013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let shamt = BitVector::<6>::new((word >> 20) & 0x3f);
        if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
            break 'rule;
        }
        return Some(Instruction::SHIFTIOP {
            shamt: shamt,
            rs1: rs1,
            rd: rd,
            op: sop::SRLI,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x40005013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let shamt = BitVector::<6>::new((word >> 20) & 0x3f);
        if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
            break 'rule;
        }
        return Some(Instruction::SHIFTIOP {
            shamt: shamt,
            rs1: rs1,
            rd: rd,
            op: sop::SRAI,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x33 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        return Some(Instruction::RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: rop::ADD,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x2033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        return Some(Instruction::RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: rop::SLT,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x3033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        return Some(Instruction::RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: rop::SLTU,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x7033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        return Some(Instruction::RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: rop::AND,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x6033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        return Some(Instruction::RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: rop::OR,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x4033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        return Some(Instruction::RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: rop::XOR,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x1033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        return Some(Instruction::RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: rop::SLL,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x5033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        return Some(Instruction::RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: rop::SRL,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x40000033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        return Some(Instruction::RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: rop::SUB,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x40005033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        return Some(Instruction::RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: rop::SRA,
        });
    }
    'rule: {
        if word & 0x7f != 0x3 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(width) = width_enc((word >> 12) & 0x3) else {
            break 'rule;
        };
        let Some(is_unsigned) = bool_bit((word >> 14) & 0x1) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let imm = BitVector::<12>::new((word >> 20) & 0xfff);
        if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
            break 'rule;
        }
        return Some(Instruction::LOAD {
            imm: imm,
            rs1: rs1,
            rd: rd,
            is_unsigned: is_unsigned,
            width: width,
        });
    }
    'rule: {
        if word & 0x407f != 0x23 {
            break 'rule;
        }
        let Some(width) = width_enc((word >> 12) & 0x3) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        let imm = BitVector::<12>::new(((word >> 7) & 0x1f) | (((word >> 25) & 0x7f) << 5));
        if !(width <= ctx.xlen_bytes()) {
            break 'rule;
        }
        return Some(Instruction::STORE {
            imm: imm,
            rs2: rs2,
            rs1: rs1,
            width: width,
        });
    }
    'rule: {
        if word & 0x707f != 0x1b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let imm = BitVector::<12>::new((word >> 20) & 0xfff);
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::ADDIW {
            imm: imm,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x3b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::RTYPEW {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: ropw::ADDW,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x4000003b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::RTYPEW {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: ropw::SUBW,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x103b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::RTYPEW {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: ropw::SLLW,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x503b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::RTYPEW {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: ropw::SRLW,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x4000503b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::RTYPEW {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: ropw::SRAW,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x101b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let shamt = BitVector::<5>::new((word >> 20) & 0x1f);
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::SHIFTIWOP {
            shamt: shamt,
            rs1: rs1,
            rd: rd,
            op: sopw::SLLIW,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x501b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let shamt = BitVector::<5>::new((word >> 20) & 0x1f);
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::SHIFTIWOP {
            shamt: shamt,
            rs1: rs1,
            rd: rd,
            op: sopw::SRLIW,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x4000501b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let shamt = BitVector::<5>::new((word >> 20) & 0x1f);
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::SHIFTIWOP {
            shamt: shamt,
            rs1: rs1,
            rd: rd,
            op: sopw::SRAIW,
        });
    }
    'rule: {
        if word & 0xffffffff != 0x8330000f {
            break 'rule;
        }
        return Some(Instruction::FENCE_TSO);
    }
    'rule: {
        if word & 0x707f != 0xf {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs = regidx(((word >> 15) & 0x1f) as u8);
        let fm = BitVector::<4>::new((word >> 28) & 0xf);
        let pred = BitVector::<4>::new((word >> 24) & 0xf);
        let succ = BitVector::<4>::new((word >> 20) & 0xf);
        return Some(Instruction::FENCE {
            fm: fm,
            pred: pred,
            succ: succ,
            rs: rs,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xffffffff != 0x73 {
            break 'rule;
        }
        return Some(Instruction::ECALL);
    }
    'rule: {
        if word & 0xffffffff != 0x30200073 {
            break 'rule;
        }
        return Some(Instruction::MRET);
    }
    'rule: {
        if word & 0xffffffff != 0x10200073 {
            break 'rule;
        }
        return Some(Instruction::SRET);
    }
    'rule: {
        if word & 0xffffffff != 0x100073 {
            break 'rule;
        }
        return Some(Instruction::EBREAK);
    }
    'rule: {
        if word & 0xffffffff != 0x10500073 {
            break 'rule;
        }
        return Some(Instruction::WFI);
    }
    'rule: {
        if word & 0xfe007fff != 0x12000073 {
            break 'rule;
        }
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Sv32))
            || ((is_extension_enabled(ctx, Extension::Ext_Sv39))
                || ((is_extension_enabled(ctx, Extension::Ext_Sv48))
                    || (is_extension_enabled(ctx, Extension::Ext_Sv57)))))
        {
            break 'rule;
        }
        return Some(Instruction::SFENCE_VMA { rs1: rs1, rs2: rs2 });
    }
    'rule: {
        if word & 0x7f != 0x2f {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(size) = width_enc_wide((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        let Some(rl) = bool_bit((word >> 25) & 0x1) else {
            break 'rule;
        };
        let Some(aq) = bool_bit((word >> 26) & 0x1) else {
            break 'rule;
        };
        let Some(op) = encdec_amoop((word >> 27) & 0x1f) else {
            break 'rule;
        };
        if !(((op == amoop::AMOCAS) && (is_extension_enabled(ctx, Extension::Ext_Zacas)))
            || ((!(op == amoop::AMOCAS)) && (is_extension_enabled(ctx, Extension::Ext_Zaamo))))
        {
            break 'rule;
        }
        if !(((size < 4) && (is_extension_enabled(ctx, Extension::Ext_Zabha)))
            || ((!(size < 4))
                && ((size <= ctx.xlen_bytes())
                    || (((op == amoop::AMOCAS) && (size <= 2 * ctx.xlen_bytes()))
                        && (!((((rs2.0 >> 0) & 1) == 1) || (((rd.0 >> 0) & 1) == 1)))))))
        {
            break 'rule;
        }
        return Some(Instruction::AMO {
            op: op,
            aq: aq,
            rl: rl,
            rs2: rs2,
            rs1: rs1,
            size: size,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xf9f0407f != 0x1000002f {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(width) = width_enc((word >> 12) & 0x3) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let Some(rl) = bool_bit((word >> 25) & 0x1) else {
            break 'rule;
        };
        let Some(aq) = bool_bit((word >> 26) & 0x1) else {
            break 'rule;
        };
        if !(is_extension_enabled(ctx, Extension::Ext_Zalrsc)) {
            break 'rule;
        }
        if !((width == 4) || ((width == 8) && (ctx.is_64bit()))) {
            break 'rule;
        }
        return Some(Instruction::LOADRES {
            aq: aq,
            rl: rl,
            rs1: rs1,
            width: width,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xf800407f != 0x1800002f {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(width) = width_enc((word >> 12) & 0x3) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        let Some(rl) = bool_bit((word >> 25) & 0x1) else {
            break 'rule;
        };
        let Some(aq) = bool_bit((word >> 26) & 0x1) else {
            break 'rule;
        };
        if !(is_extension_enabled(ctx, Extension::Ext_Zalrsc)) {
            break 'rule;
        }
        if !((width == 4) || ((width == 8) && (ctx.is_64bit()))) {
            break 'rule;
        }
        return Some(Instruction::STORECON {
            aq: aq,
            rl: rl,
            rs2: rs2,
            rs1: rs1,
            width: width,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00007f != 0x2000033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(mul_op) = encdec_mul_op((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_M))
            || (is_extension_enabled(ctx, Extension::Ext_Zmmul)))
        {
            break 'rule;
        }
        return Some(Instruction::MUL {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            mul_op: mul_op,
        });
    }
    'rule: {
        if word & 0xfe00607f != 0x2004033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(is_unsigned) = bool_bit((word >> 12) & 0x1) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_M)) {
            break 'rule;
        }
        return Some(Instruction::DIV {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            is_unsigned: is_unsigned,
        });
    }
    'rule: {
        if word & 0xfe00607f != 0x2006033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(is_unsigned) = bool_bit((word >> 12) & 0x1) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_M)) {
            break 'rule;
        }
        return Some(Instruction::REM {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            is_unsigned: is_unsigned,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x200003b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        if !((is_extension_enabled(ctx, Extension::Ext_M))
            || (is_extension_enabled(ctx, Extension::Ext_Zmmul)))
        {
            break 'rule;
        }
        return Some(Instruction::MULW {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00607f != 0x200403b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(is_unsigned) = bool_bit((word >> 12) & 0x1) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_M)) {
            break 'rule;
        }
        return Some(Instruction::DIVW {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            is_unsigned: is_unsigned,
        });
    }
    'rule: {
        if word & 0xfe00607f != 0x200603b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(is_unsigned) = bool_bit((word >> 12) & 0x1) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_M)) {
            break 'rule;
        }
        return Some(Instruction::REMW {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            is_unsigned: is_unsigned,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x800101b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let shamt = BitVector::<6>::new((word >> 20) & 0x3f);
        if !(is_extension_enabled(ctx, Extension::Ext_Zba)) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::SLLIUW {
            shamt: shamt,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x800003b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zba)) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::ZBA_RTYPEUW {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            shamt: BitVector::<2>::new(0b00),
        });
    }
    'rule: {
        if word & 0xfe00107f != 0x2000003b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        let shamt = BitVector::<2>::new((word >> 13) & 0x3);
        if !(is_extension_enabled(ctx, Extension::Ext_Zba)) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        if !(shamt != BitVector::<2>::new(0b00)) {
            break 'rule;
        }
        return Some(Instruction::ZBA_RTYPEUW {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            shamt: shamt,
        });
    }
    'rule: {
        if word & 0xfe00107f != 0x20000033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        let shamt = BitVector::<2>::new((word >> 13) & 0x3);
        if !(shamt != BitVector::<2>::new(0b00)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zba)) {
            break 'rule;
        }
        return Some(Instruction::ZBA_RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            shamt: shamt,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x6000501b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let shamt = BitVector::<5>::new((word >> 20) & 0x1f);
        if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
            || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
        {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::RORIW {
            shamt: shamt,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x60005013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let shamt = BitVector::<6>::new((word >> 20) & 0x3f);
        if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
            || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
        {
            break 'rule;
        }
        if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
            break 'rule;
        }
        return Some(Instruction::RORI {
            shamt: shamt,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x6000103b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
            || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
        {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::ZBB_RTYPEW {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: bropw_zbb::ROLW,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x6000503b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
            || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
        {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::ZBB_RTYPEW {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: bropw_zbb::RORW,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x40007033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
            || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
        {
            break 'rule;
        }
        return Some(Instruction::ZBB_RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: brop_zbb::ANDN,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x40006033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
            || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
        {
            break 'rule;
        }
        return Some(Instruction::ZBB_RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: brop_zbb::ORN,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x40004033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
            || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
        {
            break 'rule;
        }
        return Some(Instruction::ZBB_RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: brop_zbb::XNOR,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xa006033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            break 'rule;
        }
        return Some(Instruction::ZBB_RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: brop_zbb::MAX,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xa007033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            break 'rule;
        }
        return Some(Instruction::ZBB_RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: brop_zbb::MAXU,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xa004033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            break 'rule;
        }
        return Some(Instruction::ZBB_RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: brop_zbb::MIN,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xa005033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            break 'rule;
        }
        return Some(Instruction::ZBB_RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: brop_zbb::MINU,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x60001033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
            || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
        {
            break 'rule;
        }
        return Some(Instruction::ZBB_RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: brop_zbb::ROL,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x60005033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
            || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
        {
            break 'rule;
        }
        return Some(Instruction::ZBB_RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: brop_zbb::ROR,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0x60401013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            break 'rule;
        }
        return Some(Instruction::ZBB_EXTOP {
            rs1: rs1,
            rd: rd,
            op: extop_zbb::SEXTB,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0x60501013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            break 'rule;
        }
        return Some(Instruction::ZBB_EXTOP {
            rs1: rs1,
            rd: rd,
            op: extop_zbb::SEXTH,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0x8004033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            break 'rule;
        }
        if !(ctx.is_32bit()) {
            break 'rule;
        }
        return Some(Instruction::ZBB_EXTOP {
            rs1: rs1,
            rd: rd,
            op: extop_zbb::ZEXTH,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0x800403b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::ZBB_EXTOP {
            rs1: rs1,
            rd: rd,
            op: extop_zbb::ZEXTH,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0x69805013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
            || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
        {
            break 'rule;
        }
        if !(ctx.is_32bit()) {
            break 'rule;
        }
        return Some(Instruction::REV8 { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfff0707f != 0x6b805013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
            || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
        {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::REV8 { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfff0707f != 0x28705013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            break 'rule;
        }
        return Some(Instruction::ORCB { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfff0707f != 0x60201013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            break 'rule;
        }
        return Some(Instruction::CPOP { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfff0707f != 0x6020101b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::CPOPW { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfff0707f != 0x60001013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            break 'rule;
        }
        return Some(Instruction::CLZ { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfff0707f != 0x6000101b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::CLZW { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfff0707f != 0x60101013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            break 'rule;
        }
        return Some(Instruction::CTZ { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfff0707f != 0x6010101b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::CTZW { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfe00707f != 0xa001033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zbc))
            || (is_extension_enabled(ctx, Extension::Ext_Zbkc)))
        {
            break 'rule;
        }
        return Some(Instruction::CLMUL {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xa003033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zbc))
            || (is_extension_enabled(ctx, Extension::Ext_Zbkc)))
        {
            break 'rule;
        }
        return Some(Instruction::CLMULH {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xa002033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbc)) {
            break 'rule;
        }
        return Some(Instruction::CLMULR {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x48001013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let shamt = BitVector::<6>::new((word >> 20) & 0x3f);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbs)) {
            break 'rule;
        }
        if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
            break 'rule;
        }
        return Some(Instruction::ZBS_IOP {
            shamt: shamt,
            rs1: rs1,
            rd: rd,
            op: biop_zbs::BCLRI,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x48005013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let shamt = BitVector::<6>::new((word >> 20) & 0x3f);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbs)) {
            break 'rule;
        }
        if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
            break 'rule;
        }
        return Some(Instruction::ZBS_IOP {
            shamt: shamt,
            rs1: rs1,
            rd: rd,
            op: biop_zbs::BEXTI,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x68001013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let shamt = BitVector::<6>::new((word >> 20) & 0x3f);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbs)) {
            break 'rule;
        }
        if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
            break 'rule;
        }
        return Some(Instruction::ZBS_IOP {
            shamt: shamt,
            rs1: rs1,
            rd: rd,
            op: biop_zbs::BINVI,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x28001013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let shamt = BitVector::<6>::new((word >> 20) & 0x3f);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbs)) {
            break 'rule;
        }
        if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
            break 'rule;
        }
        return Some(Instruction::ZBS_IOP {
            shamt: shamt,
            rs1: rs1,
            rd: rd,
            op: biop_zbs::BSETI,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x48001033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbs)) {
            break 'rule;
        }
        return Some(Instruction::ZBS_RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: brop_zbs::BCLR,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x48005033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbs)) {
            break 'rule;
        }
        return Some(Instruction::ZBS_RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: brop_zbs::BEXT,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x68001033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbs)) {
            break 'rule;
        }
        return Some(Instruction::ZBS_RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: brop_zbs::BINV,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x28001033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbs)) {
            break 'rule;
        }
        return Some(Instruction::ZBS_RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: brop_zbs::BSET,
        });
    }
    'rule: {
        if word & 0xf3e0707f != 0x60004073 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let Some(is_unsigned) = bool_bit((word >> 20) & 0x1) else {
            break 'rule;
        };
        let Some(width) = width_enc((word >> 26) & 0x3) else {
            break 'rule;
        };
        if !(is_extension_enabled(ctx, Extension::Ext_H)) {
            break 'rule;
        }
        if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
            break 'rule;
        }
        return Some(Instruction::HLVTYPE {
            width: width,
            op: hlvop::HLV,
            is_unsigned: is_unsigned,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xf3f0707f != 0x60304073 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let Some(width) = width_enc((word >> 26) & 0x3) else {
            break 'rule;
        };
        if !(is_extension_enabled(ctx, Extension::Ext_H)) {
            break 'rule;
        }
        if !((width == 2) || (width == 4)) {
            break 'rule;
        }
        return Some(Instruction::HLVTYPE {
            width: width,
            op: hlvop::HLVX,
            is_unsigned: true,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xf2007fff != 0x62004073 {
            break 'rule;
        }
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        let Some(width) = width_enc((word >> 26) & 0x3) else {
            break 'rule;
        };
        if !(is_extension_enabled(ctx, Extension::Ext_H)) {
            break 'rule;
        }
        if !(width <= ctx.xlen_bytes()) {
            break 'rule;
        }
        return Some(Instruction::HSV {
            width: width,
            rs1: rs1,
            rs2: rs2,
        });
    }
    'rule: {
        if word & 0xfe007fff != 0x22000073 {
            break 'rule;
        }
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_H)) {
            break 'rule;
        }
        return Some(Instruction::HFENCE_VVMA { rs1: rs1, rs2: rs2 });
    }
    'rule: {
        if word & 0xfe007fff != 0x62000073 {
            break 'rule;
        }
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_H)) {
            break 'rule;
        }
        return Some(Instruction::HFENCE_GVMA { rs1: rs1, rs2: rs2 });
    }
    'rule: {
        if word & 0x407f != 0x7 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(width) = width_enc((word >> 12) & 0x3) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let imm = BitVector::<12>::new((word >> 20) & 0xfff);
        if !(((width == 2)
            && ((is_extension_enabled(ctx, Extension::Ext_Zfhmin))
                || (is_extension_enabled(ctx, Extension::Ext_Zfbfmin))))
            || ((width == 4) && (is_extension_enabled(ctx, Extension::Ext_F)))
            || ((!((width == 1) || (width == 2) || (width == 4)))
                && (is_extension_enabled(ctx, Extension::Ext_D))))
        {
            break 'rule;
        }
        return Some(Instruction::LOAD_FP {
            imm: imm,
            rs1: rs1,
            rd: rd,
            width: width,
        });
    }
    'rule: {
        if word & 0x407f != 0x27 {
            break 'rule;
        }
        let Some(width) = width_enc((word >> 12) & 0x3) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        let imm = BitVector::<12>::new(((word >> 7) & 0x1f) | (((word >> 25) & 0x7f) << 5));
        if !(((width == 2)
            && ((is_extension_enabled(ctx, Extension::Ext_Zfhmin))
                || (is_extension_enabled(ctx, Extension::Ext_Zfbfmin))))
            || ((width == 4) && (is_extension_enabled(ctx, Extension::Ext_F)))
            || ((!((width == 1) || (width == 2) || (width == 4)))
                && (is_extension_enabled(ctx, Extension::Ext_D))))
        {
            break 'rule;
        }
        return Some(Instruction::STORE_FP {
            imm: imm,
            rs2: rs2,
            rs1: rs1,
            width: width,
        });
    }
    'rule: {
        if word & 0x600007f != 0x43 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        let rs3 = fregidx(((word >> 27) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_MADD_TYPE_S {
            rs3: rs3,
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_madd_op_S::FMADD_S,
        });
    }
    'rule: {
        if word & 0x600007f != 0x47 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        let rs3 = fregidx(((word >> 27) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_MADD_TYPE_S {
            rs3: rs3,
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_madd_op_S::FMSUB_S,
        });
    }
    'rule: {
        if word & 0x600007f != 0x4b {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        let rs3 = fregidx(((word >> 27) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_MADD_TYPE_S {
            rs3: rs3,
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_madd_op_S::FNMSUB_S,
        });
    }
    'rule: {
        if word & 0x600007f != 0x4f {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        let rs3 = fregidx(((word >> 27) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_MADD_TYPE_S {
            rs3: rs3,
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_madd_op_S::FNMADD_S,
        });
    }
    'rule: {
        if word & 0xfe00007f != 0x53 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_RM_TYPE_S {
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_bin_rm_op_S::FADD_S,
        });
    }
    'rule: {
        if word & 0xfe00007f != 0x8000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_RM_TYPE_S {
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_bin_rm_op_S::FSUB_S,
        });
    }
    'rule: {
        if word & 0xfe00007f != 0x10000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_RM_TYPE_S {
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_bin_rm_op_S::FMUL_S,
        });
    }
    'rule: {
        if word & 0xfe00007f != 0x18000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_RM_TYPE_S {
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_bin_rm_op_S::FDIV_S,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0x58000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_FF_TYPE_S {
            rs1: rs1,
            rm: rm,
            rd: rd,
            _arg3: f_un_rm_ff_op_S::FSQRT_S,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xc0000053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_FX_TYPE_S {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_fx_op_S::FCVT_W_S,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xc0100053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_FX_TYPE_S {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_fx_op_S::FCVT_WU_S,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xd0000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_XF_TYPE_S {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_xf_op_S::FCVT_S_W,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xd0100053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_XF_TYPE_S {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_xf_op_S::FCVT_S_WU,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xc0200053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_FX_TYPE_S {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_fx_op_S::FCVT_L_S,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xc0300053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_FX_TYPE_S {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_fx_op_S::FCVT_LU_S,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xd0200053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_XF_TYPE_S {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_xf_op_S::FCVT_S_L,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xd0300053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_XF_TYPE_S {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_xf_op_S::FCVT_S_LU,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x20000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_TYPE_F_S {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_op_f_S::FSGNJ_S,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x20001053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_TYPE_F_S {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_op_f_S::FSGNJN_S,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x20002053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_TYPE_F_S {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_op_f_S::FSGNJX_S,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x28000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_TYPE_F_S {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_op_f_S::FMIN_S,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x28001053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_TYPE_F_S {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_op_f_S::FMAX_S,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xa0002053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_TYPE_X_S {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_op_x_S::FEQ_S,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xa0001053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_TYPE_X_S {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_op_x_S::FLT_S,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xa0000053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_TYPE_X_S {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_op_x_S::FLE_S,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0xe0001053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)
            || is_extension_enabled(ctx, Extension::Ext_Zfinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_TYPE_X_S {
            rs1: rs1,
            rd: rd,
            op: f_un_op_x_S::FCLASS_S,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0xe0000053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)) {
            break 'rule;
        }
        return Some(Instruction::F_UN_TYPE_X_S {
            rs1: rs1,
            rd: rd,
            op: f_un_op_x_S::FMV_X_W,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0xf0000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_F)) {
            break 'rule;
        }
        return Some(Instruction::F_UN_TYPE_F_S {
            rs1: rs1,
            rd: rd,
            op: f_un_op_f_S::FMV_W_X,
        });
    }
    'rule: {
        if word & 0x600007f != 0x2000043 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        let rs3 = fregidx(((word >> 27) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_MADD_TYPE_D {
            rs3: rs3,
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_madd_op_D::FMADD_D,
        });
    }
    'rule: {
        if word & 0x600007f != 0x2000047 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        let rs3 = fregidx(((word >> 27) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_MADD_TYPE_D {
            rs3: rs3,
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_madd_op_D::FMSUB_D,
        });
    }
    'rule: {
        if word & 0x600007f != 0x200004b {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        let rs3 = fregidx(((word >> 27) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_MADD_TYPE_D {
            rs3: rs3,
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_madd_op_D::FNMSUB_D,
        });
    }
    'rule: {
        if word & 0x600007f != 0x200004f {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        let rs3 = fregidx(((word >> 27) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_MADD_TYPE_D {
            rs3: rs3,
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_madd_op_D::FNMADD_D,
        });
    }
    'rule: {
        if word & 0xfe00007f != 0x2000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_RM_TYPE_D {
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_bin_rm_op_D::FADD_D,
        });
    }
    'rule: {
        if word & 0xfe00007f != 0xa000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_RM_TYPE_D {
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_bin_rm_op_D::FSUB_D,
        });
    }
    'rule: {
        if word & 0xfe00007f != 0x12000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_RM_TYPE_D {
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_bin_rm_op_D::FMUL_D,
        });
    }
    'rule: {
        if word & 0xfe00007f != 0x1a000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_RM_TYPE_D {
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_bin_rm_op_D::FDIV_D,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0x5a000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_FF_TYPE_D {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_ff_op_D::FSQRT_D,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xc2000053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_FX_TYPE_D {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_fx_op_D::FCVT_W_D,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xc2100053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_FX_TYPE_D {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_fx_op_D::FCVT_WU_D,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xd2000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_XF_TYPE_D {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_xf_op_D::FCVT_D_W,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xd2100053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_XF_TYPE_D {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_xf_op_D::FCVT_D_WU,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0x40100053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_FF_TYPE_D {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_ff_op_D::FCVT_S_D,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0x42000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_FF_TYPE_D {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_ff_op_D::FCVT_D_S,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xc2200053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_FX_TYPE_D {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_fx_op_D::FCVT_L_D,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xc2300053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_FX_TYPE_D {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_fx_op_D::FCVT_LU_D,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xd2200053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_XF_TYPE_D {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_xf_op_D::FCVT_D_L,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xd2300053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_XF_TYPE_D {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_xf_op_D::FCVT_D_LU,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x22000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_F_TYPE_D {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_f_op_D::FSGNJ_D,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x22001053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_F_TYPE_D {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_f_op_D::FSGNJN_D,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x22002053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_F_TYPE_D {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_f_op_D::FSGNJX_D,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x2a000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_F_TYPE_D {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_f_op_D::FMIN_D,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x2a001053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_F_TYPE_D {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_f_op_D::FMAX_D,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xa2002053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_X_TYPE_D {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_x_op_D::FEQ_D,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xa2001053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_X_TYPE_D {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_x_op_D::FLT_D,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xa2000053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_X_TYPE_D {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_x_op_D::FLE_D,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0xe2001053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_X_TYPE_D {
            rs1: rs1,
            rd: rd,
            op: f_un_x_op_D::FCLASS_D,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0xe2000053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::F_UN_X_TYPE_D {
            rs1: rs1,
            rd: rd,
            op: f_un_x_op_D::FMV_X_D,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0xf2000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::F_UN_F_TYPE_D {
            rs1: rs1,
            rd: rd,
            op: f_un_f_op_D::FMV_D_X,
        });
    }
    'rule: {
        if word & 0xfe00007f != 0x4000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_RM_TYPE_H {
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_bin_rm_op_H::FADD_H,
        });
    }
    'rule: {
        if word & 0xfe00007f != 0xc000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_RM_TYPE_H {
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_bin_rm_op_H::FSUB_H,
        });
    }
    'rule: {
        if word & 0xfe00007f != 0x14000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_RM_TYPE_H {
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_bin_rm_op_H::FMUL_H,
        });
    }
    'rule: {
        if word & 0xfe00007f != 0x1c000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_RM_TYPE_H {
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_bin_rm_op_H::FDIV_H,
        });
    }
    'rule: {
        if word & 0x600007f != 0x4000043 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        let rs3 = fregidx(((word >> 27) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_MADD_TYPE_H {
            rs3: rs3,
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_madd_op_H::FMADD_H,
        });
    }
    'rule: {
        if word & 0x600007f != 0x4000047 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        let rs3 = fregidx(((word >> 27) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_MADD_TYPE_H {
            rs3: rs3,
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_madd_op_H::FMSUB_H,
        });
    }
    'rule: {
        if word & 0x600007f != 0x400004b {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        let rs3 = fregidx(((word >> 27) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_MADD_TYPE_H {
            rs3: rs3,
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_madd_op_H::FNMSUB_H,
        });
    }
    'rule: {
        if word & 0x600007f != 0x400004f {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        let rs3 = fregidx(((word >> 27) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_MADD_TYPE_H {
            rs3: rs3,
            rs2: rs2,
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_madd_op_H::FNMADD_H,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x24000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_F_TYPE_H {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_f_op_H::FSGNJ_H,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x24001053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_F_TYPE_H {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_f_op_H::FSGNJN_H,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x24002053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_F_TYPE_H {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_f_op_H::FSGNJX_H,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x2c000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_F_TYPE_H {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_f_op_H::FMIN_H,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x2c001053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_F_TYPE_H {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_f_op_H::FMAX_H,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xa4002053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_X_TYPE_H {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_x_op_H::FEQ_H,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xa4001053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_X_TYPE_H {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_x_op_H::FLT_H,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xa4000053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_BIN_X_TYPE_H {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: f_bin_x_op_H::FLE_H,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0x5c000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_FF_TYPE_H {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_ff_op_H::FSQRT_H,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xc4000053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_FX_TYPE_H {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_fx_op_H::FCVT_W_H,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xc4100053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_FX_TYPE_H {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_fx_op_H::FCVT_WU_H,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xd4000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_XF_TYPE_H {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_xf_op_H::FCVT_H_W,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xd4100053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_XF_TYPE_H {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_xf_op_H::FCVT_H_WU,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0x44000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx)
            || is_extension_enabled(ctx, Extension::Ext_Zfhmin)
            || is_extension_enabled(ctx, Extension::Ext_Zhinxmin))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_FF_TYPE_H {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_ff_op_H::FCVT_H_S,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0x44100053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx)
            || is_extension_enabled(ctx, Extension::Ext_Zfhmin)
            || is_extension_enabled(ctx, Extension::Ext_Zhinxmin))
        {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_FF_TYPE_H {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_ff_op_H::FCVT_H_D,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0x40200053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx)
            || is_extension_enabled(ctx, Extension::Ext_Zfhmin)
            || is_extension_enabled(ctx, Extension::Ext_Zhinxmin))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_FF_TYPE_H {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_ff_op_H::FCVT_S_H,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0x42200053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx)
            || is_extension_enabled(ctx, Extension::Ext_Zfhmin)
            || is_extension_enabled(ctx, Extension::Ext_Zhinxmin))
        {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_D)
            || is_extension_enabled(ctx, Extension::Ext_Zdinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_FF_TYPE_H {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_ff_op_H::FCVT_D_H,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xc4200053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_FX_TYPE_H {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_fx_op_H::FCVT_L_H,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xc4300053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_FX_TYPE_H {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_fx_op_H::FCVT_LU_H,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xd4200053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_XF_TYPE_H {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_xf_op_H::FCVT_H_L,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0xd4300053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::F_UN_RM_XF_TYPE_H {
            rs1: rs1,
            rm: rm,
            rd: rd,
            op: f_un_rm_xf_op_H::FCVT_H_LU,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0xe4001053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
            || is_extension_enabled(ctx, Extension::Ext_Zhinx))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_X_TYPE_H {
            rs1: rs1,
            rd: rd,
            op: f_un_x_op_H::FCLASS_H,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0xe4000053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zfhmin))
            || (is_extension_enabled(ctx, Extension::Ext_Zfbfmin)))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_X_TYPE_H {
            rs1: rs1,
            rd: rd,
            op: f_un_x_op_H::FMV_X_H,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0xf4000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zfhmin))
            || (is_extension_enabled(ctx, Extension::Ext_Zfbfmin)))
        {
            break 'rule;
        }
        return Some(Instruction::F_UN_F_TYPE_H {
            rs1: rs1,
            rd: rd,
            op: f_un_f_op_H::FMV_H_X,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0xf4100053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let constantidx = BitVector::<5>::new((word >> 15) & 0x1f);
        if !((is_extension_enabled(ctx, Extension::Ext_Zfh))
            || (is_extension_supported(ctx, Extension::Ext_Zvfh)))
        {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FLI_H {
            constantidx: constantidx,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0xf0100053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let constantidx = BitVector::<5>::new((word >> 15) & 0x1f);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FLI_S {
            constantidx: constantidx,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0xf2100053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let constantidx = BitVector::<5>::new((word >> 15) & 0x1f);
        if !(is_extension_enabled(ctx, Extension::Ext_D)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FLI_D {
            constantidx: constantidx,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x2c002053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FMINM_H {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x2c003053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FMAXM_H {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x28002053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FMINM_S {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x28003053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FMAXM_S {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x2a002053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FMINM_D {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x2a003053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FMAXM_D {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0x44400053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FROUND_H {
            rs1: rs1,
            rm: rm,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0x44500053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FROUNDNX_H {
            rs1: rs1,
            rm: rm,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0x40400053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FROUND_S {
            rs1: rs1,
            rm: rm,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0x40500053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FROUNDNX_S {
            rs1: rs1,
            rm: rm,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0x42400053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FROUND_D {
            rs1: rs1,
            rm: rm,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0x42500053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FROUNDNX_D {
            rs1: rs1,
            rm: rm,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0xe2100053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        if !(ctx.is_32bit()) {
            break 'rule;
        }
        return Some(Instruction::FMVH_X_D { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfe00707f != 0xb2000053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        if !(ctx.is_32bit()) {
            break 'rule;
        }
        return Some(Instruction::FMVP_D_X {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xa4004053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FLEQ_H {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xa4005053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfh)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FLTQ_H {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xa0004053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FLEQ_S {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xa0005053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FLTQ_S {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xa2004053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FLEQ_D {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xa2005053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let rs2 = fregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FLTQ_D {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0xc2801053 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_D)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
            break 'rule;
        }
        return Some(Instruction::FCVTMOD_W_D { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0x8000707f != 0x7057 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let lmul = BitVector::<3>::new((word >> 20) & 0x7);
        let ma = BitVector::<1>::new((word >> 27) & 0x1);
        let sew = BitVector::<3>::new((word >> 23) & 0x7);
        let ta = BitVector::<1>::new((word >> 26) & 0x1);
        let vtr = BitVector::<3>::new((word >> 28) & 0x7);
        if !(is_extension_enabled(ctx, Extension::Ext_Zve32x)) {
            break 'rule;
        }
        return Some(Instruction::VSETVLI {
            vtr: vtr,
            ma: ma,
            ta: ta,
            sew: sew,
            lmul: lmul,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x80007057 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zve32x)) {
            break 'rule;
        }
        return Some(Instruction::VSETVL {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xc000707f != 0xc0007057 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let lmul = BitVector::<3>::new((word >> 20) & 0x7);
        let ma = BitVector::<1>::new((word >> 27) & 0x1);
        let sew = BitVector::<3>::new((word >> 23) & 0x7);
        let ta = BitVector::<1>::new((word >> 26) & 0x1);
        let uimm = BitVector::<5>::new((word >> 15) & 0x1f);
        let vtr = BitVector::<2>::new((word >> 28) & 0x3);
        if !(is_extension_enabled(ctx, Extension::Ext_Zve32x)) {
            break 'rule;
        }
        return Some(Instruction::VSETIVLI {
            vtr: BitVector::<3>::new(vtr.val | (0x0 << 2)),
            ma: ma,
            ta: ta,
            sew: sew,
            lmul: lmul,
            uimm: uimm,
            rd: rd,
        });
    }
    'rule: {
        if word & 0x707f != 0x57 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_vvfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || ((is_extension_enabled(ctx, Extension::Ext_Zve64x))
                && (((funct6 == vvfunct6::VV_VSMUL)
                    && ((is_extension_supported(ctx, Extension::Ext_V))
                        && (is_extension_enabled(ctx, Extension::Ext_Zvl128b))))
                    || (!(funct6 == vvfunct6::VV_VSMUL)))))
        {
            break 'rule;
        }
        return Some(Instruction::VVTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x57 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_nvsfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::NVSTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x57 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_nvfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::NVTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x5c000057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::MASKTYPEV {
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0x5e000057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::MOVETYPEV { vs1: vs1, vd: vd });
    }
    'rule: {
        if word & 0x707f != 0x4057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_vxfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || ((is_extension_enabled(ctx, Extension::Ext_Zve64x))
                && (((funct6 == vxfunct6::VX_VSMUL)
                    && ((is_extension_supported(ctx, Extension::Ext_V))
                        && (is_extension_enabled(ctx, Extension::Ext_Zvl128b))))
                    || (!(funct6 == vxfunct6::VX_VSMUL)))))
        {
            break 'rule;
        }
        return Some(Instruction::VXTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x4057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_nxsfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::NXSTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x4057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_nxfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::NXTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x4057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_vxsgfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VXSG {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x5c004057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::MASKTYPEX {
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0x5e004057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::MOVETYPEX { rs1: rs1, vd: vd });
    }
    'rule: {
        if word & 0x707f != 0x3057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_vifunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let simm = BitVector::<5>::new((word >> 15) & 0x1f);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VITYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            simm: simm,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x3057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_nisfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let uimm = BitVector::<5>::new((word >> 15) & 0x1f);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::NISTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            uimm: uimm,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x3057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_nifunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let uimm = BitVector::<5>::new((word >> 15) & 0x1f);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::NITYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            uimm: uimm,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x3057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_visgfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let simm = BitVector::<5>::new((word >> 15) & 0x1f);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VISG {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            simm: simm,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x5c003057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let simm = BitVector::<5>::new((word >> 15) & 0x1f);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::MASKTYPEI {
            vs2: vs2,
            simm: simm,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0x5e003057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let simm = BitVector::<5>::new((word >> 15) & 0x1f);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::MOVETYPEI { vd: vd, simm: simm });
    }
    'rule: {
        if word & 0xfe00707f != 0x9e003057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let Some(nreg) = encdec_nreg((word >> 15) & 0x1f) else {
            break 'rule;
        };
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VMVRTYPE {
            vs2: vs2,
            nreg: nreg,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x2057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_mvvfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || ((is_extension_enabled(ctx, Extension::Ext_Zve64x))
                && (((funct6 == mvvfunct6::MVV_VMULH)
                    && ((is_extension_supported(ctx, Extension::Ext_V))
                        && (is_extension_enabled(ctx, Extension::Ext_Zvl128b))))
                    || ((funct6 == mvvfunct6::MVV_VMULHU)
                        && ((is_extension_supported(ctx, Extension::Ext_V))
                            && (is_extension_enabled(ctx, Extension::Ext_Zvl128b))))
                    || ((funct6 == mvvfunct6::MVV_VMULHSU)
                        && ((is_extension_supported(ctx, Extension::Ext_V))
                            && (is_extension_enabled(ctx, Extension::Ext_Zvl128b))))
                    || (!((funct6 == mvvfunct6::MVV_VMULH)
                        || (funct6 == mvvfunct6::MVV_VMULHU)
                        || (funct6 == mvvfunct6::MVV_VMULHSU))))))
        {
            break 'rule;
        }
        return Some(Instruction::MVVTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x2057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_mvvmafunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::MVVMATYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x2057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_wvvfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::WVVTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x2057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_wvfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::WVTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x2057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_wmvvfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::WMVVTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x48002057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let Some(funct6) = vext_vs1((word >> 15) & 0x1f) else {
            break 'rule;
        };
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VEXTTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfe0ff07f != 0x42002057 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VMVXS { vs2: vs2, rd: rd });
    }
    'rule: {
        if word & 0xfe00707f != 0x5e002057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::MVVCOMPRESS {
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x6057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_mvxfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || ((is_extension_enabled(ctx, Extension::Ext_Zve64x))
                && (((funct6 == mvxfunct6::MVX_VMULH)
                    && ((is_extension_supported(ctx, Extension::Ext_V))
                        && (is_extension_enabled(ctx, Extension::Ext_Zvl128b))))
                    || ((funct6 == mvxfunct6::MVX_VMULHU)
                        && ((is_extension_supported(ctx, Extension::Ext_V))
                            && (is_extension_enabled(ctx, Extension::Ext_Zvl128b))))
                    || ((funct6 == mvxfunct6::MVX_VMULHSU)
                        && ((is_extension_supported(ctx, Extension::Ext_V))
                            && (is_extension_enabled(ctx, Extension::Ext_Zvl128b))))
                    || (!((funct6 == mvxfunct6::MVX_VMULH)
                        || (funct6 == mvxfunct6::MVX_VMULHU)
                        || (funct6 == mvxfunct6::MVX_VMULHSU))))))
        {
            break 'rule;
        }
        return Some(Instruction::MVXTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x6057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_mvxmafunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::MVXMATYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x6057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_wvxfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::WVXTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x6057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_wxfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::WXTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x6057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_wmvxfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::WMVXTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0x42006057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VMVSX { rs1: rs1, vd: vd });
    }
    'rule: {
        if word & 0x707f != 0x1057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_fvvfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
            || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
                || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
        {
            break 'rule;
        }
        return Some(Instruction::FVVTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x1057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_fvvmafunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
            || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
                || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
        {
            break 'rule;
        }
        return Some(Instruction::FVVMATYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x1057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_fwvvfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64d)))
        {
            break 'rule;
        }
        return Some(Instruction::FWVVTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x1057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_fwvvmafunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64d)))
        {
            break 'rule;
        }
        return Some(Instruction::FWVVMATYPE {
            funct6: funct6,
            vm: vm,
            vs1: vs1,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x1057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_fwvfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64d)))
        {
            break 'rule;
        }
        return Some(Instruction::FWVTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x48001057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let Some(vfunary0) = encdec_vfunary0_vs1((word >> 15) & 0x1f) else {
            break 'rule;
        };
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
            || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
                || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
        {
            break 'rule;
        }
        return Some(Instruction::VFUNARY0 {
            vm: vm,
            vs2: vs2,
            vfunary0: vfunary0,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x48001057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let Some(vfwunary0) = encdec_vfwunary0_vs1((word >> 15) & 0x1f) else {
            break 'rule;
        };
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(((vfwunary0 == vfwunary0::FWV_CVT_F_F)
            && ((is_extension_enabled(ctx, Extension::Ext_Zvfhmin))
                || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
            || ((vfwunary0 == vfwunary0::FWV_CVT_F_XU)
                && ((is_extension_enabled(ctx, Extension::Ext_Zvfh))
                    || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
                        || (is_extension_enabled(ctx, Extension::Ext_Zve64d)))))
            || ((vfwunary0 == vfwunary0::FWV_CVT_F_X)
                && ((is_extension_enabled(ctx, Extension::Ext_Zvfh))
                    || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
                        || (is_extension_enabled(ctx, Extension::Ext_Zve64d)))))
            || ((!((vfwunary0 == vfwunary0::FWV_CVT_F_F)
                || (vfwunary0 == vfwunary0::FWV_CVT_F_XU)
                || (vfwunary0 == vfwunary0::FWV_CVT_F_X)))
                && ((is_extension_enabled(ctx, Extension::Ext_Zvfh))
                    || (is_extension_enabled(ctx, Extension::Ext_Zve64f)))))
        {
            break 'rule;
        }
        return Some(Instruction::VFWUNARY0 {
            vm: vm,
            vs2: vs2,
            vfwunary0: vfwunary0,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x48001057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let Some(vfnunary0) = encdec_vfnunary0_vs1((word >> 15) & 0x1f) else {
            break 'rule;
        };
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(((vfnunary0 == vfnunary0::FNV_CVT_F_F)
            && ((is_extension_enabled(ctx, Extension::Ext_Zvfhmin))
                || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
            || ((vfnunary0 == vfnunary0::FNV_CVT_ROD_F_F)
                && ((is_extension_enabled(ctx, Extension::Ext_Zvfh))
                    || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
            || ((vfnunary0 == vfnunary0::FNV_CVT_F_XU)
                && ((is_extension_enabled(ctx, Extension::Ext_Zvfh))
                    || (is_extension_enabled(ctx, Extension::Ext_Zve64f))))
            || ((vfnunary0 == vfnunary0::FNV_CVT_F_X)
                && ((is_extension_enabled(ctx, Extension::Ext_Zvfh))
                    || (is_extension_enabled(ctx, Extension::Ext_Zve64f))))
            || ((!((vfnunary0 == vfnunary0::FNV_CVT_F_F)
                || (vfnunary0 == vfnunary0::FNV_CVT_ROD_F_F)
                || (vfnunary0 == vfnunary0::FNV_CVT_F_XU)
                || (vfnunary0 == vfnunary0::FNV_CVT_F_X)))
                && ((is_extension_enabled(ctx, Extension::Ext_Zvfh))
                    || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
                        || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))))
        {
            break 'rule;
        }
        return Some(Instruction::VFNUNARY0 {
            vm: vm,
            vs2: vs2,
            vfnunary0: vfnunary0,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x4c001057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let Some(vfunary1) = encdec_vfunary1_vs1((word >> 15) & 0x1f) else {
            break 'rule;
        };
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
            || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
                || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
        {
            break 'rule;
        }
        return Some(Instruction::VFUNARY1 {
            vm: vm,
            vs2: vs2,
            vfunary1: vfunary1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfe0ff07f != 0x42001057 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
            || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
                || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
        {
            break 'rule;
        }
        return Some(Instruction::VFMVFS { vs2: vs2, rd: rd });
    }
    'rule: {
        if word & 0x707f != 0x5057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_fvffunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
            || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
                || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
        {
            break 'rule;
        }
        return Some(Instruction::FVFTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x5057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_fvfmafunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
            || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
                || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
        {
            break 'rule;
        }
        return Some(Instruction::FVFMATYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x5057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_fwvffunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64d)))
        {
            break 'rule;
        }
        return Some(Instruction::FWVFTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x5057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_fwvfmafunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64d)))
        {
            break 'rule;
        }
        return Some(Instruction::FWVFMATYPE {
            funct6: funct6,
            vm: vm,
            rs1: rs1,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x5057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_fwffunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64d)))
        {
            break 'rule;
        }
        return Some(Instruction::FWFTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x5c005057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
            || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
                || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
        {
            break 'rule;
        }
        return Some(Instruction::VFMERGE {
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0x5e005057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
            || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
                || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
        {
            break 'rule;
        }
        return Some(Instruction::VFMV { rs1: rs1, vd: vd });
    }
    'rule: {
        if word & 0xfff0707f != 0x42005057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
            || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
                || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
        {
            break 'rule;
        }
        return Some(Instruction::VFMVSF { rs1: rs1, vd: vd });
    }
    'rule: {
        if word & 0x1df0007f != 0x7 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let Some(width) = encdec_vlewidth((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let Some(nf) = encdec_nfields((word >> 29) & 0x7) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VLSEGTYPE {
            nf: nf,
            vm: vm,
            rs1: rs1,
            width: width,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x1df0007f != 0x1000007 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let Some(width) = encdec_vlewidth((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let Some(nf) = encdec_nfields((word >> 29) & 0x7) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VLSEGFFTYPE {
            nf: nf,
            vm: vm,
            rs1: rs1,
            width: width,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x1df0007f != 0x27 {
            break 'rule;
        }
        let vs3 = vregidx(((word >> 7) & 0x1f) as u8);
        let Some(width) = encdec_vlewidth((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let Some(nf) = encdec_nfields((word >> 29) & 0x7) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VSSEGTYPE {
            nf: nf,
            vm: vm,
            rs1: rs1,
            width: width,
            vs3: vs3,
        });
    }
    'rule: {
        if word & 0x1c00007f != 0x8000007 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let Some(width) = encdec_vlewidth((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        let Some(nf) = encdec_nfields((word >> 29) & 0x7) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VLSSEGTYPE {
            nf: nf,
            vm: vm,
            rs2: rs2,
            rs1: rs1,
            width: width,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x1c00007f != 0x8000027 {
            break 'rule;
        }
        let vs3 = vregidx(((word >> 7) & 0x1f) as u8);
        let Some(width) = encdec_vlewidth((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        let Some(nf) = encdec_nfields((word >> 29) & 0x7) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VSSSEGTYPE {
            nf: nf,
            vm: vm,
            rs2: rs2,
            rs1: rs1,
            width: width,
            vs3: vs3,
        });
    }
    'rule: {
        if word & 0x1000007f != 0x7 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let Some(width) = encdec_vlewidth((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(mop) = encdec_indexed_mop((word >> 26) & 0x3) else {
            break 'rule;
        };
        let Some(nf) = encdec_nfields((word >> 29) & 0x7) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zve32x)) {
            break 'rule;
        }
        return Some(Instruction::VLXSEGTYPE {
            nf: nf,
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            width: width,
            vd: vd,
            mop: mop,
        });
    }
    'rule: {
        if word & 0x1000007f != 0x27 {
            break 'rule;
        }
        let vs3 = vregidx(((word >> 7) & 0x1f) as u8);
        let Some(width) = encdec_vlewidth((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(mop) = encdec_indexed_mop((word >> 26) & 0x3) else {
            break 'rule;
        };
        let Some(nf) = encdec_nfields((word >> 29) & 0x7) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zve32x)) {
            break 'rule;
        }
        return Some(Instruction::VSXSEGTYPE {
            nf: nf,
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            width: width,
            vs3: vs3,
            mop: mop,
        });
    }
    'rule: {
        if word & 0x1ff0007f != 0x2800007 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let Some(width) = encdec_vlewidth((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let Some(nf) = encdec_nfields_pow2((word >> 29) & 0x7) else {
            break 'rule;
        };
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VLRETYPE {
            nf: nf,
            rs1: rs1,
            width: width,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x1ff0707f != 0x2800027 {
            break 'rule;
        }
        let vs3 = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let Some(nf) = encdec_nfields_pow2((word >> 29) & 0x7) else {
            break 'rule;
        };
        if !(is_extension_enabled(ctx, Extension::Ext_Zve32x)) {
            break 'rule;
        }
        return Some(Instruction::VSRETYPE {
            nf: nf,
            rs1: rs1,
            vs3: vs3,
        });
    }
    'rule: {
        if word & 0xfff07000 != 0x2b00000 {
            break 'rule;
        }
        let Some(op) = encdec_lsop(word & 0x7f) else {
            break 'rule;
        };
        let vd_or_vs3 = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zve32x)) {
            break 'rule;
        }
        return Some(Instruction::VMTYPE {
            rs1: rs1,
            vd_or_vs3: vd_or_vs3,
            op: op,
        });
    }
    'rule: {
        if word & 0x200707f != 0x2002057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_mmfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::MMTYPE {
            funct6: funct6,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc0ff07f != 0x40082057 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VCPOP_M {
            vm: vm,
            vs2: vs2,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfc0ff07f != 0x4008a057 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VFIRST_M {
            vm: vm,
            vs2: vs2,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfc0ff07f != 0x5000a057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VMSBF_M {
            vm: vm,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc0ff07f != 0x5001a057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VMSIF_M {
            vm: vm,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc0ff07f != 0x50012057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VMSOF_M {
            vm: vm,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc0ff07f != 0x50082057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VIOTA_M {
            vm: vm,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfdfff07f != 0x5008a057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VID_V { vm: vm, vd: vd });
    }
    'rule: {
        if word & 0x200707f != 0x57 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_vvmfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VVMTYPE {
            funct6: funct6,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x200707f != 0x2000057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_vvmcfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VVMCTYPE {
            funct6: funct6,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x200707f != 0x57 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_vvmsfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VVMSTYPE {
            funct6: funct6,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x57 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_vvcmpfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VVCMPTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x200707f != 0x4057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_vxmfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VXMTYPE {
            funct6: funct6,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x200707f != 0x2004057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_vxmcfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VXMCTYPE {
            funct6: funct6,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x200707f != 0x4057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_vxmsfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VXMSTYPE {
            funct6: funct6,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x4057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_vxcmpfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VXCMPTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x200707f != 0x3057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_vimfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let simm = BitVector::<5>::new((word >> 15) & 0x1f);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VIMTYPE {
            funct6: funct6,
            vs2: vs2,
            simm: simm,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x200707f != 0x2003057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_vimcfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let simm = BitVector::<5>::new((word >> 15) & 0x1f);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VIMCTYPE {
            funct6: funct6,
            vs2: vs2,
            simm: simm,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x200707f != 0x3057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_vimsfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let simm = BitVector::<5>::new((word >> 15) & 0x1f);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VIMSTYPE {
            funct6: funct6,
            vs2: vs2,
            simm: simm,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x3057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_vicmpfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let simm = BitVector::<5>::new((word >> 15) & 0x1f);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::VICMPTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            simm: simm,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x1057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_fvvmfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
            || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
                || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
        {
            break 'rule;
        }
        return Some(Instruction::FVVMTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x5057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_fvfmfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
            || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
                || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
        {
            break 'rule;
        }
        return Some(Instruction::FVFMTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x57 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_rivvfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::RIVVTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x2057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_rmvvfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
        {
            break 'rule;
        }
        return Some(Instruction::RMVVTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x1057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_rfvvfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
            || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
                || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
        {
            break 'rule;
        }
        return Some(Instruction::RFVVTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x1057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_rfwvvfunct6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64d)))
        {
            break 'rule;
        }
        return Some(Instruction::RFWVVTYPE {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0x10001013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
            break 'rule;
        }
        return Some(Instruction::SHA256SUM0 { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfff0707f != 0x10101013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
            break 'rule;
        }
        return Some(Instruction::SHA256SUM1 { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfff0707f != 0x10201013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
            break 'rule;
        }
        return Some(Instruction::SHA256SIG0 { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfff0707f != 0x10301013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
            break 'rule;
        }
        return Some(Instruction::SHA256SIG1 { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0x3e00707f != 0x26000033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        let bs = BitVector::<2>::new((word >> 30) & 0x3);
        if !(is_extension_enabled(ctx, Extension::Ext_Zkne)) {
            break 'rule;
        }
        if !(ctx.is_32bit()) {
            break 'rule;
        }
        return Some(Instruction::AES32ESMI {
            bs: bs,
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0x3e00707f != 0x22000033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        let bs = BitVector::<2>::new((word >> 30) & 0x3);
        if !(is_extension_enabled(ctx, Extension::Ext_Zkne)) {
            break 'rule;
        }
        if !(ctx.is_32bit()) {
            break 'rule;
        }
        return Some(Instruction::AES32ESI {
            bs: bs,
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0x3e00707f != 0x2e000033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        let bs = BitVector::<2>::new((word >> 30) & 0x3);
        if !(is_extension_enabled(ctx, Extension::Ext_Zknd)) {
            break 'rule;
        }
        if !(ctx.is_32bit()) {
            break 'rule;
        }
        return Some(Instruction::AES32DSMI {
            bs: bs,
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0x3e00707f != 0x2a000033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        let bs = BitVector::<2>::new((word >> 30) & 0x3);
        if !(is_extension_enabled(ctx, Extension::Ext_Zknd)) {
            break 'rule;
        }
        if !(ctx.is_32bit()) {
            break 'rule;
        }
        return Some(Instruction::AES32DSI {
            bs: bs,
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x50000033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
            break 'rule;
        }
        if !(ctx.is_32bit()) {
            break 'rule;
        }
        return Some(Instruction::SHA512SUM0R {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x52000033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
            break 'rule;
        }
        if !(ctx.is_32bit()) {
            break 'rule;
        }
        return Some(Instruction::SHA512SUM1R {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x54000033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
            break 'rule;
        }
        if !(ctx.is_32bit()) {
            break 'rule;
        }
        return Some(Instruction::SHA512SIG0L {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x5c000033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
            break 'rule;
        }
        if !(ctx.is_32bit()) {
            break 'rule;
        }
        return Some(Instruction::SHA512SIG0H {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x56000033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
            break 'rule;
        }
        if !(ctx.is_32bit()) {
            break 'rule;
        }
        return Some(Instruction::SHA512SIG1L {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x5e000033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
            break 'rule;
        }
        if !(ctx.is_32bit()) {
            break 'rule;
        }
        return Some(Instruction::SHA512SIG1H {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xff00707f != 0x31001013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rnum = BitVector::<4>::new((word >> 20) & 0xf);
        if !((is_extension_enabled(ctx, Extension::Ext_Zkne))
            || (is_extension_enabled(ctx, Extension::Ext_Zknd)))
        {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        if !(rnum.val < 11) {
            break 'rule;
        }
        return Some(Instruction::AES64KS1I {
            rnum: rnum,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0x30001013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zknd)) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::AES64IM { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfe00707f != 0x7e000033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zkne))
            || (is_extension_enabled(ctx, Extension::Ext_Zknd)))
        {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::AES64KS2 {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x36000033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zkne)) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::AES64ESM {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x32000033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zkne)) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::AES64ES {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x3e000033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zknd)) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::AES64DSM {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x3a000033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zknd)) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::AES64DS {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0x10401013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::SHA512SUM0 { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfff0707f != 0x10501013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::SHA512SUM1 { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfff0707f != 0x10601013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::SHA512SIG0 { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfff0707f != 0x10701013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::SHA512SIG1 { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfff0707f != 0x10801013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zksh)) {
            break 'rule;
        }
        return Some(Instruction::SM3P0 { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfff0707f != 0x10901013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zksh)) {
            break 'rule;
        }
        return Some(Instruction::SM3P1 { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0x3e00707f != 0x30000033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        let bs = BitVector::<2>::new((word >> 30) & 0x3);
        if !(is_extension_enabled(ctx, Extension::Ext_Zksed)) {
            break 'rule;
        }
        return Some(Instruction::SM4ED {
            bs: bs,
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0x3e00707f != 0x34000033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        let bs = BitVector::<2>::new((word >> 30) & 0x3);
        if !(is_extension_enabled(ctx, Extension::Ext_Zksed)) {
            break 'rule;
        }
        return Some(Instruction::SM4KS {
            bs: bs,
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x8004033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbkb)) {
            break 'rule;
        }
        return Some(Instruction::ZBKB_RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: brop_zbkb::PACK,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x8007033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbkb)) {
            break 'rule;
        }
        return Some(Instruction::ZBKB_RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: brop_zbkb::PACKH,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x800403b {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbkb)) {
            break 'rule;
        }
        if !(ctx.is_64bit()) {
            break 'rule;
        }
        return Some(Instruction::ZBKB_PACKW {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfff0707f != 0x8f01013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbkb)) {
            break 'rule;
        }
        if !(ctx.is_32bit()) {
            break 'rule;
        }
        return Some(Instruction::ZIP { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfff0707f != 0x8f05013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbkb)) {
            break 'rule;
        }
        if !(ctx.is_32bit()) {
            break 'rule;
        }
        return Some(Instruction::UNZIP { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfff0707f != 0x68705013 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbkb)) {
            break 'rule;
        }
        return Some(Instruction::BREV8 { rs1: rs1, rd: rd });
    }
    'rule: {
        if word & 0xfe00707f != 0x28004033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbkx)) {
            break 'rule;
        }
        return Some(Instruction::XPERM8 {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x28002033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zbkx)) {
            break 'rule;
        }
        return Some(Instruction::XPERM4 {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x4000057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvkb)) {
            break 'rule;
        }
        return Some(Instruction::VANDN_VV {
            vm: vm,
            vs1: vs1,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x4004057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvkb)) {
            break 'rule;
        }
        return Some(Instruction::VANDN_VX {
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc0ff07f != 0x48052057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvbb)) {
            break 'rule;
        }
        return Some(Instruction::VBREV_V {
            vm: vm,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc0ff07f != 0x48042057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvkb)) {
            break 'rule;
        }
        return Some(Instruction::VBREV8_V {
            vm: vm,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc0ff07f != 0x4804a057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvkb)) {
            break 'rule;
        }
        return Some(Instruction::VREV8_V {
            vm: vm,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc0ff07f != 0x48062057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvbb)) {
            break 'rule;
        }
        return Some(Instruction::VCLZ_V {
            vm: vm,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc0ff07f != 0x4806a057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvbb)) {
            break 'rule;
        }
        return Some(Instruction::VCTZ_V {
            vm: vm,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc0ff07f != 0x48072057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvbb)) {
            break 'rule;
        }
        return Some(Instruction::VCPOP_V {
            vm: vm,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x54000057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvkb)) {
            break 'rule;
        }
        return Some(Instruction::VROL_VV {
            vm: vm,
            vs1: vs1,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x54004057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvkb)) {
            break 'rule;
        }
        return Some(Instruction::VROL_VX {
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x50000057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvkb)) {
            break 'rule;
        }
        return Some(Instruction::VROR_VV {
            vm: vm,
            vs1: vs1,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x50004057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvkb)) {
            break 'rule;
        }
        return Some(Instruction::VROR_VX {
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xf800707f != 0x50003057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let uimm = BitVector::<6>::new(((word >> 15) & 0x1f) | (((word >> 26) & 0x1) << 5));
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvkb)) {
            break 'rule;
        }
        return Some(Instruction::VROR_VI {
            vm: vm,
            vs2: vs2,
            uimm: uimm,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0xd4000057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvbb)) {
            break 'rule;
        }
        return Some(Instruction::VWSLL_VV {
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0xd4004057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvbb)) {
            break 'rule;
        }
        return Some(Instruction::VWSLL_VX {
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0xd4003057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let uimm = BitVector::<5>::new((word >> 15) & 0x1f);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvbb)) {
            break 'rule;
        }
        return Some(Instruction::VWSLL_VI {
            vm: vm,
            vs2: vs2,
            uimm: uimm,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x30002057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvbc)) {
            break 'rule;
        }
        return Some(Instruction::VCLMUL_VV {
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x30006057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvbc)) {
            break 'rule;
        }
        return Some(Instruction::VCLMUL_VX {
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x34002057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvbc)) {
            break 'rule;
        }
        return Some(Instruction::VCLMULH_VV {
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0x34006057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvbc)) {
            break 'rule;
        }
        return Some(Instruction::VCLMULH_VX {
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xb2002077 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvkg)) {
            break 'rule;
        }
        return Some(Instruction::VGHSH_VV {
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfe0ff07f != 0xa208a077 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvkg)) {
            break 'rule;
        }
        return Some(Instruction::VGMUL_VV { vs2: vs2, vd: vd });
    }
    'rule: {
        if word & 0x20ff07f != 0x200a077 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_vaesdf((word >> 26) & 0x3f) else {
            break 'rule;
        };
        if !(is_extension_enabled(ctx, Extension::Ext_Zvkned)) {
            break 'rule;
        }
        return Some(Instruction::VAESDF {
            funct6: funct6,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x20ff07f != 0x2002077 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_vaesdm((word >> 26) & 0x3f) else {
            break 'rule;
        };
        if !(is_extension_enabled(ctx, Extension::Ext_Zvkned)) {
            break 'rule;
        }
        return Some(Instruction::VAESDM {
            funct6: funct6,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x20ff07f != 0x201a077 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_vaesef((word >> 26) & 0x3f) else {
            break 'rule;
        };
        if !(is_extension_enabled(ctx, Extension::Ext_Zvkned)) {
            break 'rule;
        }
        return Some(Instruction::VAESEF {
            funct6: funct6,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x20ff07f != 0x2012077 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_vaesem((word >> 26) & 0x3f) else {
            break 'rule;
        };
        if !(is_extension_enabled(ctx, Extension::Ext_Zvkned)) {
            break 'rule;
        }
        return Some(Instruction::VAESEM {
            funct6: funct6,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x8a002077 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let rnd = BitVector::<5>::new((word >> 15) & 0x1f);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvkned)) {
            break 'rule;
        }
        return Some(Instruction::VAESKF1_VI {
            vs2: vs2,
            rnd: rnd,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xaa002077 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let rnd = BitVector::<5>::new((word >> 15) & 0x1f);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvkned)) {
            break 'rule;
        }
        return Some(Instruction::VAESKF2_VI {
            vs2: vs2,
            rnd: rnd,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfe0ff07f != 0xa603a077 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvkned)) {
            break 'rule;
        }
        return Some(Instruction::VAESZ_VS { vs2: vs2, vd: vd });
    }
    'rule: {
        if word & 0xfe00707f != 0x86002077 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let uimm = BitVector::<5>::new((word >> 15) & 0x1f);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvksed)) {
            break 'rule;
        }
        return Some(Instruction::VSM4K_VI {
            vs2: vs2,
            uimm: uimm,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfe0ff07f != 0xa2082077 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvksed)) {
            break 'rule;
        }
        return Some(Instruction::ZVKSM4RTYPE {
            funct6: zvk_vsm4r_funct6::ZVK_VSM4R_VV,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfe0ff07f != 0xa6082077 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvksed)) {
            break 'rule;
        }
        return Some(Instruction::ZVKSM4RTYPE {
            funct6: zvk_vsm4r_funct6::ZVK_VSM4R_VS,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xb6002077 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        if !((is_extension_enabled(ctx, Extension::Ext_Zvknha))
            || (is_extension_enabled(ctx, Extension::Ext_Zvknhb)))
        {
            break 'rule;
        }
        return Some(Instruction::VSHA2MS_VV {
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x200707f != 0x2002077 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_vsha2((word >> 26) & 0x3f) else {
            break 'rule;
        };
        if !((is_extension_enabled(ctx, Extension::Ext_Zvknha))
            || (is_extension_enabled(ctx, Extension::Ext_Zvknhb)))
        {
            break 'rule;
        }
        return Some(Instruction::ZVKSHA2TYPE {
            funct6: funct6,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0x82002077 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvksh)) {
            break 'rule;
        }
        return Some(Instruction::VSM3ME_VV {
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfe00707f != 0xae002077 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let uimm = BitVector::<5>::new((word >> 15) & 0x1f);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvksh)) {
            break 'rule;
        }
        return Some(Instruction::VSM3C_VI {
            vs2: vs2,
            uimm: uimm,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x2057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_zvabd_vabd_func6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvabd)) {
            break 'rule;
        }
        return Some(Instruction::ZVABD_VV {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x6057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_zvabd_vabd_func6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvabd)) {
            break 'rule;
        }
        return Some(Instruction::ZVABD_VX {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x57 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_zvabd_vwabda_func6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvabd)) {
            break 'rule;
        }
        return Some(Instruction::ZVWABDA_VV {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x707f != 0x4057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let Some(funct6) = encdec_zvabd_vwabda_func6((word >> 26) & 0x3f) else {
            break 'rule;
        };
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvabd)) {
            break 'rule;
        }
        return Some(Instruction::ZVWABDA_VX {
            funct6: funct6,
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0x407f != 0x73 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(op) = encdec_csrop((word >> 12) & 0x3) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let csr = BitVector::<12>::new((word >> 20) & 0xfff);
        if !(is_extension_enabled(ctx, Extension::Ext_Zicsr)) {
            break 'rule;
        }
        return Some(Instruction::CSRReg {
            csr: csr,
            rs1: rs1,
            rd: rd,
            op: op,
        });
    }
    'rule: {
        if word & 0x407f != 0x4073 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(op) = encdec_csrop((word >> 12) & 0x3) else {
            break 'rule;
        };
        let csr = BitVector::<12>::new((word >> 20) & 0xfff);
        let imm = BitVector::<5>::new((word >> 15) & 0x1f);
        if !(is_extension_enabled(ctx, Extension::Ext_Zicsr)) {
            break 'rule;
        }
        return Some(Instruction::CSRImm {
            csr: csr,
            imm: imm,
            rd: rd,
            op: op,
        });
    }
    'rule: {
        if word & 0xfe007fff != 0x16000073 {
            break 'rule;
        }
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Svinval)) {
            break 'rule;
        }
        return Some(Instruction::SINVAL_VMA { rs1: rs1, rs2: rs2 });
    }
    'rule: {
        if word & 0xffffffff != 0x18000073 {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Svinval)) {
            break 'rule;
        }
        return Some(Instruction::SFENCE_W_INVAL);
    }
    'rule: {
        if word & 0xffffffff != 0x18100073 {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Svinval)) {
            break 'rule;
        }
        return Some(Instruction::SFENCE_INVAL_IR);
    }
    'rule: {
        if word & 0xfe007fff != 0x26000073 {
            break 'rule;
        }
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Svinval)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_H)) {
            break 'rule;
        }
        return Some(Instruction::HINVAL_VVMA { rs1: rs1, rs2: rs2 });
    }
    'rule: {
        if word & 0xfe007fff != 0x66000073 {
            break 'rule;
        }
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Svinval)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_H)) {
            break 'rule;
        }
        return Some(Instruction::HINVAL_GVMA { rs1: rs1, rs2: rs2 });
    }
    'rule: {
        if word & 0xfffff != 0x73 {
            break 'rule;
        }
        let Some(op) = encdec_wrsop((word >> 20) & 0xfff) else {
            break 'rule;
        };
        if !(is_extension_enabled(ctx, Extension::Ext_Zawrs)) {
            break 'rule;
        }
        return Some(Instruction::WRS { op: op });
    }
    'rule: {
        if word & 0xfe0fffff != 0xce004073 {
            break 'rule;
        }
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !((rs2 == ra) || (rs2 == t0)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zicfiss)) {
            break 'rule;
        }
        return Some(Instruction::SSPUSH { rs2: rs2 });
    }
    'rule: {
        if word & 0xfff07fff != 0xcdc04073 {
            break 'rule;
        }
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !((rs1 == ra) || (rs1 == t0)) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zicfiss)) {
            break 'rule;
        }
        return Some(Instruction::SSPOPCHK { rs1: rs1 });
    }
    'rule: {
        if word & 0xfffff07f != 0xcdc04073 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zicfiss)) {
            break 'rule;
        }
        return Some(Instruction::SSRDP { rd: rd });
    }
    'rule: {
        if word & 0xf800407f != 0x4800002f {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(width) = width_enc((word >> 12) & 0x3) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        let Some(rl) = bool_bit((word >> 25) & 0x1) else {
            break 'rule;
        };
        let Some(aq) = bool_bit((word >> 26) & 0x1) else {
            break 'rule;
        };
        if !((width == 4) || ((ctx.is_64bit()) && (width == 8))) {
            break 'rule;
        }
        if !(is_extension_enabled(ctx, Extension::Ext_Zicfiss)) {
            break 'rule;
        }
        return Some(Instruction::SSAMOSWAP {
            aq: aq,
            rl: rl,
            rs2: rs2,
            rs1: rs1,
            width: width,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfe00007f != 0xe000033 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(op) = encdec_zicondop((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zicond)) {
            break 'rule;
        }
        return Some(Instruction::ZICOND_RTYPE {
            rs2: rs2,
            rs1: rs1,
            rd: rd,
            op: op,
        });
    }
    'rule: {
        if word & 0x7fff != 0x200f {
            break 'rule;
        }
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let Some(cbop) = encdec_cbop((word >> 20) & 0xfff) else {
            break 'rule;
        };
        if !(is_extension_enabled(ctx, Extension::Ext_Zicbom)) {
            break 'rule;
        }
        return Some(Instruction::ZICBOM {
            cbop: cbop,
            rs1: rs1,
        });
    }
    'rule: {
        if word & 0x7f != 0x63 {
            break 'rule;
        }
        let Some(op) = encdec_biop((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let cimm = BitVector::<5>::new((word >> 20) & 0x1f);
        let imm = BitVector::<12>::new(
            (((word >> 7) & 0x1) << 10)
                | ((word >> 8) & 0xf)
                | (((word >> 25) & 0x3f) << 4)
                | (((word >> 31) & 0x1) << 11),
        );
        if !(is_extension_enabled(ctx, Extension::Ext_Zibi)) {
            break 'rule;
        }
        return Some(Instruction::BITYPE {
            imm: BitVector::<13>::new(0x0 | (imm.val << 1)),
            cimm: cimm,
            rs1: rs1,
            op: op,
        });
    }
    'rule: {
        if word & 0xfff07fff != 0x40200f {
            break 'rule;
        }
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zicboz)) {
            break 'rule;
        }
        return Some(Instruction::ZICBOZ { rs1: rs1 });
    }
    'rule: {
        if word & 0x707f != 0x100f {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let funct12 = BitVector::<12>::new((word >> 20) & 0xfff);
        if !(is_extension_enabled(ctx, Extension::Ext_Zifencei)) {
            break 'rule;
        }
        return Some(Instruction::FENCEI {
            funct12: funct12,
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0x600007f != 0x2f {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let Some(width) = width_enc((word >> 12) & 0x3) else {
            break 'rule;
        };
        let Some(is_unsigned) = bool_bit((word >> 14) & 0x1) else {
            break 'rule;
        };
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        let Some(mode) = encdec_zilx_mode((word >> 27) & 0x1f) else {
            break 'rule;
        };
        if !(is_extension_enabled(ctx, Extension::Ext_Zilx)) {
            break 'rule;
        }
        if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
            break 'rule;
        }
        if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
            break 'rule;
        }
        if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
            break 'rule;
        }
        return Some(Instruction::ZILX_LOAD {
            mode: mode,
            rs2: rs2,
            rs1: rs1,
            is_unsigned: is_unsigned,
            width: width,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0x44800053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfbfmin)) {
            break 'rule;
        }
        return Some(Instruction::FCVT_BF16_S {
            rs1: rs1,
            rm: rm,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfff0007f != 0x40600053 {
            break 'rule;
        }
        let rd = fregidx(((word >> 7) & 0x1f) as u8);
        let Some(rm) = encdec_rounding_mode((word >> 12) & 0x7) else {
            break 'rule;
        };
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        if !(is_extension_enabled(ctx, Extension::Ext_Zfbfmin)) {
            break 'rule;
        }
        return Some(Instruction::FCVT_S_BF16 {
            rs1: rs1,
            rm: rm,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xfc0ff07f != 0x480e9057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvfbfmin)) {
            break 'rule;
        }
        return Some(Instruction::VFNCVTBF16_F_F_W {
            vm: vm,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc0ff07f != 0x48069057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvfbfmin)) {
            break 'rule;
        }
        return Some(Instruction::VFWCVTBF16_F_F_V {
            vm: vm,
            vs2: vs2,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0xec001057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let vs1 = vregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvfbfwma)) {
            break 'rule;
        }
        return Some(Instruction::VFWMACCBF16_VV {
            vm: vm,
            vs2: vs2,
            vs1: vs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xfc00707f != 0xec005057 {
            break 'rule;
        }
        let vd = vregidx(((word >> 7) & 0x1f) as u8);
        let rs1 = fregidx(((word >> 15) & 0x1f) as u8);
        let vs2 = vregidx(((word >> 20) & 0x1f) as u8);
        let vm = BitVector::<1>::new((word >> 25) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zvfbfwma)) {
            break 'rule;
        }
        return Some(Instruction::VFWMACCBF16_VF {
            vm: vm,
            vs2: vs2,
            rs1: rs1,
            vd: vd,
        });
    }
    'rule: {
        if word & 0xb3c0707f != 0x81c04073 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let mop_21_20 = BitVector::<2>::new((word >> 20) & 0x3);
        let mop_27_26 = BitVector::<2>::new((word >> 26) & 0x3);
        let mop_30 = BitVector::<1>::new((word >> 30) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zimop)) {
            break 'rule;
        }
        return Some(Instruction::ZIMOP_MOP_R {
            mop: BitVector::<5>::new(mop_21_20.val | (mop_27_26.val << 2) | (mop_30.val << 4)),
            rs1: rs1,
            rd: rd,
        });
    }
    'rule: {
        if word & 0xb200707f != 0x82004073 {
            break 'rule;
        }
        let rd = regidx(((word >> 7) & 0x1f) as u8);
        let rs1 = regidx(((word >> 15) & 0x1f) as u8);
        let rs2 = regidx(((word >> 20) & 0x1f) as u8);
        let mop_27_26 = BitVector::<2>::new((word >> 26) & 0x3);
        let mop_30 = BitVector::<1>::new((word >> 30) & 0x1);
        if !(is_extension_enabled(ctx, Extension::Ext_Zimop)) {
            break 'rule;
        }
        return Some(Instruction::ZIMOP_MOP_RR {
            mop: BitVector::<3>::new(mop_27_26.val | (mop_30.val << 2)),
            rs2: rs2,
            rs1: rs1,
            rd: rd,
        });
    }
    let _ = (word, ctx);
    None
}
fn bool_bit(bits: u32) -> Option<bool> {
    match bits {
        0b1 => Some(true),
        0b0 => Some(false),
        _ => None,
    }
}
fn encdec_amoop(bits: u32) -> Option<amoop> {
    match bits {
        0b1 => Some(amoop::AMOSWAP),
        0b0 => Some(amoop::AMOADD),
        0b100 => Some(amoop::AMOXOR),
        0b1100 => Some(amoop::AMOAND),
        0b1000 => Some(amoop::AMOOR),
        0b10000 => Some(amoop::AMOMIN),
        0b10100 => Some(amoop::AMOMAX),
        0b11000 => Some(amoop::AMOMINU),
        0b11100 => Some(amoop::AMOMAXU),
        0b101 => Some(amoop::AMOCAS),
        _ => None,
    }
}
fn encdec_biop(bits: u32) -> Option<biop> {
    match bits {
        0b10 => Some(biop::BEQI),
        0b11 => Some(biop::BNEI),
        _ => None,
    }
}
fn encdec_bop(bits: u32) -> Option<bop> {
    match bits {
        0b0 => Some(bop::BEQ),
        0b1 => Some(bop::BNE),
        0b100 => Some(bop::BLT),
        0b101 => Some(bop::BGE),
        0b110 => Some(bop::BLTU),
        0b111 => Some(bop::BGEU),
        _ => None,
    }
}
fn encdec_cbop(bits: u32) -> Option<cbop_zicbom> {
    match bits {
        0b1 => Some(cbop_zicbom::CBO_CLEAN),
        0b10 => Some(cbop_zicbom::CBO_FLUSH),
        0b0 => Some(cbop_zicbom::CBO_INVAL),
        _ => None,
    }
}
fn encdec_cbop_zicbop(bits: u32) -> Option<cbop_zicbop> {
    match bits {
        0b0 => Some(cbop_zicbop::PREFETCH_I),
        0b1 => Some(cbop_zicbop::PREFETCH_R),
        0b11 => Some(cbop_zicbop::PREFETCH_W),
        _ => None,
    }
}
fn encdec_csrop(bits: u32) -> Option<csrop> {
    match bits {
        0b1 => Some(csrop::CSRRW),
        0b10 => Some(csrop::CSRRS),
        0b11 => Some(csrop::CSRRC),
        _ => None,
    }
}
fn encdec_fvffunct6(bits: u32) -> Option<fvffunct6> {
    match bits {
        0b0 => Some(fvffunct6::VF_VADD),
        0b10 => Some(fvffunct6::VF_VSUB),
        0b100 => Some(fvffunct6::VF_VMIN),
        0b110 => Some(fvffunct6::VF_VMAX),
        0b1000 => Some(fvffunct6::VF_VSGNJ),
        0b1001 => Some(fvffunct6::VF_VSGNJN),
        0b1010 => Some(fvffunct6::VF_VSGNJX),
        0b1110 => Some(fvffunct6::VF_VSLIDE1UP),
        0b1111 => Some(fvffunct6::VF_VSLIDE1DOWN),
        0b100000 => Some(fvffunct6::VF_VDIV),
        0b100001 => Some(fvffunct6::VF_VRDIV),
        0b100100 => Some(fvffunct6::VF_VMUL),
        0b100111 => Some(fvffunct6::VF_VRSUB),
        _ => None,
    }
}
fn encdec_fvfmafunct6(bits: u32) -> Option<fvfmafunct6> {
    match bits {
        0b101000 => Some(fvfmafunct6::VF_VMADD),
        0b101001 => Some(fvfmafunct6::VF_VNMADD),
        0b101010 => Some(fvfmafunct6::VF_VMSUB),
        0b101011 => Some(fvfmafunct6::VF_VNMSUB),
        0b101100 => Some(fvfmafunct6::VF_VMACC),
        0b101101 => Some(fvfmafunct6::VF_VNMACC),
        0b101110 => Some(fvfmafunct6::VF_VMSAC),
        0b101111 => Some(fvfmafunct6::VF_VNMSAC),
        _ => None,
    }
}
fn encdec_fvfmfunct6(bits: u32) -> Option<fvfmfunct6> {
    match bits {
        0b11000 => Some(fvfmfunct6::VFM_VMFEQ),
        0b11001 => Some(fvfmfunct6::VFM_VMFLE),
        0b11011 => Some(fvfmfunct6::VFM_VMFLT),
        0b11100 => Some(fvfmfunct6::VFM_VMFNE),
        0b11101 => Some(fvfmfunct6::VFM_VMFGT),
        0b11111 => Some(fvfmfunct6::VFM_VMFGE),
        _ => None,
    }
}
fn encdec_fvvfunct6(bits: u32) -> Option<fvvfunct6> {
    match bits {
        0b0 => Some(fvvfunct6::FVV_VADD),
        0b10 => Some(fvvfunct6::FVV_VSUB),
        0b100 => Some(fvvfunct6::FVV_VMIN),
        0b110 => Some(fvvfunct6::FVV_VMAX),
        0b1000 => Some(fvvfunct6::FVV_VSGNJ),
        0b1001 => Some(fvvfunct6::FVV_VSGNJN),
        0b1010 => Some(fvvfunct6::FVV_VSGNJX),
        0b100000 => Some(fvvfunct6::FVV_VDIV),
        0b100100 => Some(fvvfunct6::FVV_VMUL),
        _ => None,
    }
}
fn encdec_fvvmafunct6(bits: u32) -> Option<fvvmafunct6> {
    match bits {
        0b101000 => Some(fvvmafunct6::FVV_VMADD),
        0b101001 => Some(fvvmafunct6::FVV_VNMADD),
        0b101010 => Some(fvvmafunct6::FVV_VMSUB),
        0b101011 => Some(fvvmafunct6::FVV_VNMSUB),
        0b101100 => Some(fvvmafunct6::FVV_VMACC),
        0b101101 => Some(fvvmafunct6::FVV_VNMACC),
        0b101110 => Some(fvvmafunct6::FVV_VMSAC),
        0b101111 => Some(fvvmafunct6::FVV_VNMSAC),
        _ => None,
    }
}
fn encdec_fvvmfunct6(bits: u32) -> Option<fvvmfunct6> {
    match bits {
        0b11000 => Some(fvvmfunct6::FVVM_VMFEQ),
        0b11001 => Some(fvvmfunct6::FVVM_VMFLE),
        0b11011 => Some(fvvmfunct6::FVVM_VMFLT),
        0b11100 => Some(fvvmfunct6::FVVM_VMFNE),
        _ => None,
    }
}
fn encdec_fwffunct6(bits: u32) -> Option<fwffunct6> {
    match bits {
        0b110100 => Some(fwffunct6::FWF_VADD),
        0b110110 => Some(fwffunct6::FWF_VSUB),
        _ => None,
    }
}
fn encdec_fwvffunct6(bits: u32) -> Option<fwvffunct6> {
    match bits {
        0b110000 => Some(fwvffunct6::FWVF_VADD),
        0b110010 => Some(fwvffunct6::FWVF_VSUB),
        0b111000 => Some(fwvffunct6::FWVF_VMUL),
        _ => None,
    }
}
fn encdec_fwvfmafunct6(bits: u32) -> Option<fwvfmafunct6> {
    match bits {
        0b111100 => Some(fwvfmafunct6::FWVF_VMACC),
        0b111101 => Some(fwvfmafunct6::FWVF_VNMACC),
        0b111110 => Some(fwvfmafunct6::FWVF_VMSAC),
        0b111111 => Some(fwvfmafunct6::FWVF_VNMSAC),
        _ => None,
    }
}
fn encdec_fwvfunct6(bits: u32) -> Option<fwvfunct6> {
    match bits {
        0b110100 => Some(fwvfunct6::FWV_VADD),
        0b110110 => Some(fwvfunct6::FWV_VSUB),
        _ => None,
    }
}
fn encdec_fwvvfunct6(bits: u32) -> Option<fwvvfunct6> {
    match bits {
        0b110000 => Some(fwvvfunct6::FWVV_VADD),
        0b110010 => Some(fwvvfunct6::FWVV_VSUB),
        0b111000 => Some(fwvvfunct6::FWVV_VMUL),
        _ => None,
    }
}
fn encdec_fwvvmafunct6(bits: u32) -> Option<fwvvmafunct6> {
    match bits {
        0b111100 => Some(fwvvmafunct6::FWVV_VMACC),
        0b111101 => Some(fwvvmafunct6::FWVV_VNMACC),
        0b111110 => Some(fwvvmafunct6::FWVV_VMSAC),
        0b111111 => Some(fwvvmafunct6::FWVV_VNMSAC),
        _ => None,
    }
}
fn encdec_indexed_mop(bits: u32) -> Option<indexed_mop> {
    match bits {
        0b1 => Some(indexed_mop::INDEXED_UNORDERED),
        0b11 => Some(indexed_mop::INDEXED_ORDERED),
        _ => None,
    }
}
fn encdec_iop(bits: u32) -> Option<iop> {
    match bits {
        0b0 => Some(iop::ADDI),
        0b10 => Some(iop::SLTI),
        0b11 => Some(iop::SLTIU),
        0b111 => Some(iop::ANDI),
        0b110 => Some(iop::ORI),
        0b100 => Some(iop::XORI),
        _ => None,
    }
}
fn encdec_lsop(bits: u32) -> Option<vmlsop> {
    match bits {
        0b111 => Some(vmlsop::VLM),
        0b100111 => Some(vmlsop::VSM),
        _ => None,
    }
}
fn encdec_mmfunct6(bits: u32) -> Option<mmfunct6> {
    match bits {
        0b11001 => Some(mmfunct6::MM_VMAND),
        0b11101 => Some(mmfunct6::MM_VMNAND),
        0b11000 => Some(mmfunct6::MM_VMANDN),
        0b11011 => Some(mmfunct6::MM_VMXOR),
        0b11010 => Some(mmfunct6::MM_VMOR),
        0b11110 => Some(mmfunct6::MM_VMNOR),
        0b11100 => Some(mmfunct6::MM_VMORN),
        0b11111 => Some(mmfunct6::MM_VMXNOR),
        _ => None,
    }
}
fn encdec_mul_op(bits: u32) -> Option<mul_op> {
    match bits {
        0b0 => Some(mul_op {
            result_part: VectorHalf::Low,
            signed_rs1: Signedness::Signed,
            signed_rs2: Signedness::Signed,
        }),
        0b1 => Some(mul_op {
            result_part: VectorHalf::High,
            signed_rs1: Signedness::Signed,
            signed_rs2: Signedness::Signed,
        }),
        0b10 => Some(mul_op {
            result_part: VectorHalf::High,
            signed_rs1: Signedness::Signed,
            signed_rs2: Signedness::Unsigned,
        }),
        0b11 => Some(mul_op {
            result_part: VectorHalf::High,
            signed_rs1: Signedness::Unsigned,
            signed_rs2: Signedness::Unsigned,
        }),
        _ => None,
    }
}
fn encdec_mvvfunct6(bits: u32) -> Option<mvvfunct6> {
    match bits {
        0b1000 => Some(mvvfunct6::MVV_VAADDU),
        0b1001 => Some(mvvfunct6::MVV_VAADD),
        0b1010 => Some(mvvfunct6::MVV_VASUBU),
        0b1011 => Some(mvvfunct6::MVV_VASUB),
        0b100101 => Some(mvvfunct6::MVV_VMUL),
        0b100111 => Some(mvvfunct6::MVV_VMULH),
        0b100100 => Some(mvvfunct6::MVV_VMULHU),
        0b100110 => Some(mvvfunct6::MVV_VMULHSU),
        0b100000 => Some(mvvfunct6::MVV_VDIVU),
        0b100001 => Some(mvvfunct6::MVV_VDIV),
        0b100010 => Some(mvvfunct6::MVV_VREMU),
        0b100011 => Some(mvvfunct6::MVV_VREM),
        _ => None,
    }
}
fn encdec_mvvmafunct6(bits: u32) -> Option<mvvmafunct6> {
    match bits {
        0b101101 => Some(mvvmafunct6::MVV_VMACC),
        0b101111 => Some(mvvmafunct6::MVV_VNMSAC),
        0b101001 => Some(mvvmafunct6::MVV_VMADD),
        0b101011 => Some(mvvmafunct6::MVV_VNMSUB),
        _ => None,
    }
}
fn encdec_mvxfunct6(bits: u32) -> Option<mvxfunct6> {
    match bits {
        0b1000 => Some(mvxfunct6::MVX_VAADDU),
        0b1001 => Some(mvxfunct6::MVX_VAADD),
        0b1010 => Some(mvxfunct6::MVX_VASUBU),
        0b1011 => Some(mvxfunct6::MVX_VASUB),
        0b1110 => Some(mvxfunct6::MVX_VSLIDE1UP),
        0b1111 => Some(mvxfunct6::MVX_VSLIDE1DOWN),
        0b100101 => Some(mvxfunct6::MVX_VMUL),
        0b100111 => Some(mvxfunct6::MVX_VMULH),
        0b100100 => Some(mvxfunct6::MVX_VMULHU),
        0b100110 => Some(mvxfunct6::MVX_VMULHSU),
        0b100000 => Some(mvxfunct6::MVX_VDIVU),
        0b100001 => Some(mvxfunct6::MVX_VDIV),
        0b100010 => Some(mvxfunct6::MVX_VREMU),
        0b100011 => Some(mvxfunct6::MVX_VREM),
        _ => None,
    }
}
fn encdec_mvxmafunct6(bits: u32) -> Option<mvxmafunct6> {
    match bits {
        0b101101 => Some(mvxmafunct6::MVX_VMACC),
        0b101111 => Some(mvxmafunct6::MVX_VNMSAC),
        0b101001 => Some(mvxmafunct6::MVX_VMADD),
        0b101011 => Some(mvxmafunct6::MVX_VNMSUB),
        _ => None,
    }
}
fn encdec_nfields(bits: u32) -> Option<nfields> {
    match bits {
        0b0 => Some(1),
        0b1 => Some(2),
        0b10 => Some(3),
        0b11 => Some(4),
        0b100 => Some(5),
        0b101 => Some(6),
        0b110 => Some(7),
        0b111 => Some(8),
        _ => None,
    }
}
fn encdec_nfields_pow2(bits: u32) -> Option<nfields_pow2> {
    match bits {
        0b0 => Some(1),
        0b1 => Some(2),
        0b11 => Some(4),
        0b111 => Some(8),
        _ => None,
    }
}
fn encdec_nifunct6(bits: u32) -> Option<nifunct6> {
    match bits {
        0b101110 => Some(nifunct6::NI_VNCLIPU),
        0b101111 => Some(nifunct6::NI_VNCLIP),
        _ => None,
    }
}
fn encdec_nisfunct6(bits: u32) -> Option<nisfunct6> {
    match bits {
        0b101100 => Some(nisfunct6::NIS_VNSRL),
        0b101101 => Some(nisfunct6::NIS_VNSRA),
        _ => None,
    }
}
fn encdec_nreg(bits: u32) -> Option<usize> {
    match bits {
        0b0 => Some(1),
        0b1 => Some(2),
        0b11 => Some(4),
        0b111 => Some(8),
        _ => None,
    }
}
fn encdec_ntl(bits: u32) -> Option<ntl_type> {
    match bits {
        0b10 => Some(ntl_type::NTL_P1),
        0b11 => Some(ntl_type::NTL_PALL),
        0b100 => Some(ntl_type::NTL_S1),
        0b101 => Some(ntl_type::NTL_ALL),
        _ => None,
    }
}
fn encdec_nvfunct6(bits: u32) -> Option<nvfunct6> {
    match bits {
        0b101110 => Some(nvfunct6::NV_VNCLIPU),
        0b101111 => Some(nvfunct6::NV_VNCLIP),
        _ => None,
    }
}
fn encdec_nvsfunct6(bits: u32) -> Option<nvsfunct6> {
    match bits {
        0b101100 => Some(nvsfunct6::NVS_VNSRL),
        0b101101 => Some(nvsfunct6::NVS_VNSRA),
        _ => None,
    }
}
fn encdec_nxfunct6(bits: u32) -> Option<nxfunct6> {
    match bits {
        0b101110 => Some(nxfunct6::NX_VNCLIPU),
        0b101111 => Some(nxfunct6::NX_VNCLIP),
        _ => None,
    }
}
fn encdec_nxsfunct6(bits: u32) -> Option<nxsfunct6> {
    match bits {
        0b101100 => Some(nxsfunct6::NXS_VNSRL),
        0b101101 => Some(nxsfunct6::NXS_VNSRA),
        _ => None,
    }
}
fn encdec_rfvvfunct6(bits: u32) -> Option<rfvvfunct6> {
    match bits {
        0b11 => Some(rfvvfunct6::FVV_VFREDOSUM),
        0b1 => Some(rfvvfunct6::FVV_VFREDUSUM),
        0b111 => Some(rfvvfunct6::FVV_VFREDMAX),
        0b101 => Some(rfvvfunct6::FVV_VFREDMIN),
        _ => None,
    }
}
fn encdec_rfwvvfunct6(bits: u32) -> Option<rfwvvfunct6> {
    match bits {
        0b110011 => Some(rfwvvfunct6::FVV_VFWREDOSUM),
        0b110001 => Some(rfwvvfunct6::FVV_VFWREDUSUM),
        _ => None,
    }
}
fn encdec_rivvfunct6(bits: u32) -> Option<rivvfunct6> {
    match bits {
        0b110000 => Some(rivvfunct6::IVV_VWREDSUMU),
        0b110001 => Some(rivvfunct6::IVV_VWREDSUM),
        _ => None,
    }
}
fn encdec_rmvvfunct6(bits: u32) -> Option<rmvvfunct6> {
    match bits {
        0b0 => Some(rmvvfunct6::MVV_VREDSUM),
        0b1 => Some(rmvvfunct6::MVV_VREDAND),
        0b10 => Some(rmvvfunct6::MVV_VREDOR),
        0b11 => Some(rmvvfunct6::MVV_VREDXOR),
        0b100 => Some(rmvvfunct6::MVV_VREDMINU),
        0b101 => Some(rmvvfunct6::MVV_VREDMIN),
        0b110 => Some(rmvvfunct6::MVV_VREDMAXU),
        0b111 => Some(rmvvfunct6::MVV_VREDMAX),
        _ => None,
    }
}
fn encdec_rounding_mode(bits: u32) -> Option<rounding_mode> {
    match bits {
        0b0 => Some(rounding_mode::RM_RNE),
        0b1 => Some(rounding_mode::RM_RTZ),
        0b10 => Some(rounding_mode::RM_RDN),
        0b11 => Some(rounding_mode::RM_RUP),
        0b100 => Some(rounding_mode::RM_RMM),
        0b111 => Some(rounding_mode::RM_DYN),
        _ => None,
    }
}
fn encdec_uop(bits: u32) -> Option<uop> {
    match bits {
        0b110111 => Some(uop::LUI),
        0b10111 => Some(uop::AUIPC),
        _ => None,
    }
}
fn encdec_vaesdf(bits: u32) -> Option<zvk_vaesdf_funct6> {
    match bits {
        0b101000 => Some(zvk_vaesdf_funct6::ZVK_VAESDF_VV),
        0b101001 => Some(zvk_vaesdf_funct6::ZVK_VAESDF_VS),
        _ => None,
    }
}
fn encdec_vaesdm(bits: u32) -> Option<zvk_vaesdm_funct6> {
    match bits {
        0b101000 => Some(zvk_vaesdm_funct6::ZVK_VAESDM_VV),
        0b101001 => Some(zvk_vaesdm_funct6::ZVK_VAESDM_VS),
        _ => None,
    }
}
fn encdec_vaesef(bits: u32) -> Option<zvk_vaesef_funct6> {
    match bits {
        0b101000 => Some(zvk_vaesef_funct6::ZVK_VAESEF_VV),
        0b101001 => Some(zvk_vaesef_funct6::ZVK_VAESEF_VS),
        _ => None,
    }
}
fn encdec_vaesem(bits: u32) -> Option<zvk_vaesem_funct6> {
    match bits {
        0b101000 => Some(zvk_vaesem_funct6::ZVK_VAESEM_VV),
        0b101001 => Some(zvk_vaesem_funct6::ZVK_VAESEM_VS),
        _ => None,
    }
}
fn encdec_vfnunary0_vs1(bits: u32) -> Option<vfnunary0> {
    match bits {
        0b10000 => Some(vfnunary0::FNV_CVT_XU_F),
        0b10001 => Some(vfnunary0::FNV_CVT_X_F),
        0b10010 => Some(vfnunary0::FNV_CVT_F_XU),
        0b10011 => Some(vfnunary0::FNV_CVT_F_X),
        0b10100 => Some(vfnunary0::FNV_CVT_F_F),
        0b10101 => Some(vfnunary0::FNV_CVT_ROD_F_F),
        0b10110 => Some(vfnunary0::FNV_CVT_RTZ_XU_F),
        0b10111 => Some(vfnunary0::FNV_CVT_RTZ_X_F),
        _ => None,
    }
}
fn encdec_vfunary0_vs1(bits: u32) -> Option<vfunary0> {
    match bits {
        0b0 => Some(vfunary0::FV_CVT_XU_F),
        0b1 => Some(vfunary0::FV_CVT_X_F),
        0b10 => Some(vfunary0::FV_CVT_F_XU),
        0b11 => Some(vfunary0::FV_CVT_F_X),
        0b110 => Some(vfunary0::FV_CVT_RTZ_XU_F),
        0b111 => Some(vfunary0::FV_CVT_RTZ_X_F),
        _ => None,
    }
}
fn encdec_vfunary1_vs1(bits: u32) -> Option<vfunary1> {
    match bits {
        0b0 => Some(vfunary1::FVV_VSQRT),
        0b100 => Some(vfunary1::FVV_VRSQRT7),
        0b101 => Some(vfunary1::FVV_VREC7),
        0b10000 => Some(vfunary1::FVV_VCLASS),
        _ => None,
    }
}
fn encdec_vfwunary0_vs1(bits: u32) -> Option<vfwunary0> {
    match bits {
        0b1000 => Some(vfwunary0::FWV_CVT_XU_F),
        0b1001 => Some(vfwunary0::FWV_CVT_X_F),
        0b1010 => Some(vfwunary0::FWV_CVT_F_XU),
        0b1011 => Some(vfwunary0::FWV_CVT_F_X),
        0b1100 => Some(vfwunary0::FWV_CVT_F_F),
        0b1110 => Some(vfwunary0::FWV_CVT_RTZ_XU_F),
        0b1111 => Some(vfwunary0::FWV_CVT_RTZ_X_F),
        _ => None,
    }
}
fn encdec_vicmpfunct6(bits: u32) -> Option<vicmpfunct6> {
    match bits {
        0b11000 => Some(vicmpfunct6::VICMP_VMSEQ),
        0b11001 => Some(vicmpfunct6::VICMP_VMSNE),
        0b11100 => Some(vicmpfunct6::VICMP_VMSLEU),
        0b11101 => Some(vicmpfunct6::VICMP_VMSLE),
        0b11110 => Some(vicmpfunct6::VICMP_VMSGTU),
        0b11111 => Some(vicmpfunct6::VICMP_VMSGT),
        _ => None,
    }
}
fn encdec_vifunct6(bits: u32) -> Option<vifunct6> {
    match bits {
        0b0 => Some(vifunct6::VI_VADD),
        0b11 => Some(vifunct6::VI_VRSUB),
        0b1001 => Some(vifunct6::VI_VAND),
        0b1010 => Some(vifunct6::VI_VOR),
        0b1011 => Some(vifunct6::VI_VXOR),
        0b100000 => Some(vifunct6::VI_VSADDU),
        0b100001 => Some(vifunct6::VI_VSADD),
        0b100101 => Some(vifunct6::VI_VSLL),
        0b101000 => Some(vifunct6::VI_VSRL),
        0b101001 => Some(vifunct6::VI_VSRA),
        0b101010 => Some(vifunct6::VI_VSSRL),
        0b101011 => Some(vifunct6::VI_VSSRA),
        _ => None,
    }
}
fn encdec_vimcfunct6(bits: u32) -> Option<vimcfunct6> {
    match bits {
        0b10001 => Some(vimcfunct6::VIMC_VMADC),
        _ => None,
    }
}
fn encdec_vimfunct6(bits: u32) -> Option<vimfunct6> {
    match bits {
        0b10001 => Some(vimfunct6::VIM_VMADC),
        _ => None,
    }
}
fn encdec_vimsfunct6(bits: u32) -> Option<vimsfunct6> {
    match bits {
        0b10000 => Some(vimsfunct6::VIMS_VADC),
        _ => None,
    }
}
fn encdec_visgfunct6(bits: u32) -> Option<visgfunct6> {
    match bits {
        0b1110 => Some(visgfunct6::VI_VSLIDEUP),
        0b1111 => Some(visgfunct6::VI_VSLIDEDOWN),
        0b1100 => Some(visgfunct6::VI_VRGATHER),
        _ => None,
    }
}
fn encdec_vlewidth(bits: u32) -> Option<vlewidth> {
    match bits {
        0b0 => Some(vlewidth::VLE8),
        0b101 => Some(vlewidth::VLE16),
        0b110 => Some(vlewidth::VLE32),
        0b111 => Some(vlewidth::VLE64),
        _ => None,
    }
}
fn encdec_vsha2(bits: u32) -> Option<zvk_vsha2_funct6> {
    match bits {
        0b101110 => Some(zvk_vsha2_funct6::ZVK_VSHA2CH_VV),
        0b101111 => Some(zvk_vsha2_funct6::ZVK_VSHA2CL_VV),
        _ => None,
    }
}
fn encdec_vvcmpfunct6(bits: u32) -> Option<vvcmpfunct6> {
    match bits {
        0b11000 => Some(vvcmpfunct6::VVCMP_VMSEQ),
        0b11001 => Some(vvcmpfunct6::VVCMP_VMSNE),
        0b11010 => Some(vvcmpfunct6::VVCMP_VMSLTU),
        0b11011 => Some(vvcmpfunct6::VVCMP_VMSLT),
        0b11100 => Some(vvcmpfunct6::VVCMP_VMSLEU),
        0b11101 => Some(vvcmpfunct6::VVCMP_VMSLE),
        _ => None,
    }
}
fn encdec_vvfunct6(bits: u32) -> Option<vvfunct6> {
    match bits {
        0b0 => Some(vvfunct6::VV_VADD),
        0b10 => Some(vvfunct6::VV_VSUB),
        0b100 => Some(vvfunct6::VV_VMINU),
        0b101 => Some(vvfunct6::VV_VMIN),
        0b110 => Some(vvfunct6::VV_VMAXU),
        0b111 => Some(vvfunct6::VV_VMAX),
        0b1001 => Some(vvfunct6::VV_VAND),
        0b1010 => Some(vvfunct6::VV_VOR),
        0b1011 => Some(vvfunct6::VV_VXOR),
        0b1100 => Some(vvfunct6::VV_VRGATHER),
        0b1110 => Some(vvfunct6::VV_VRGATHEREI16),
        0b100000 => Some(vvfunct6::VV_VSADDU),
        0b100001 => Some(vvfunct6::VV_VSADD),
        0b100010 => Some(vvfunct6::VV_VSSUBU),
        0b100011 => Some(vvfunct6::VV_VSSUB),
        0b100101 => Some(vvfunct6::VV_VSLL),
        0b100111 => Some(vvfunct6::VV_VSMUL),
        0b101000 => Some(vvfunct6::VV_VSRL),
        0b101001 => Some(vvfunct6::VV_VSRA),
        0b101010 => Some(vvfunct6::VV_VSSRL),
        0b101011 => Some(vvfunct6::VV_VSSRA),
        _ => None,
    }
}
fn encdec_vvmcfunct6(bits: u32) -> Option<vvmcfunct6> {
    match bits {
        0b10001 => Some(vvmcfunct6::VVMC_VMADC),
        0b10011 => Some(vvmcfunct6::VVMC_VMSBC),
        _ => None,
    }
}
fn encdec_vvmfunct6(bits: u32) -> Option<vvmfunct6> {
    match bits {
        0b10001 => Some(vvmfunct6::VVM_VMADC),
        0b10011 => Some(vvmfunct6::VVM_VMSBC),
        _ => None,
    }
}
fn encdec_vvmsfunct6(bits: u32) -> Option<vvmsfunct6> {
    match bits {
        0b10000 => Some(vvmsfunct6::VVMS_VADC),
        0b10010 => Some(vvmsfunct6::VVMS_VSBC),
        _ => None,
    }
}
fn encdec_vxcmpfunct6(bits: u32) -> Option<vxcmpfunct6> {
    match bits {
        0b11000 => Some(vxcmpfunct6::VXCMP_VMSEQ),
        0b11001 => Some(vxcmpfunct6::VXCMP_VMSNE),
        0b11010 => Some(vxcmpfunct6::VXCMP_VMSLTU),
        0b11011 => Some(vxcmpfunct6::VXCMP_VMSLT),
        0b11100 => Some(vxcmpfunct6::VXCMP_VMSLEU),
        0b11101 => Some(vxcmpfunct6::VXCMP_VMSLE),
        0b11110 => Some(vxcmpfunct6::VXCMP_VMSGTU),
        0b11111 => Some(vxcmpfunct6::VXCMP_VMSGT),
        _ => None,
    }
}
fn encdec_vxfunct6(bits: u32) -> Option<vxfunct6> {
    match bits {
        0b0 => Some(vxfunct6::VX_VADD),
        0b10 => Some(vxfunct6::VX_VSUB),
        0b11 => Some(vxfunct6::VX_VRSUB),
        0b100 => Some(vxfunct6::VX_VMINU),
        0b101 => Some(vxfunct6::VX_VMIN),
        0b110 => Some(vxfunct6::VX_VMAXU),
        0b111 => Some(vxfunct6::VX_VMAX),
        0b1001 => Some(vxfunct6::VX_VAND),
        0b1010 => Some(vxfunct6::VX_VOR),
        0b1011 => Some(vxfunct6::VX_VXOR),
        0b100000 => Some(vxfunct6::VX_VSADDU),
        0b100001 => Some(vxfunct6::VX_VSADD),
        0b100010 => Some(vxfunct6::VX_VSSUBU),
        0b100011 => Some(vxfunct6::VX_VSSUB),
        0b100101 => Some(vxfunct6::VX_VSLL),
        0b100111 => Some(vxfunct6::VX_VSMUL),
        0b101000 => Some(vxfunct6::VX_VSRL),
        0b101001 => Some(vxfunct6::VX_VSRA),
        0b101010 => Some(vxfunct6::VX_VSSRL),
        0b101011 => Some(vxfunct6::VX_VSSRA),
        _ => None,
    }
}
fn encdec_vxmcfunct6(bits: u32) -> Option<vxmcfunct6> {
    match bits {
        0b10001 => Some(vxmcfunct6::VXMC_VMADC),
        0b10011 => Some(vxmcfunct6::VXMC_VMSBC),
        _ => None,
    }
}
fn encdec_vxmfunct6(bits: u32) -> Option<vxmfunct6> {
    match bits {
        0b10001 => Some(vxmfunct6::VXM_VMADC),
        0b10011 => Some(vxmfunct6::VXM_VMSBC),
        _ => None,
    }
}
fn encdec_vxmsfunct6(bits: u32) -> Option<vxmsfunct6> {
    match bits {
        0b10000 => Some(vxmsfunct6::VXMS_VADC),
        0b10010 => Some(vxmsfunct6::VXMS_VSBC),
        _ => None,
    }
}
fn encdec_vxsgfunct6(bits: u32) -> Option<vxsgfunct6> {
    match bits {
        0b1110 => Some(vxsgfunct6::VX_VSLIDEUP),
        0b1111 => Some(vxsgfunct6::VX_VSLIDEDOWN),
        0b1100 => Some(vxsgfunct6::VX_VRGATHER),
        _ => None,
    }
}
fn encdec_wmvvfunct6(bits: u32) -> Option<wmvvfunct6> {
    match bits {
        0b111100 => Some(wmvvfunct6::WMVV_VWMACCU),
        0b111101 => Some(wmvvfunct6::WMVV_VWMACC),
        0b111111 => Some(wmvvfunct6::WMVV_VWMACCSU),
        _ => None,
    }
}
fn encdec_wmvxfunct6(bits: u32) -> Option<wmvxfunct6> {
    match bits {
        0b111100 => Some(wmvxfunct6::WMVX_VWMACCU),
        0b111101 => Some(wmvxfunct6::WMVX_VWMACC),
        0b111110 => Some(wmvxfunct6::WMVX_VWMACCUS),
        0b111111 => Some(wmvxfunct6::WMVX_VWMACCSU),
        _ => None,
    }
}
fn encdec_wrsop(bits: u32) -> Option<wrsop> {
    match bits {
        0b11101 => Some(wrsop::WRS_STO),
        0b1101 => Some(wrsop::WRS_NTO),
        _ => None,
    }
}
fn encdec_wvfunct6(bits: u32) -> Option<wvfunct6> {
    match bits {
        0b110101 => Some(wvfunct6::WV_VADD),
        0b110111 => Some(wvfunct6::WV_VSUB),
        0b110100 => Some(wvfunct6::WV_VADDU),
        0b110110 => Some(wvfunct6::WV_VSUBU),
        _ => None,
    }
}
fn encdec_wvvfunct6(bits: u32) -> Option<wvvfunct6> {
    match bits {
        0b110001 => Some(wvvfunct6::WVV_VADD),
        0b110011 => Some(wvvfunct6::WVV_VSUB),
        0b110000 => Some(wvvfunct6::WVV_VADDU),
        0b110010 => Some(wvvfunct6::WVV_VSUBU),
        0b111011 => Some(wvvfunct6::WVV_VWMUL),
        0b111000 => Some(wvvfunct6::WVV_VWMULU),
        0b111010 => Some(wvvfunct6::WVV_VWMULSU),
        _ => None,
    }
}
fn encdec_wvxfunct6(bits: u32) -> Option<wvxfunct6> {
    match bits {
        0b110001 => Some(wvxfunct6::WVX_VADD),
        0b110011 => Some(wvxfunct6::WVX_VSUB),
        0b110000 => Some(wvxfunct6::WVX_VADDU),
        0b110010 => Some(wvxfunct6::WVX_VSUBU),
        0b111011 => Some(wvxfunct6::WVX_VWMUL),
        0b111000 => Some(wvxfunct6::WVX_VWMULU),
        0b111010 => Some(wvxfunct6::WVX_VWMULSU),
        _ => None,
    }
}
fn encdec_wxfunct6(bits: u32) -> Option<wxfunct6> {
    match bits {
        0b110101 => Some(wxfunct6::WX_VADD),
        0b110111 => Some(wxfunct6::WX_VSUB),
        0b110100 => Some(wxfunct6::WX_VADDU),
        0b110110 => Some(wxfunct6::WX_VSUBU),
        _ => None,
    }
}
fn encdec_zicondop(bits: u32) -> Option<zicondop> {
    match bits {
        0b101 => Some(zicondop::CZERO_EQZ),
        0b111 => Some(zicondop::CZERO_NEZ),
        _ => None,
    }
}
fn encdec_zilx_mode(bits: u32) -> Option<zilx_mode> {
    match bits {
        0b10010 => Some(zilx_mode::ZILX_UNSCALED),
        0b11010 => Some(zilx_mode::ZILX_SCALED),
        0b11110 => Some(zilx_mode::ZILX_SCALED_UW),
        _ => None,
    }
}
fn encdec_zvabd_vabd_func6(bits: u32) -> Option<zvabd_vabd_func6> {
    match bits {
        0b10101 => Some(zvabd_vabd_func6::VABD),
        0b10110 => Some(zvabd_vabd_func6::VABDU),
        _ => None,
    }
}
fn encdec_zvabd_vwabda_func6(bits: u32) -> Option<zvabd_vwabda_func6> {
    match bits {
        0b111101 => Some(zvabd_vwabda_func6::VWABDA),
        0b111110 => Some(zvabd_vwabda_func6::VWABDAU),
        _ => None,
    }
}
fn vext_vs1(bits: u32) -> Option<vextfunct6> {
    match bits {
        0b110 => Some(vextfunct6::VEXT2_ZVF2),
        0b111 => Some(vextfunct6::VEXT2_SVF2),
        0b100 => Some(vextfunct6::VEXT4_ZVF4),
        0b101 => Some(vextfunct6::VEXT4_SVF4),
        0b10 => Some(vextfunct6::VEXT8_ZVF8),
        0b11 => Some(vextfunct6::VEXT8_SVF8),
        _ => None,
    }
}
fn width_enc(bits: u32) -> Option<word_width> {
    match bits {
        0b0 => Some(1),
        0b1 => Some(2),
        0b10 => Some(4),
        0b11 => Some(8),
        _ => None,
    }
}
fn width_enc_wide(bits: u32) -> Option<word_width_wide> {
    match bits {
        0b0 => Some(1),
        0b1 => Some(2),
        0b10 => Some(4),
        0b11 => Some(8),
        0b100 => Some(16),
        _ => None,
    }
}
