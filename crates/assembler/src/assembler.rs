#![allow(clippy::identity_op)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::upper_case_acronyms)]
// Code generated automatically; DO NOT EDIT
use crate::err;
use crate::helpers::*;
pub fn assemble(s: &str, ctx: &Context, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let ops = Operands::split(s);
    let ident = ops.mnemonic();
    match ident {
        "add" => parse_add(&ops),
        "add.uw" => parse_add_uw(&ops, ctx),
        "addi" => parse_addi(&ops),
        "addiw" => parse_addiw(&ops, ctx),
        "addw" => parse_addw(&ops, ctx),
        "aes32dsi" => parse_aes32dsi(&ops, ctx),
        "aes32dsmi" => parse_aes32dsmi(&ops, ctx),
        "aes32esi" => parse_aes32esi(&ops, ctx),
        "aes32esmi" => parse_aes32esmi(&ops, ctx),
        "aes64ds" => parse_aes64ds(&ops, ctx),
        "aes64dsm" => parse_aes64dsm(&ops, ctx),
        "aes64es" => parse_aes64es(&ops, ctx),
        "aes64esm" => parse_aes64esm(&ops, ctx),
        "aes64im" => parse_aes64im(&ops, ctx),
        "aes64ks1i" => parse_aes64ks1i(&ops, ctx),
        "aes64ks2" => parse_aes64ks2(&ops, ctx),
        "amoadd.b" => parse_amoadd_b(&ops),
        "amoadd.b.aq" => parse_amoadd_b_aq(&ops),
        "amoadd.b.aqrl" => parse_amoadd_b_aqrl(&ops),
        "amoadd.b.rl" => parse_amoadd_b_rl(&ops),
        "amoadd.d" => parse_amoadd_d(&ops),
        "amoadd.d.aq" => parse_amoadd_d_aq(&ops),
        "amoadd.d.aqrl" => parse_amoadd_d_aqrl(&ops),
        "amoadd.d.rl" => parse_amoadd_d_rl(&ops),
        "amoadd.h" => parse_amoadd_h(&ops),
        "amoadd.h.aq" => parse_amoadd_h_aq(&ops),
        "amoadd.h.aqrl" => parse_amoadd_h_aqrl(&ops),
        "amoadd.h.rl" => parse_amoadd_h_rl(&ops),
        "amoadd.q" => parse_amoadd_q(&ops),
        "amoadd.q.aq" => parse_amoadd_q_aq(&ops),
        "amoadd.q.aqrl" => parse_amoadd_q_aqrl(&ops),
        "amoadd.q.rl" => parse_amoadd_q_rl(&ops),
        "amoadd.w" => parse_amoadd_w(&ops),
        "amoadd.w.aq" => parse_amoadd_w_aq(&ops),
        "amoadd.w.aqrl" => parse_amoadd_w_aqrl(&ops),
        "amoadd.w.rl" => parse_amoadd_w_rl(&ops),
        "amoand.b" => parse_amoand_b(&ops),
        "amoand.b.aq" => parse_amoand_b_aq(&ops),
        "amoand.b.aqrl" => parse_amoand_b_aqrl(&ops),
        "amoand.b.rl" => parse_amoand_b_rl(&ops),
        "amoand.d" => parse_amoand_d(&ops),
        "amoand.d.aq" => parse_amoand_d_aq(&ops),
        "amoand.d.aqrl" => parse_amoand_d_aqrl(&ops),
        "amoand.d.rl" => parse_amoand_d_rl(&ops),
        "amoand.h" => parse_amoand_h(&ops),
        "amoand.h.aq" => parse_amoand_h_aq(&ops),
        "amoand.h.aqrl" => parse_amoand_h_aqrl(&ops),
        "amoand.h.rl" => parse_amoand_h_rl(&ops),
        "amoand.q" => parse_amoand_q(&ops),
        "amoand.q.aq" => parse_amoand_q_aq(&ops),
        "amoand.q.aqrl" => parse_amoand_q_aqrl(&ops),
        "amoand.q.rl" => parse_amoand_q_rl(&ops),
        "amoand.w" => parse_amoand_w(&ops),
        "amoand.w.aq" => parse_amoand_w_aq(&ops),
        "amoand.w.aqrl" => parse_amoand_w_aqrl(&ops),
        "amoand.w.rl" => parse_amoand_w_rl(&ops),
        "amocas.b" => parse_amocas_b(&ops),
        "amocas.b.aq" => parse_amocas_b_aq(&ops),
        "amocas.b.aqrl" => parse_amocas_b_aqrl(&ops),
        "amocas.b.rl" => parse_amocas_b_rl(&ops),
        "amocas.d" => parse_amocas_d(&ops),
        "amocas.d.aq" => parse_amocas_d_aq(&ops),
        "amocas.d.aqrl" => parse_amocas_d_aqrl(&ops),
        "amocas.d.rl" => parse_amocas_d_rl(&ops),
        "amocas.h" => parse_amocas_h(&ops),
        "amocas.h.aq" => parse_amocas_h_aq(&ops),
        "amocas.h.aqrl" => parse_amocas_h_aqrl(&ops),
        "amocas.h.rl" => parse_amocas_h_rl(&ops),
        "amocas.q" => parse_amocas_q(&ops),
        "amocas.q.aq" => parse_amocas_q_aq(&ops),
        "amocas.q.aqrl" => parse_amocas_q_aqrl(&ops),
        "amocas.q.rl" => parse_amocas_q_rl(&ops),
        "amocas.w" => parse_amocas_w(&ops),
        "amocas.w.aq" => parse_amocas_w_aq(&ops),
        "amocas.w.aqrl" => parse_amocas_w_aqrl(&ops),
        "amocas.w.rl" => parse_amocas_w_rl(&ops),
        "amomax.b" => parse_amomax_b(&ops),
        "amomax.b.aq" => parse_amomax_b_aq(&ops),
        "amomax.b.aqrl" => parse_amomax_b_aqrl(&ops),
        "amomax.b.rl" => parse_amomax_b_rl(&ops),
        "amomax.d" => parse_amomax_d(&ops),
        "amomax.d.aq" => parse_amomax_d_aq(&ops),
        "amomax.d.aqrl" => parse_amomax_d_aqrl(&ops),
        "amomax.d.rl" => parse_amomax_d_rl(&ops),
        "amomax.h" => parse_amomax_h(&ops),
        "amomax.h.aq" => parse_amomax_h_aq(&ops),
        "amomax.h.aqrl" => parse_amomax_h_aqrl(&ops),
        "amomax.h.rl" => parse_amomax_h_rl(&ops),
        "amomax.q" => parse_amomax_q(&ops),
        "amomax.q.aq" => parse_amomax_q_aq(&ops),
        "amomax.q.aqrl" => parse_amomax_q_aqrl(&ops),
        "amomax.q.rl" => parse_amomax_q_rl(&ops),
        "amomax.w" => parse_amomax_w(&ops),
        "amomax.w.aq" => parse_amomax_w_aq(&ops),
        "amomax.w.aqrl" => parse_amomax_w_aqrl(&ops),
        "amomax.w.rl" => parse_amomax_w_rl(&ops),
        "amomaxu.b" => parse_amomaxu_b(&ops),
        "amomaxu.b.aq" => parse_amomaxu_b_aq(&ops),
        "amomaxu.b.aqrl" => parse_amomaxu_b_aqrl(&ops),
        "amomaxu.b.rl" => parse_amomaxu_b_rl(&ops),
        "amomaxu.d" => parse_amomaxu_d(&ops),
        "amomaxu.d.aq" => parse_amomaxu_d_aq(&ops),
        "amomaxu.d.aqrl" => parse_amomaxu_d_aqrl(&ops),
        "amomaxu.d.rl" => parse_amomaxu_d_rl(&ops),
        "amomaxu.h" => parse_amomaxu_h(&ops),
        "amomaxu.h.aq" => parse_amomaxu_h_aq(&ops),
        "amomaxu.h.aqrl" => parse_amomaxu_h_aqrl(&ops),
        "amomaxu.h.rl" => parse_amomaxu_h_rl(&ops),
        "amomaxu.q" => parse_amomaxu_q(&ops),
        "amomaxu.q.aq" => parse_amomaxu_q_aq(&ops),
        "amomaxu.q.aqrl" => parse_amomaxu_q_aqrl(&ops),
        "amomaxu.q.rl" => parse_amomaxu_q_rl(&ops),
        "amomaxu.w" => parse_amomaxu_w(&ops),
        "amomaxu.w.aq" => parse_amomaxu_w_aq(&ops),
        "amomaxu.w.aqrl" => parse_amomaxu_w_aqrl(&ops),
        "amomaxu.w.rl" => parse_amomaxu_w_rl(&ops),
        "amomin.b" => parse_amomin_b(&ops),
        "amomin.b.aq" => parse_amomin_b_aq(&ops),
        "amomin.b.aqrl" => parse_amomin_b_aqrl(&ops),
        "amomin.b.rl" => parse_amomin_b_rl(&ops),
        "amomin.d" => parse_amomin_d(&ops),
        "amomin.d.aq" => parse_amomin_d_aq(&ops),
        "amomin.d.aqrl" => parse_amomin_d_aqrl(&ops),
        "amomin.d.rl" => parse_amomin_d_rl(&ops),
        "amomin.h" => parse_amomin_h(&ops),
        "amomin.h.aq" => parse_amomin_h_aq(&ops),
        "amomin.h.aqrl" => parse_amomin_h_aqrl(&ops),
        "amomin.h.rl" => parse_amomin_h_rl(&ops),
        "amomin.q" => parse_amomin_q(&ops),
        "amomin.q.aq" => parse_amomin_q_aq(&ops),
        "amomin.q.aqrl" => parse_amomin_q_aqrl(&ops),
        "amomin.q.rl" => parse_amomin_q_rl(&ops),
        "amomin.w" => parse_amomin_w(&ops),
        "amomin.w.aq" => parse_amomin_w_aq(&ops),
        "amomin.w.aqrl" => parse_amomin_w_aqrl(&ops),
        "amomin.w.rl" => parse_amomin_w_rl(&ops),
        "amominu.b" => parse_amominu_b(&ops),
        "amominu.b.aq" => parse_amominu_b_aq(&ops),
        "amominu.b.aqrl" => parse_amominu_b_aqrl(&ops),
        "amominu.b.rl" => parse_amominu_b_rl(&ops),
        "amominu.d" => parse_amominu_d(&ops),
        "amominu.d.aq" => parse_amominu_d_aq(&ops),
        "amominu.d.aqrl" => parse_amominu_d_aqrl(&ops),
        "amominu.d.rl" => parse_amominu_d_rl(&ops),
        "amominu.h" => parse_amominu_h(&ops),
        "amominu.h.aq" => parse_amominu_h_aq(&ops),
        "amominu.h.aqrl" => parse_amominu_h_aqrl(&ops),
        "amominu.h.rl" => parse_amominu_h_rl(&ops),
        "amominu.q" => parse_amominu_q(&ops),
        "amominu.q.aq" => parse_amominu_q_aq(&ops),
        "amominu.q.aqrl" => parse_amominu_q_aqrl(&ops),
        "amominu.q.rl" => parse_amominu_q_rl(&ops),
        "amominu.w" => parse_amominu_w(&ops),
        "amominu.w.aq" => parse_amominu_w_aq(&ops),
        "amominu.w.aqrl" => parse_amominu_w_aqrl(&ops),
        "amominu.w.rl" => parse_amominu_w_rl(&ops),
        "amoor.b" => parse_amoor_b(&ops),
        "amoor.b.aq" => parse_amoor_b_aq(&ops),
        "amoor.b.aqrl" => parse_amoor_b_aqrl(&ops),
        "amoor.b.rl" => parse_amoor_b_rl(&ops),
        "amoor.d" => parse_amoor_d(&ops),
        "amoor.d.aq" => parse_amoor_d_aq(&ops),
        "amoor.d.aqrl" => parse_amoor_d_aqrl(&ops),
        "amoor.d.rl" => parse_amoor_d_rl(&ops),
        "amoor.h" => parse_amoor_h(&ops),
        "amoor.h.aq" => parse_amoor_h_aq(&ops),
        "amoor.h.aqrl" => parse_amoor_h_aqrl(&ops),
        "amoor.h.rl" => parse_amoor_h_rl(&ops),
        "amoor.q" => parse_amoor_q(&ops),
        "amoor.q.aq" => parse_amoor_q_aq(&ops),
        "amoor.q.aqrl" => parse_amoor_q_aqrl(&ops),
        "amoor.q.rl" => parse_amoor_q_rl(&ops),
        "amoor.w" => parse_amoor_w(&ops),
        "amoor.w.aq" => parse_amoor_w_aq(&ops),
        "amoor.w.aqrl" => parse_amoor_w_aqrl(&ops),
        "amoor.w.rl" => parse_amoor_w_rl(&ops),
        "amoswap.b" => parse_amoswap_b(&ops),
        "amoswap.b.aq" => parse_amoswap_b_aq(&ops),
        "amoswap.b.aqrl" => parse_amoswap_b_aqrl(&ops),
        "amoswap.b.rl" => parse_amoswap_b_rl(&ops),
        "amoswap.d" => parse_amoswap_d(&ops),
        "amoswap.d.aq" => parse_amoswap_d_aq(&ops),
        "amoswap.d.aqrl" => parse_amoswap_d_aqrl(&ops),
        "amoswap.d.rl" => parse_amoswap_d_rl(&ops),
        "amoswap.h" => parse_amoswap_h(&ops),
        "amoswap.h.aq" => parse_amoswap_h_aq(&ops),
        "amoswap.h.aqrl" => parse_amoswap_h_aqrl(&ops),
        "amoswap.h.rl" => parse_amoswap_h_rl(&ops),
        "amoswap.q" => parse_amoswap_q(&ops),
        "amoswap.q.aq" => parse_amoswap_q_aq(&ops),
        "amoswap.q.aqrl" => parse_amoswap_q_aqrl(&ops),
        "amoswap.q.rl" => parse_amoswap_q_rl(&ops),
        "amoswap.w" => parse_amoswap_w(&ops),
        "amoswap.w.aq" => parse_amoswap_w_aq(&ops),
        "amoswap.w.aqrl" => parse_amoswap_w_aqrl(&ops),
        "amoswap.w.rl" => parse_amoswap_w_rl(&ops),
        "amoxor.b" => parse_amoxor_b(&ops),
        "amoxor.b.aq" => parse_amoxor_b_aq(&ops),
        "amoxor.b.aqrl" => parse_amoxor_b_aqrl(&ops),
        "amoxor.b.rl" => parse_amoxor_b_rl(&ops),
        "amoxor.d" => parse_amoxor_d(&ops),
        "amoxor.d.aq" => parse_amoxor_d_aq(&ops),
        "amoxor.d.aqrl" => parse_amoxor_d_aqrl(&ops),
        "amoxor.d.rl" => parse_amoxor_d_rl(&ops),
        "amoxor.h" => parse_amoxor_h(&ops),
        "amoxor.h.aq" => parse_amoxor_h_aq(&ops),
        "amoxor.h.aqrl" => parse_amoxor_h_aqrl(&ops),
        "amoxor.h.rl" => parse_amoxor_h_rl(&ops),
        "amoxor.q" => parse_amoxor_q(&ops),
        "amoxor.q.aq" => parse_amoxor_q_aq(&ops),
        "amoxor.q.aqrl" => parse_amoxor_q_aqrl(&ops),
        "amoxor.q.rl" => parse_amoxor_q_rl(&ops),
        "amoxor.w" => parse_amoxor_w(&ops),
        "amoxor.w.aq" => parse_amoxor_w_aq(&ops),
        "amoxor.w.aqrl" => parse_amoxor_w_aqrl(&ops),
        "amoxor.w.rl" => parse_amoxor_w_rl(&ops),
        "and" => parse_and(&ops),
        "andi" => parse_andi(&ops),
        "andn" => parse_andn(&ops, ctx),
        "auipc" => parse_auipc(&ops),
        "bclr" => parse_bclr(&ops, ctx),
        "bclri" => parse_bclri(&ops, ctx),
        "beq" => parse_beq(&ops),
        "beqi" => parse_beqi(&ops, ctx),
        "beqz" => parse_beqz(&ops, l),
        "bext" => parse_bext(&ops, ctx),
        "bexti" => parse_bexti(&ops, ctx),
        "bge" => parse_bge(&ops),
        "bgeu" => parse_bgeu(&ops),
        "bgez" => parse_bgez(&ops, l),
        "bgt" => parse_bgt(&ops, l),
        "bgtu" => parse_bgtu(&ops, l),
        "bgtz" => parse_bgtz(&ops, l),
        "binv" => parse_binv(&ops, ctx),
        "binvi" => parse_binvi(&ops, ctx),
        "ble" => parse_ble(&ops, l),
        "bleu" => parse_bleu(&ops, l),
        "blez" => parse_blez(&ops, l),
        "blt" => parse_blt(&ops),
        "bltu" => parse_bltu(&ops),
        "bltz" => parse_bltz(&ops, l),
        "bne" => parse_bne(&ops),
        "bnei" => parse_bnei(&ops, ctx),
        "bnez" => parse_bnez(&ops, l),
        "brev8" => parse_brev8(&ops, ctx),
        "bset" => parse_bset(&ops, ctx),
        "bseti" => parse_bseti(&ops, ctx),
        "c.add" => parse_c_add(&ops, ctx),
        "c.addi" => parse_c_addi(&ops, ctx),
        "c.addi16sp" => parse_c_addi16sp(&ops, ctx),
        "c.addi4spn" => parse_c_addi4spn(&ops, ctx),
        "c.addiw" => parse_c_addiw(&ops, ctx),
        "c.addw" => parse_c_addw(&ops, ctx),
        "c.and" => parse_c_and(&ops, ctx),
        "c.andi" => parse_c_andi(&ops, ctx),
        "c.beqz" => parse_c_beqz(&ops, ctx),
        "c.bnez" => parse_c_bnez(&ops, ctx),
        "c.ebreak" => parse_c_ebreak(&ops, ctx),
        "c.fld" => parse_c_fld(&ops, ctx),
        "c.fldsp" => parse_c_fldsp(&ops, ctx),
        "c.flw" => parse_c_flw(&ops, ctx),
        "c.flwsp" => parse_c_flwsp(&ops, ctx),
        "c.fsd" => parse_c_fsd(&ops, ctx),
        "c.fsdsp" => parse_c_fsdsp(&ops, ctx),
        "c.fsw" => parse_c_fsw(&ops, ctx),
        "c.fswsp" => parse_c_fswsp(&ops, ctx),
        "c.illegal" => parse_c_illegal(&ops),
        "c.j" => parse_c_j(&ops, ctx),
        "c.jal" => parse_c_jal(&ops, ctx),
        "c.jalr" => parse_c_jalr(&ops, ctx),
        "c.jr" => parse_c_jr(&ops, ctx),
        "c.lbu" => parse_c_lbu(&ops, ctx),
        "c.ld" => parse_c_ld(&ops, ctx),
        "c.ldsp" => parse_c_ldsp(&ops, ctx),
        "c.lh" => parse_c_lh(&ops, ctx),
        "c.lhu" => parse_c_lhu(&ops, ctx),
        "c.li" => parse_c_li(&ops, ctx),
        "c.lui" => parse_c_lui(&ops, ctx),
        "c.lw" => parse_c_lw(&ops, ctx),
        "c.lwsp" => parse_c_lwsp(&ops, ctx),
        "c.mop.1" => parse_c_mop_1(&ops, ctx),
        "c.mop.11" => parse_c_mop_11(&ops, ctx),
        "c.mop.13" => parse_c_mop_13(&ops, ctx),
        "c.mop.15" => parse_c_mop_15(&ops, ctx),
        "c.mop.3" => parse_c_mop_3(&ops, ctx),
        "c.mop.5" => parse_c_mop_5(&ops, ctx),
        "c.mop.7" => parse_c_mop_7(&ops, ctx),
        "c.mop.9" => parse_c_mop_9(&ops, ctx),
        "c.mul" => parse_c_mul(&ops, ctx),
        "c.mv" => parse_c_mv(&ops, ctx),
        "c.nop" => parse_c_nop(&ops, ctx),
        "c.not" => parse_c_not(&ops, ctx),
        "c.ntl.all" => parse_c_ntl_all(&ops, ctx),
        "c.ntl.p1" => parse_c_ntl_p1(&ops, ctx),
        "c.ntl.pall" => parse_c_ntl_pall(&ops, ctx),
        "c.ntl.s1" => parse_c_ntl_s1(&ops, ctx),
        "c.or" => parse_c_or(&ops, ctx),
        "c.sb" => parse_c_sb(&ops, ctx),
        "c.sd" => parse_c_sd(&ops, ctx),
        "c.sdsp" => parse_c_sdsp(&ops, ctx),
        "c.sext.b" => parse_c_sext_b(&ops, ctx),
        "c.sext.h" => parse_c_sext_h(&ops, ctx),
        "c.sh" => parse_c_sh(&ops, ctx),
        "c.slli" => parse_c_slli(&ops, ctx),
        "c.srai" => parse_c_srai(&ops, ctx),
        "c.srli" => parse_c_srli(&ops, ctx),
        "c.sspopchk" => parse_c_sspopchk(&ops, ctx),
        "c.sspush" => parse_c_sspush(&ops, ctx),
        "c.sub" => parse_c_sub(&ops, ctx),
        "c.subw" => parse_c_subw(&ops, ctx),
        "c.sw" => parse_c_sw(&ops, ctx),
        "c.swsp" => parse_c_swsp(&ops, ctx),
        "c.xor" => parse_c_xor(&ops, ctx),
        "c.zext.b" => parse_c_zext_b(&ops, ctx),
        "c.zext.h" => parse_c_zext_h(&ops, ctx),
        "c.zext.w" => parse_c_zext_w(&ops, ctx),
        "cbo.clean" => parse_cbo_clean(&ops, ctx),
        "cbo.flush" => parse_cbo_flush(&ops, ctx),
        "cbo.inval" => parse_cbo_inval(&ops, ctx),
        "cbo.zero" => parse_cbo_zero(&ops, ctx),
        "clmul" => parse_clmul(&ops, ctx),
        "clmulh" => parse_clmulh(&ops, ctx),
        "clmulr" => parse_clmulr(&ops, ctx),
        "clz" => parse_clz(&ops, ctx),
        "clzw" => parse_clzw(&ops, ctx),
        "cpop" => parse_cpop(&ops, ctx),
        "cpopw" => parse_cpopw(&ops, ctx),
        "csrc" => parse_csrc(&ops, ctx),
        "csrci" => parse_csrci(&ops, ctx),
        "csrr" => parse_csrr(&ops, ctx),
        "csrrc" => parse_csrrc(&ops, ctx),
        "csrrci" => parse_csrrci(&ops, ctx),
        "csrrs" => parse_csrrs(&ops, ctx),
        "csrrsi" => parse_csrrsi(&ops, ctx),
        "csrrw" => parse_csrrw(&ops, ctx),
        "csrrwi" => parse_csrrwi(&ops, ctx),
        "csrs" => parse_csrs(&ops, ctx),
        "csrsi" => parse_csrsi(&ops, ctx),
        "csrw" => parse_csrw(&ops, ctx),
        "csrwi" => parse_csrwi(&ops, ctx),
        "ctz" => parse_ctz(&ops, ctx),
        "ctzw" => parse_ctzw(&ops, ctx),
        "czero.eqz" => parse_czero_eqz(&ops, ctx),
        "czero.nez" => parse_czero_nez(&ops, ctx),
        "div" => parse_div(&ops, ctx),
        "divu" => parse_divu(&ops, ctx),
        "divuw" => parse_divuw(&ops, ctx),
        "divw" => parse_divw(&ops, ctx),
        "ebreak" => parse_ebreak(&ops),
        "ecall" => parse_ecall(&ops),
        "fabs.d" => parse_fabs_d(&ops, ctx),
        "fabs.h" => parse_fabs_h(&ops, ctx),
        "fabs.s" => parse_fabs_s(&ops, ctx),
        "fadd.d" => parse_fadd_d(&ops, ctx),
        "fadd.h" => parse_fadd_h(&ops, ctx),
        "fadd.s" => parse_fadd_s(&ops, ctx),
        "fclass.d" => parse_fclass_d(&ops, ctx),
        "fclass.h" => parse_fclass_h(&ops, ctx),
        "fclass.s" => parse_fclass_s(&ops, ctx),
        "fcvt.bf16.s" => parse_fcvt_bf16_s(&ops, ctx),
        "fcvt.d.h" => parse_fcvt_d_h(&ops, ctx),
        "fcvt.d.l" => parse_fcvt_d_l(&ops, ctx),
        "fcvt.d.lu" => parse_fcvt_d_lu(&ops, ctx),
        "fcvt.d.s" => parse_fcvt_d_s(&ops, ctx),
        "fcvt.d.w" => parse_fcvt_d_w(&ops, ctx),
        "fcvt.d.wu" => parse_fcvt_d_wu(&ops, ctx),
        "fcvt.h.d" => parse_fcvt_h_d(&ops, ctx),
        "fcvt.h.l" => parse_fcvt_h_l(&ops, ctx),
        "fcvt.h.lu" => parse_fcvt_h_lu(&ops, ctx),
        "fcvt.h.s" => parse_fcvt_h_s(&ops, ctx),
        "fcvt.h.w" => parse_fcvt_h_w(&ops, ctx),
        "fcvt.h.wu" => parse_fcvt_h_wu(&ops, ctx),
        "fcvt.l.d" => parse_fcvt_l_d(&ops, ctx),
        "fcvt.l.h" => parse_fcvt_l_h(&ops, ctx),
        "fcvt.l.s" => parse_fcvt_l_s(&ops, ctx),
        "fcvt.lu.d" => parse_fcvt_lu_d(&ops, ctx),
        "fcvt.lu.h" => parse_fcvt_lu_h(&ops, ctx),
        "fcvt.lu.s" => parse_fcvt_lu_s(&ops, ctx),
        "fcvt.s.bf16" => parse_fcvt_s_bf16(&ops, ctx),
        "fcvt.s.d" => parse_fcvt_s_d(&ops, ctx),
        "fcvt.s.h" => parse_fcvt_s_h(&ops, ctx),
        "fcvt.s.l" => parse_fcvt_s_l(&ops, ctx),
        "fcvt.s.lu" => parse_fcvt_s_lu(&ops, ctx),
        "fcvt.s.w" => parse_fcvt_s_w(&ops, ctx),
        "fcvt.s.wu" => parse_fcvt_s_wu(&ops, ctx),
        "fcvt.w.d" => parse_fcvt_w_d(&ops, ctx),
        "fcvt.w.h" => parse_fcvt_w_h(&ops, ctx),
        "fcvt.w.s" => parse_fcvt_w_s(&ops, ctx),
        "fcvt.wu.d" => parse_fcvt_wu_d(&ops, ctx),
        "fcvt.wu.h" => parse_fcvt_wu_h(&ops, ctx),
        "fcvt.wu.s" => parse_fcvt_wu_s(&ops, ctx),
        "fcvtmod.w.d" => parse_fcvtmod_w_d(&ops, ctx),
        "fdiv.d" => parse_fdiv_d(&ops, ctx),
        "fdiv.h" => parse_fdiv_h(&ops, ctx),
        "fdiv.s" => parse_fdiv_s(&ops, ctx),
        "fence" => parse_fence(&ops),
        "fence.tso" => parse_fence_tso(&ops),
        "feq.d" => parse_feq_d(&ops, ctx),
        "feq.h" => parse_feq_h(&ops, ctx),
        "feq.s" => parse_feq_s(&ops, ctx),
        "fge.d" => parse_fge_d(&ops, ctx),
        "fge.h" => parse_fge_h(&ops, ctx),
        "fge.s" => parse_fge_s(&ops, ctx),
        "fgt.d" => parse_fgt_d(&ops, ctx),
        "fgt.h" => parse_fgt_h(&ops, ctx),
        "fgt.s" => parse_fgt_s(&ops, ctx),
        "flb" => parse_flb(&ops, ctx),
        "fld" => parse_fld(&ops, ctx),
        "fle.d" => parse_fle_d(&ops, ctx),
        "fle.h" => parse_fle_h(&ops, ctx),
        "fle.s" => parse_fle_s(&ops, ctx),
        "fleq.d" => parse_fleq_d(&ops, ctx),
        "fleq.h" => parse_fleq_h(&ops, ctx),
        "fleq.s" => parse_fleq_s(&ops, ctx),
        "flh" => parse_flh(&ops, ctx),
        "fli.d" => parse_fli_d(&ops, ctx),
        "fli.h" => parse_fli_h(&ops, ctx),
        "fli.s" => parse_fli_s(&ops, ctx),
        "flt.d" => parse_flt_d(&ops, ctx),
        "flt.h" => parse_flt_h(&ops, ctx),
        "flt.s" => parse_flt_s(&ops, ctx),
        "fltq.d" => parse_fltq_d(&ops, ctx),
        "fltq.h" => parse_fltq_h(&ops, ctx),
        "fltq.s" => parse_fltq_s(&ops, ctx),
        "flw" => parse_flw(&ops, ctx),
        "fmadd.d" => parse_fmadd_d(&ops, ctx),
        "fmadd.h" => parse_fmadd_h(&ops, ctx),
        "fmadd.s" => parse_fmadd_s(&ops, ctx),
        "fmax.d" => parse_fmax_d(&ops, ctx),
        "fmax.h" => parse_fmax_h(&ops, ctx),
        "fmax.s" => parse_fmax_s(&ops, ctx),
        "fmaxm.d" => parse_fmaxm_d(&ops, ctx),
        "fmaxm.h" => parse_fmaxm_h(&ops, ctx),
        "fmaxm.s" => parse_fmaxm_s(&ops, ctx),
        "fmin.d" => parse_fmin_d(&ops, ctx),
        "fmin.h" => parse_fmin_h(&ops, ctx),
        "fmin.s" => parse_fmin_s(&ops, ctx),
        "fminm.d" => parse_fminm_d(&ops, ctx),
        "fminm.h" => parse_fminm_h(&ops, ctx),
        "fminm.s" => parse_fminm_s(&ops, ctx),
        "fmsub.d" => parse_fmsub_d(&ops, ctx),
        "fmsub.h" => parse_fmsub_h(&ops, ctx),
        "fmsub.s" => parse_fmsub_s(&ops, ctx),
        "fmul.d" => parse_fmul_d(&ops, ctx),
        "fmul.h" => parse_fmul_h(&ops, ctx),
        "fmul.s" => parse_fmul_s(&ops, ctx),
        "fmv.d" => parse_fmv_d(&ops, ctx),
        "fmv.d.x" => parse_fmv_d_x(&ops, ctx),
        "fmv.h" => parse_fmv_h(&ops, ctx),
        "fmv.h.x" => parse_fmv_h_x(&ops, ctx),
        "fmv.s" => parse_fmv_s(&ops, ctx),
        "fmv.w.x" => parse_fmv_w_x(&ops, ctx),
        "fmv.x.d" => parse_fmv_x_d(&ops, ctx),
        "fmv.x.h" => parse_fmv_x_h(&ops, ctx),
        "fmv.x.w" => parse_fmv_x_w(&ops, ctx),
        "fmvh.x.d" => parse_fmvh_x_d(&ops, ctx),
        "fmvp.d.x" => parse_fmvp_d_x(&ops, ctx),
        "fneg.d" => parse_fneg_d(&ops, ctx),
        "fneg.h" => parse_fneg_h(&ops, ctx),
        "fneg.s" => parse_fneg_s(&ops, ctx),
        "fnmadd.d" => parse_fnmadd_d(&ops, ctx),
        "fnmadd.h" => parse_fnmadd_h(&ops, ctx),
        "fnmadd.s" => parse_fnmadd_s(&ops, ctx),
        "fnmsub.d" => parse_fnmsub_d(&ops, ctx),
        "fnmsub.h" => parse_fnmsub_h(&ops, ctx),
        "fnmsub.s" => parse_fnmsub_s(&ops, ctx),
        "frcsr" => parse_frcsr(&ops, ctx),
        "frflags" => parse_frflags(&ops, ctx),
        "fround.d" => parse_fround_d(&ops, ctx),
        "fround.h" => parse_fround_h(&ops, ctx),
        "fround.s" => parse_fround_s(&ops, ctx),
        "froundnx.d" => parse_froundnx_d(&ops, ctx),
        "froundnx.h" => parse_froundnx_h(&ops, ctx),
        "froundnx.s" => parse_froundnx_s(&ops, ctx),
        "frrm" => parse_frrm(&ops, ctx),
        "fsb" => parse_fsb(&ops, ctx),
        "fscsr" => parse_fscsr(&ops, ctx),
        "fsd" => parse_fsd(&ops, ctx),
        "fsflags" => parse_fsflags(&ops, ctx),
        "fsflagsi" => parse_fsflagsi(&ops, ctx),
        "fsgnj.d" => parse_fsgnj_d(&ops, ctx),
        "fsgnj.h" => parse_fsgnj_h(&ops, ctx),
        "fsgnj.s" => parse_fsgnj_s(&ops, ctx),
        "fsgnjn.d" => parse_fsgnjn_d(&ops, ctx),
        "fsgnjn.h" => parse_fsgnjn_h(&ops, ctx),
        "fsgnjn.s" => parse_fsgnjn_s(&ops, ctx),
        "fsgnjx.d" => parse_fsgnjx_d(&ops, ctx),
        "fsgnjx.h" => parse_fsgnjx_h(&ops, ctx),
        "fsgnjx.s" => parse_fsgnjx_s(&ops, ctx),
        "fsh" => parse_fsh(&ops, ctx),
        "fsqrt.d" => parse_fsqrt_d(&ops, ctx),
        "fsqrt.h" => parse_fsqrt_h(&ops, ctx),
        "fsqrt.s" => parse_fsqrt_s(&ops, ctx),
        "fsrm" => parse_fsrm(&ops, ctx),
        "fsrmi" => parse_fsrmi(&ops, ctx),
        "fsub.d" => parse_fsub_d(&ops, ctx),
        "fsub.h" => parse_fsub_h(&ops, ctx),
        "fsub.s" => parse_fsub_s(&ops, ctx),
        "fsw" => parse_fsw(&ops, ctx),
        "hfence.gvma" => parse_hfence_gvma(&ops, ctx),
        "hfence.vvma" => parse_hfence_vvma(&ops, ctx),
        "hinval.gvma" => parse_hinval_gvma(&ops, ctx),
        "hinval.vvma" => parse_hinval_vvma(&ops, ctx),
        "hlv.b" => parse_hlv_b(&ops, ctx),
        "hlv.bu" => parse_hlv_bu(&ops, ctx),
        "hlv.d" => parse_hlv_d(&ops, ctx),
        "hlv.du" => parse_hlv_du(&ops, ctx),
        "hlv.h" => parse_hlv_h(&ops, ctx),
        "hlv.hu" => parse_hlv_hu(&ops, ctx),
        "hlv.w" => parse_hlv_w(&ops, ctx),
        "hlv.wu" => parse_hlv_wu(&ops, ctx),
        "hlvx.b" => parse_hlvx_b(&ops, ctx),
        "hlvx.bu" => parse_hlvx_bu(&ops, ctx),
        "hlvx.d" => parse_hlvx_d(&ops, ctx),
        "hlvx.du" => parse_hlvx_du(&ops, ctx),
        "hlvx.h" => parse_hlvx_h(&ops, ctx),
        "hlvx.hu" => parse_hlvx_hu(&ops, ctx),
        "hlvx.w" => parse_hlvx_w(&ops, ctx),
        "hlvx.wu" => parse_hlvx_wu(&ops, ctx),
        "hsv.b" => parse_hsv_b(&ops, ctx),
        "hsv.d" => parse_hsv_d(&ops, ctx),
        "hsv.h" => parse_hsv_h(&ops, ctx),
        "hsv.w" => parse_hsv_w(&ops, ctx),
        "illegal" => parse_illegal(&ops),
        "j" => parse_j(&ops, l),
        "jal" => parse_jal(&ops),
        "jalr" => parse_jalr(&ops),
        "jr" => parse_jr(&ops),
        "lb" => parse_lb(&ops, ctx),
        "lbu" => parse_lbu(&ops, ctx),
        "ld" => parse_ld(&ops, ctx),
        "ldu" => parse_ldu(&ops, ctx),
        "lh" => parse_lh(&ops, ctx),
        "lhu" => parse_lhu(&ops, ctx),
        "lpad" => parse_lpad(&ops, ctx),
        "lr.b" => parse_lr_b(&ops, ctx),
        "lr.b.aq" => parse_lr_b_aq(&ops, ctx),
        "lr.b.aqrl" => parse_lr_b_aqrl(&ops, ctx),
        "lr.b.rl" => parse_lr_b_rl(&ops, ctx),
        "lr.d" => parse_lr_d(&ops, ctx),
        "lr.d.aq" => parse_lr_d_aq(&ops, ctx),
        "lr.d.aqrl" => parse_lr_d_aqrl(&ops, ctx),
        "lr.d.rl" => parse_lr_d_rl(&ops, ctx),
        "lr.h" => parse_lr_h(&ops, ctx),
        "lr.h.aq" => parse_lr_h_aq(&ops, ctx),
        "lr.h.aqrl" => parse_lr_h_aqrl(&ops, ctx),
        "lr.h.rl" => parse_lr_h_rl(&ops, ctx),
        "lr.w" => parse_lr_w(&ops, ctx),
        "lr.w.aq" => parse_lr_w_aq(&ops, ctx),
        "lr.w.aqrl" => parse_lr_w_aqrl(&ops, ctx),
        "lr.w.rl" => parse_lr_w_rl(&ops, ctx),
        "lui" => parse_lui(&ops),
        "lw" => parse_lw(&ops, ctx),
        "lwu" => parse_lwu(&ops, ctx),
        "lxb" => parse_lxb(&ops, ctx),
        "lxbu" => parse_lxbu(&ops, ctx),
        "lxd" => parse_lxd(&ops, ctx),
        "lxdu" => parse_lxdu(&ops, ctx),
        "lxh" => parse_lxh(&ops, ctx),
        "lxhu" => parse_lxhu(&ops, ctx),
        "lxsb" => parse_lxsb(&ops, ctx),
        "lxsbu" => parse_lxsbu(&ops, ctx),
        "lxsd" => parse_lxsd(&ops, ctx),
        "lxsdu" => parse_lxsdu(&ops, ctx),
        "lxsh" => parse_lxsh(&ops, ctx),
        "lxshu" => parse_lxshu(&ops, ctx),
        "lxsuwb" => parse_lxsuwb(&ops, ctx),
        "lxsuwbu" => parse_lxsuwbu(&ops, ctx),
        "lxsuwd" => parse_lxsuwd(&ops, ctx),
        "lxsuwdu" => parse_lxsuwdu(&ops, ctx),
        "lxsuwh" => parse_lxsuwh(&ops, ctx),
        "lxsuwhu" => parse_lxsuwhu(&ops, ctx),
        "lxsuww" => parse_lxsuww(&ops, ctx),
        "lxsuwwu" => parse_lxsuwwu(&ops, ctx),
        "lxsw" => parse_lxsw(&ops, ctx),
        "lxswu" => parse_lxswu(&ops, ctx),
        "lxw" => parse_lxw(&ops, ctx),
        "lxwu" => parse_lxwu(&ops, ctx),
        "max" => parse_max(&ops, ctx),
        "maxu" => parse_maxu(&ops, ctx),
        "min" => parse_min(&ops, ctx),
        "minu" => parse_minu(&ops, ctx),
        "mop.r.0" => parse_mop_r_0(&ops, ctx),
        "mop.r.1" => parse_mop_r_1(&ops, ctx),
        "mop.r.10" => parse_mop_r_10(&ops, ctx),
        "mop.r.11" => parse_mop_r_11(&ops, ctx),
        "mop.r.12" => parse_mop_r_12(&ops, ctx),
        "mop.r.13" => parse_mop_r_13(&ops, ctx),
        "mop.r.14" => parse_mop_r_14(&ops, ctx),
        "mop.r.15" => parse_mop_r_15(&ops, ctx),
        "mop.r.16" => parse_mop_r_16(&ops, ctx),
        "mop.r.17" => parse_mop_r_17(&ops, ctx),
        "mop.r.18" => parse_mop_r_18(&ops, ctx),
        "mop.r.19" => parse_mop_r_19(&ops, ctx),
        "mop.r.2" => parse_mop_r_2(&ops, ctx),
        "mop.r.20" => parse_mop_r_20(&ops, ctx),
        "mop.r.21" => parse_mop_r_21(&ops, ctx),
        "mop.r.22" => parse_mop_r_22(&ops, ctx),
        "mop.r.23" => parse_mop_r_23(&ops, ctx),
        "mop.r.24" => parse_mop_r_24(&ops, ctx),
        "mop.r.25" => parse_mop_r_25(&ops, ctx),
        "mop.r.26" => parse_mop_r_26(&ops, ctx),
        "mop.r.27" => parse_mop_r_27(&ops, ctx),
        "mop.r.28" => parse_mop_r_28(&ops, ctx),
        "mop.r.29" => parse_mop_r_29(&ops, ctx),
        "mop.r.3" => parse_mop_r_3(&ops, ctx),
        "mop.r.30" => parse_mop_r_30(&ops, ctx),
        "mop.r.31" => parse_mop_r_31(&ops, ctx),
        "mop.r.4" => parse_mop_r_4(&ops, ctx),
        "mop.r.5" => parse_mop_r_5(&ops, ctx),
        "mop.r.6" => parse_mop_r_6(&ops, ctx),
        "mop.r.7" => parse_mop_r_7(&ops, ctx),
        "mop.r.8" => parse_mop_r_8(&ops, ctx),
        "mop.r.9" => parse_mop_r_9(&ops, ctx),
        "mop.rr.0" => parse_mop_rr_0(&ops, ctx),
        "mop.rr.1" => parse_mop_rr_1(&ops, ctx),
        "mop.rr.2" => parse_mop_rr_2(&ops, ctx),
        "mop.rr.3" => parse_mop_rr_3(&ops, ctx),
        "mop.rr.4" => parse_mop_rr_4(&ops, ctx),
        "mop.rr.5" => parse_mop_rr_5(&ops, ctx),
        "mop.rr.6" => parse_mop_rr_6(&ops, ctx),
        "mop.rr.7" => parse_mop_rr_7(&ops, ctx),
        "mret" => parse_mret(&ops),
        "mul" => parse_mul(&ops, ctx),
        "mulh" => parse_mulh(&ops, ctx),
        "mulhsu" => parse_mulhsu(&ops, ctx),
        "mulhu" => parse_mulhu(&ops, ctx),
        "mulw" => parse_mulw(&ops, ctx),
        "mv" => parse_mv(&ops),
        "neg" => parse_neg(&ops),
        "negw" => parse_negw(&ops, ctx),
        "nop" => parse_nop(&ops),
        "not" => parse_not(&ops),
        "ntl.all" => parse_ntl_all(&ops, ctx),
        "ntl.p1" => parse_ntl_p1(&ops, ctx),
        "ntl.pall" => parse_ntl_pall(&ops, ctx),
        "ntl.s1" => parse_ntl_s1(&ops, ctx),
        "or" => parse_or(&ops),
        "orc.b" => parse_orc_b(&ops, ctx),
        "ori" => parse_ori(&ops),
        "orn" => parse_orn(&ops, ctx),
        "pack" => parse_pack(&ops, ctx),
        "packh" => parse_packh(&ops, ctx),
        "packw" => parse_packw(&ops, ctx),
        "pause" => parse_pause(&ops, ctx),
        "prefetch.i" => parse_prefetch_i(&ops, ctx),
        "prefetch.r" => parse_prefetch_r(&ops, ctx),
        "prefetch.w" => parse_prefetch_w(&ops, ctx),
        "rem" => parse_rem(&ops, ctx),
        "remu" => parse_remu(&ops, ctx),
        "remuw" => parse_remuw(&ops, ctx),
        "remw" => parse_remw(&ops, ctx),
        "ret" => parse_ret(&ops),
        "rev8" => parse_rev8(&ops, ctx),
        "rol" => parse_rol(&ops, ctx),
        "rolw" => parse_rolw(&ops, ctx),
        "ror" => parse_ror(&ops, ctx),
        "rori" => parse_rori(&ops, ctx),
        "roriw" => parse_roriw(&ops, ctx),
        "rorw" => parse_rorw(&ops, ctx),
        "sb" => parse_sb(&ops, ctx),
        "sc.b" => parse_sc_b(&ops, ctx),
        "sc.b.aq" => parse_sc_b_aq(&ops, ctx),
        "sc.b.aqrl" => parse_sc_b_aqrl(&ops, ctx),
        "sc.b.rl" => parse_sc_b_rl(&ops, ctx),
        "sc.d" => parse_sc_d(&ops, ctx),
        "sc.d.aq" => parse_sc_d_aq(&ops, ctx),
        "sc.d.aqrl" => parse_sc_d_aqrl(&ops, ctx),
        "sc.d.rl" => parse_sc_d_rl(&ops, ctx),
        "sc.h" => parse_sc_h(&ops, ctx),
        "sc.h.aq" => parse_sc_h_aq(&ops, ctx),
        "sc.h.aqrl" => parse_sc_h_aqrl(&ops, ctx),
        "sc.h.rl" => parse_sc_h_rl(&ops, ctx),
        "sc.w" => parse_sc_w(&ops, ctx),
        "sc.w.aq" => parse_sc_w_aq(&ops, ctx),
        "sc.w.aqrl" => parse_sc_w_aqrl(&ops, ctx),
        "sc.w.rl" => parse_sc_w_rl(&ops, ctx),
        "sd" => parse_sd(&ops, ctx),
        "seqz" => parse_seqz(&ops),
        "sext.b" => parse_sext_b(&ops, ctx),
        "sext.h" => parse_sext_h(&ops, ctx),
        "sext.w" => parse_sext_w(&ops, ctx),
        "sfence.inval.ir" => parse_sfence_inval_ir(&ops, ctx),
        "sfence.vma" => parse_sfence_vma(&ops, ctx),
        "sfence.w.inval" => parse_sfence_w_inval(&ops, ctx),
        "sgtz" => parse_sgtz(&ops),
        "sh" => parse_sh(&ops, ctx),
        "sh1add" => parse_sh1add(&ops, ctx),
        "sh1add.uw" => parse_sh1add_uw(&ops, ctx),
        "sh2add" => parse_sh2add(&ops, ctx),
        "sh2add.uw" => parse_sh2add_uw(&ops, ctx),
        "sh3add" => parse_sh3add(&ops, ctx),
        "sh3add.uw" => parse_sh3add_uw(&ops, ctx),
        "sha256sig0" => parse_sha256sig0(&ops, ctx),
        "sha256sig1" => parse_sha256sig1(&ops, ctx),
        "sha256sum0" => parse_sha256sum0(&ops, ctx),
        "sha256sum1" => parse_sha256sum1(&ops, ctx),
        "sha512sig0" => parse_sha512sig0(&ops, ctx),
        "sha512sig0h" => parse_sha512sig0h(&ops, ctx),
        "sha512sig0l" => parse_sha512sig0l(&ops, ctx),
        "sha512sig1" => parse_sha512sig1(&ops, ctx),
        "sha512sig1h" => parse_sha512sig1h(&ops, ctx),
        "sha512sig1l" => parse_sha512sig1l(&ops, ctx),
        "sha512sum0" => parse_sha512sum0(&ops, ctx),
        "sha512sum0r" => parse_sha512sum0r(&ops, ctx),
        "sha512sum1" => parse_sha512sum1(&ops, ctx),
        "sha512sum1r" => parse_sha512sum1r(&ops, ctx),
        "sinval.vma" => parse_sinval_vma(&ops, ctx),
        "sll" => parse_sll(&ops),
        "slli" => parse_slli(&ops, ctx),
        "slli.uw" => parse_slli_uw(&ops, ctx),
        "slliw" => parse_slliw(&ops, ctx),
        "sllw" => parse_sllw(&ops, ctx),
        "slt" => parse_slt(&ops),
        "slti" => parse_slti(&ops),
        "sltiu" => parse_sltiu(&ops),
        "sltu" => parse_sltu(&ops),
        "sltz" => parse_sltz(&ops),
        "sm3p0" => parse_sm3p0(&ops, ctx),
        "sm3p1" => parse_sm3p1(&ops, ctx),
        "sm4ed" => parse_sm4ed(&ops, ctx),
        "sm4ks" => parse_sm4ks(&ops, ctx),
        "snez" => parse_snez(&ops),
        "sra" => parse_sra(&ops),
        "srai" => parse_srai(&ops, ctx),
        "sraiw" => parse_sraiw(&ops, ctx),
        "sraw" => parse_sraw(&ops, ctx),
        "sret" => parse_sret(&ops),
        "srl" => parse_srl(&ops),
        "srli" => parse_srli(&ops, ctx),
        "srliw" => parse_srliw(&ops, ctx),
        "srlw" => parse_srlw(&ops, ctx),
        "ssamoswap.b" => parse_ssamoswap_b(&ops, ctx),
        "ssamoswap.b.aq" => parse_ssamoswap_b_aq(&ops, ctx),
        "ssamoswap.b.aqrl" => parse_ssamoswap_b_aqrl(&ops, ctx),
        "ssamoswap.b.rl" => parse_ssamoswap_b_rl(&ops, ctx),
        "ssamoswap.d" => parse_ssamoswap_d(&ops, ctx),
        "ssamoswap.d.aq" => parse_ssamoswap_d_aq(&ops, ctx),
        "ssamoswap.d.aqrl" => parse_ssamoswap_d_aqrl(&ops, ctx),
        "ssamoswap.d.rl" => parse_ssamoswap_d_rl(&ops, ctx),
        "ssamoswap.h" => parse_ssamoswap_h(&ops, ctx),
        "ssamoswap.h.aq" => parse_ssamoswap_h_aq(&ops, ctx),
        "ssamoswap.h.aqrl" => parse_ssamoswap_h_aqrl(&ops, ctx),
        "ssamoswap.h.rl" => parse_ssamoswap_h_rl(&ops, ctx),
        "ssamoswap.w" => parse_ssamoswap_w(&ops, ctx),
        "ssamoswap.w.aq" => parse_ssamoswap_w_aq(&ops, ctx),
        "ssamoswap.w.aqrl" => parse_ssamoswap_w_aqrl(&ops, ctx),
        "ssamoswap.w.rl" => parse_ssamoswap_w_rl(&ops, ctx),
        "sspopchk" => parse_sspopchk(&ops, ctx),
        "sspush" => parse_sspush(&ops, ctx),
        "ssrdp" => parse_ssrdp(&ops, ctx),
        "sub" => parse_sub(&ops),
        "subw" => parse_subw(&ops, ctx),
        "sw" => parse_sw(&ops, ctx),
        "unzip" => parse_unzip(&ops, ctx),
        "vaadd.vv" => parse_vaadd_vv(&ops, ctx),
        "vaadd.vx" => parse_vaadd_vx(&ops, ctx),
        "vaaddu.vv" => parse_vaaddu_vv(&ops, ctx),
        "vaaddu.vx" => parse_vaaddu_vx(&ops, ctx),
        "vabd.vv" => parse_vabd_vv(&ops, ctx),
        "vabd.vx" => parse_vabd_vx(&ops, ctx),
        "vabdu.vv" => parse_vabdu_vv(&ops, ctx),
        "vabdu.vx" => parse_vabdu_vx(&ops, ctx),
        "vadc.vim" => parse_vadc_vim(&ops, ctx),
        "vadc.vvm" => parse_vadc_vvm(&ops, ctx),
        "vadc.vxm" => parse_vadc_vxm(&ops, ctx),
        "vadd.vi" => parse_vadd_vi(&ops, ctx),
        "vadd.vv" => parse_vadd_vv(&ops, ctx),
        "vadd.vx" => parse_vadd_vx(&ops, ctx),
        "vaesdf.vs" => parse_vaesdf_vs(&ops, ctx),
        "vaesdf.vv" => parse_vaesdf_vv(&ops, ctx),
        "vaesdm.vs" => parse_vaesdm_vs(&ops, ctx),
        "vaesdm.vv" => parse_vaesdm_vv(&ops, ctx),
        "vaesef.vs" => parse_vaesef_vs(&ops, ctx),
        "vaesef.vv" => parse_vaesef_vv(&ops, ctx),
        "vaesem.vs" => parse_vaesem_vs(&ops, ctx),
        "vaesem.vv" => parse_vaesem_vv(&ops, ctx),
        "vaeskf1.vi" => parse_vaeskf1_vi(&ops, ctx),
        "vaeskf2.vi" => parse_vaeskf2_vi(&ops, ctx),
        "vaesz.vs" => parse_vaesz_vs(&ops, ctx),
        "vand.vi" => parse_vand_vi(&ops, ctx),
        "vand.vv" => parse_vand_vv(&ops, ctx),
        "vand.vx" => parse_vand_vx(&ops, ctx),
        "vandn.vv" => parse_vandn_vv(&ops, ctx),
        "vandn.vx" => parse_vandn_vx(&ops, ctx),
        "vasub.vv" => parse_vasub_vv(&ops, ctx),
        "vasub.vx" => parse_vasub_vx(&ops, ctx),
        "vasubu.vv" => parse_vasubu_vv(&ops, ctx),
        "vasubu.vx" => parse_vasubu_vx(&ops, ctx),
        "vbrev.v" => parse_vbrev_v(&ops, ctx),
        "vbrev8.v" => parse_vbrev8_v(&ops, ctx),
        "vclmul.vv" => parse_vclmul_vv(&ops, ctx),
        "vclmul.vx" => parse_vclmul_vx(&ops, ctx),
        "vclmulh.vv" => parse_vclmulh_vv(&ops, ctx),
        "vclmulh.vx" => parse_vclmulh_vx(&ops, ctx),
        "vclz.v" => parse_vclz_v(&ops, ctx),
        "vcompress.vm" => parse_vcompress_vm(&ops, ctx),
        "vcpop.m" => parse_vcpop_m(&ops, ctx),
        "vcpop.v" => parse_vcpop_v(&ops, ctx),
        "vctz.v" => parse_vctz_v(&ops, ctx),
        "vdiv.vv" => parse_vdiv_vv(&ops, ctx),
        "vdiv.vx" => parse_vdiv_vx(&ops, ctx),
        "vdivu.vv" => parse_vdivu_vv(&ops, ctx),
        "vdivu.vx" => parse_vdivu_vx(&ops, ctx),
        "vfabs.v" => parse_vfabs_v(&ops, ctx),
        "vfadd.vf" => parse_vfadd_vf(&ops, ctx),
        "vfadd.vv" => parse_vfadd_vv(&ops, ctx),
        "vfclass.v" => parse_vfclass_v(&ops, ctx),
        "vfcvt.f.x.v" => parse_vfcvt_f_x_v(&ops, ctx),
        "vfcvt.f.xu.v" => parse_vfcvt_f_xu_v(&ops, ctx),
        "vfcvt.rtz.x.f.v" => parse_vfcvt_rtz_x_f_v(&ops, ctx),
        "vfcvt.rtz.xu.f.v" => parse_vfcvt_rtz_xu_f_v(&ops, ctx),
        "vfcvt.x.f.v" => parse_vfcvt_x_f_v(&ops, ctx),
        "vfcvt.xu.f.v" => parse_vfcvt_xu_f_v(&ops, ctx),
        "vfdiv.vf" => parse_vfdiv_vf(&ops, ctx),
        "vfdiv.vv" => parse_vfdiv_vv(&ops, ctx),
        "vfirst.m" => parse_vfirst_m(&ops, ctx),
        "vfmacc.vf" => parse_vfmacc_vf(&ops, ctx),
        "vfmacc.vv" => parse_vfmacc_vv(&ops, ctx),
        "vfmadd.vf" => parse_vfmadd_vf(&ops, ctx),
        "vfmadd.vv" => parse_vfmadd_vv(&ops, ctx),
        "vfmax.vf" => parse_vfmax_vf(&ops, ctx),
        "vfmax.vv" => parse_vfmax_vv(&ops, ctx),
        "vfmerge.vfm" => parse_vfmerge_vfm(&ops, ctx),
        "vfmin.vf" => parse_vfmin_vf(&ops, ctx),
        "vfmin.vv" => parse_vfmin_vv(&ops, ctx),
        "vfmsac.vf" => parse_vfmsac_vf(&ops, ctx),
        "vfmsac.vv" => parse_vfmsac_vv(&ops, ctx),
        "vfmsub.vf" => parse_vfmsub_vf(&ops, ctx),
        "vfmsub.vv" => parse_vfmsub_vv(&ops, ctx),
        "vfmul.vf" => parse_vfmul_vf(&ops, ctx),
        "vfmul.vv" => parse_vfmul_vv(&ops, ctx),
        "vfmv.f.s" => parse_vfmv_f_s(&ops, ctx),
        "vfmv.s.f" => parse_vfmv_s_f(&ops, ctx),
        "vfmv.v.f" => parse_vfmv_v_f(&ops, ctx),
        "vfncvt.f.f.w" => parse_vfncvt_f_f_w(&ops, ctx),
        "vfncvt.f.x.w" => parse_vfncvt_f_x_w(&ops, ctx),
        "vfncvt.f.xu.w" => parse_vfncvt_f_xu_w(&ops, ctx),
        "vfncvt.rod.f.f.w" => parse_vfncvt_rod_f_f_w(&ops, ctx),
        "vfncvt.rtz.x.f.w" => parse_vfncvt_rtz_x_f_w(&ops, ctx),
        "vfncvt.rtz.xu.f.w" => parse_vfncvt_rtz_xu_f_w(&ops, ctx),
        "vfncvt.x.f.w" => parse_vfncvt_x_f_w(&ops, ctx),
        "vfncvt.xu.f.w" => parse_vfncvt_xu_f_w(&ops, ctx),
        "vfncvtbf16.f.f.w" => parse_vfncvtbf16_f_f_w(&ops, ctx),
        "vfneg.v" => parse_vfneg_v(&ops, ctx),
        "vfnmacc.vf" => parse_vfnmacc_vf(&ops, ctx),
        "vfnmacc.vv" => parse_vfnmacc_vv(&ops, ctx),
        "vfnmadd.vf" => parse_vfnmadd_vf(&ops, ctx),
        "vfnmadd.vv" => parse_vfnmadd_vv(&ops, ctx),
        "vfnmsac.vf" => parse_vfnmsac_vf(&ops, ctx),
        "vfnmsac.vv" => parse_vfnmsac_vv(&ops, ctx),
        "vfnmsub.vf" => parse_vfnmsub_vf(&ops, ctx),
        "vfnmsub.vv" => parse_vfnmsub_vv(&ops, ctx),
        "vfrdiv.vf" => parse_vfrdiv_vf(&ops, ctx),
        "vfrec7.v" => parse_vfrec7_v(&ops, ctx),
        "vfredmax.vs" => parse_vfredmax_vs(&ops, ctx),
        "vfredmin.vs" => parse_vfredmin_vs(&ops, ctx),
        "vfredosum.vs" => parse_vfredosum_vs(&ops, ctx),
        "vfredusum.vs" => parse_vfredusum_vs(&ops, ctx),
        "vfrsqrt7.v" => parse_vfrsqrt7_v(&ops, ctx),
        "vfrsub.vf" => parse_vfrsub_vf(&ops, ctx),
        "vfsgnj.vf" => parse_vfsgnj_vf(&ops, ctx),
        "vfsgnj.vv" => parse_vfsgnj_vv(&ops, ctx),
        "vfsgnjn.vf" => parse_vfsgnjn_vf(&ops, ctx),
        "vfsgnjn.vv" => parse_vfsgnjn_vv(&ops, ctx),
        "vfsgnjx.vf" => parse_vfsgnjx_vf(&ops, ctx),
        "vfsgnjx.vv" => parse_vfsgnjx_vv(&ops, ctx),
        "vfslide1down.vf" => parse_vfslide1down_vf(&ops, ctx),
        "vfslide1up.vf" => parse_vfslide1up_vf(&ops, ctx),
        "vfsqrt.v" => parse_vfsqrt_v(&ops, ctx),
        "vfsub.vf" => parse_vfsub_vf(&ops, ctx),
        "vfsub.vv" => parse_vfsub_vv(&ops, ctx),
        "vfwadd.vf" => parse_vfwadd_vf(&ops, ctx),
        "vfwadd.vv" => parse_vfwadd_vv(&ops, ctx),
        "vfwadd.wf" => parse_vfwadd_wf(&ops, ctx),
        "vfwadd.wv" => parse_vfwadd_wv(&ops, ctx),
        "vfwcvt.f.f.v" => parse_vfwcvt_f_f_v(&ops, ctx),
        "vfwcvt.f.x.v" => parse_vfwcvt_f_x_v(&ops, ctx),
        "vfwcvt.f.xu.v" => parse_vfwcvt_f_xu_v(&ops, ctx),
        "vfwcvt.rtz.x.f.v" => parse_vfwcvt_rtz_x_f_v(&ops, ctx),
        "vfwcvt.rtz.xu.f.v" => parse_vfwcvt_rtz_xu_f_v(&ops, ctx),
        "vfwcvt.x.f.v" => parse_vfwcvt_x_f_v(&ops, ctx),
        "vfwcvt.xu.f.v" => parse_vfwcvt_xu_f_v(&ops, ctx),
        "vfwcvtbf16.f.f.v" => parse_vfwcvtbf16_f_f_v(&ops, ctx),
        "vfwmacc.vf" => parse_vfwmacc_vf(&ops, ctx),
        "vfwmacc.vv" => parse_vfwmacc_vv(&ops, ctx),
        "vfwmaccbf16.vf" => parse_vfwmaccbf16_vf(&ops, ctx),
        "vfwmaccbf16.vv" => parse_vfwmaccbf16_vv(&ops, ctx),
        "vfwmsac.vf" => parse_vfwmsac_vf(&ops, ctx),
        "vfwmsac.vv" => parse_vfwmsac_vv(&ops, ctx),
        "vfwmul.vf" => parse_vfwmul_vf(&ops, ctx),
        "vfwmul.vv" => parse_vfwmul_vv(&ops, ctx),
        "vfwnmacc.vf" => parse_vfwnmacc_vf(&ops, ctx),
        "vfwnmacc.vv" => parse_vfwnmacc_vv(&ops, ctx),
        "vfwnmsac.vf" => parse_vfwnmsac_vf(&ops, ctx),
        "vfwnmsac.vv" => parse_vfwnmsac_vv(&ops, ctx),
        "vfwredosum.vs" => parse_vfwredosum_vs(&ops, ctx),
        "vfwredusum.vs" => parse_vfwredusum_vs(&ops, ctx),
        "vfwsub.vf" => parse_vfwsub_vf(&ops, ctx),
        "vfwsub.vv" => parse_vfwsub_vv(&ops, ctx),
        "vfwsub.wf" => parse_vfwsub_wf(&ops, ctx),
        "vfwsub.wv" => parse_vfwsub_wv(&ops, ctx),
        "vghsh.vv" => parse_vghsh_vv(&ops, ctx),
        "vgmul.vv" => parse_vgmul_vv(&ops, ctx),
        "vid.v" => parse_vid_v(&ops, ctx),
        "viota.m" => parse_viota_m(&ops, ctx),
        "vl1r.v" => parse_vl1r_v(&ops, ctx),
        "vl1re16.v" => parse_vl1re16_v(&ops, ctx),
        "vl1re32.v" => parse_vl1re32_v(&ops, ctx),
        "vl1re64.v" => parse_vl1re64_v(&ops, ctx),
        "vl1re8.v" => parse_vl1re8_v(&ops, ctx),
        "vl2r.v" => parse_vl2r_v(&ops, ctx),
        "vl2re16.v" => parse_vl2re16_v(&ops, ctx),
        "vl2re32.v" => parse_vl2re32_v(&ops, ctx),
        "vl2re64.v" => parse_vl2re64_v(&ops, ctx),
        "vl2re8.v" => parse_vl2re8_v(&ops, ctx),
        "vl4r.v" => parse_vl4r_v(&ops, ctx),
        "vl4re16.v" => parse_vl4re16_v(&ops, ctx),
        "vl4re32.v" => parse_vl4re32_v(&ops, ctx),
        "vl4re64.v" => parse_vl4re64_v(&ops, ctx),
        "vl4re8.v" => parse_vl4re8_v(&ops, ctx),
        "vl8r.v" => parse_vl8r_v(&ops, ctx),
        "vl8re16.v" => parse_vl8re16_v(&ops, ctx),
        "vl8re32.v" => parse_vl8re32_v(&ops, ctx),
        "vl8re64.v" => parse_vl8re64_v(&ops, ctx),
        "vl8re8.v" => parse_vl8re8_v(&ops, ctx),
        "vle16.v" => parse_vle16_v(&ops, ctx),
        "vle16ff.v" => parse_vle16ff_v(&ops, ctx),
        "vle32.v" => parse_vle32_v(&ops, ctx),
        "vle32ff.v" => parse_vle32ff_v(&ops, ctx),
        "vle64.v" => parse_vle64_v(&ops, ctx),
        "vle64ff.v" => parse_vle64ff_v(&ops, ctx),
        "vle8.v" => parse_vle8_v(&ops, ctx),
        "vle8ff.v" => parse_vle8ff_v(&ops, ctx),
        "vlm.v" => parse_vlm_v(&ops, ctx),
        "vloxei16.v" => parse_vloxei16_v(&ops, ctx),
        "vloxei32.v" => parse_vloxei32_v(&ops, ctx),
        "vloxei64.v" => parse_vloxei64_v(&ops, ctx),
        "vloxei8.v" => parse_vloxei8_v(&ops, ctx),
        "vloxseg2ei16.v" => parse_vloxseg2ei16_v(&ops, ctx),
        "vloxseg2ei32.v" => parse_vloxseg2ei32_v(&ops, ctx),
        "vloxseg2ei64.v" => parse_vloxseg2ei64_v(&ops, ctx),
        "vloxseg2ei8.v" => parse_vloxseg2ei8_v(&ops, ctx),
        "vloxseg3ei16.v" => parse_vloxseg3ei16_v(&ops, ctx),
        "vloxseg3ei32.v" => parse_vloxseg3ei32_v(&ops, ctx),
        "vloxseg3ei64.v" => parse_vloxseg3ei64_v(&ops, ctx),
        "vloxseg3ei8.v" => parse_vloxseg3ei8_v(&ops, ctx),
        "vloxseg4ei16.v" => parse_vloxseg4ei16_v(&ops, ctx),
        "vloxseg4ei32.v" => parse_vloxseg4ei32_v(&ops, ctx),
        "vloxseg4ei64.v" => parse_vloxseg4ei64_v(&ops, ctx),
        "vloxseg4ei8.v" => parse_vloxseg4ei8_v(&ops, ctx),
        "vloxseg5ei16.v" => parse_vloxseg5ei16_v(&ops, ctx),
        "vloxseg5ei32.v" => parse_vloxseg5ei32_v(&ops, ctx),
        "vloxseg5ei64.v" => parse_vloxseg5ei64_v(&ops, ctx),
        "vloxseg5ei8.v" => parse_vloxseg5ei8_v(&ops, ctx),
        "vloxseg6ei16.v" => parse_vloxseg6ei16_v(&ops, ctx),
        "vloxseg6ei32.v" => parse_vloxseg6ei32_v(&ops, ctx),
        "vloxseg6ei64.v" => parse_vloxseg6ei64_v(&ops, ctx),
        "vloxseg6ei8.v" => parse_vloxseg6ei8_v(&ops, ctx),
        "vloxseg7ei16.v" => parse_vloxseg7ei16_v(&ops, ctx),
        "vloxseg7ei32.v" => parse_vloxseg7ei32_v(&ops, ctx),
        "vloxseg7ei64.v" => parse_vloxseg7ei64_v(&ops, ctx),
        "vloxseg7ei8.v" => parse_vloxseg7ei8_v(&ops, ctx),
        "vloxseg8ei16.v" => parse_vloxseg8ei16_v(&ops, ctx),
        "vloxseg8ei32.v" => parse_vloxseg8ei32_v(&ops, ctx),
        "vloxseg8ei64.v" => parse_vloxseg8ei64_v(&ops, ctx),
        "vloxseg8ei8.v" => parse_vloxseg8ei8_v(&ops, ctx),
        "vlse16.v" => parse_vlse16_v(&ops, ctx),
        "vlse32.v" => parse_vlse32_v(&ops, ctx),
        "vlse64.v" => parse_vlse64_v(&ops, ctx),
        "vlse8.v" => parse_vlse8_v(&ops, ctx),
        "vlseg2e16.v" => parse_vlseg2e16_v(&ops, ctx),
        "vlseg2e16ff.v" => parse_vlseg2e16ff_v(&ops, ctx),
        "vlseg2e32.v" => parse_vlseg2e32_v(&ops, ctx),
        "vlseg2e32ff.v" => parse_vlseg2e32ff_v(&ops, ctx),
        "vlseg2e64.v" => parse_vlseg2e64_v(&ops, ctx),
        "vlseg2e64ff.v" => parse_vlseg2e64ff_v(&ops, ctx),
        "vlseg2e8.v" => parse_vlseg2e8_v(&ops, ctx),
        "vlseg2e8ff.v" => parse_vlseg2e8ff_v(&ops, ctx),
        "vlseg3e16.v" => parse_vlseg3e16_v(&ops, ctx),
        "vlseg3e16ff.v" => parse_vlseg3e16ff_v(&ops, ctx),
        "vlseg3e32.v" => parse_vlseg3e32_v(&ops, ctx),
        "vlseg3e32ff.v" => parse_vlseg3e32ff_v(&ops, ctx),
        "vlseg3e64.v" => parse_vlseg3e64_v(&ops, ctx),
        "vlseg3e64ff.v" => parse_vlseg3e64ff_v(&ops, ctx),
        "vlseg3e8.v" => parse_vlseg3e8_v(&ops, ctx),
        "vlseg3e8ff.v" => parse_vlseg3e8ff_v(&ops, ctx),
        "vlseg4e16.v" => parse_vlseg4e16_v(&ops, ctx),
        "vlseg4e16ff.v" => parse_vlseg4e16ff_v(&ops, ctx),
        "vlseg4e32.v" => parse_vlseg4e32_v(&ops, ctx),
        "vlseg4e32ff.v" => parse_vlseg4e32ff_v(&ops, ctx),
        "vlseg4e64.v" => parse_vlseg4e64_v(&ops, ctx),
        "vlseg4e64ff.v" => parse_vlseg4e64ff_v(&ops, ctx),
        "vlseg4e8.v" => parse_vlseg4e8_v(&ops, ctx),
        "vlseg4e8ff.v" => parse_vlseg4e8ff_v(&ops, ctx),
        "vlseg5e16.v" => parse_vlseg5e16_v(&ops, ctx),
        "vlseg5e16ff.v" => parse_vlseg5e16ff_v(&ops, ctx),
        "vlseg5e32.v" => parse_vlseg5e32_v(&ops, ctx),
        "vlseg5e32ff.v" => parse_vlseg5e32ff_v(&ops, ctx),
        "vlseg5e64.v" => parse_vlseg5e64_v(&ops, ctx),
        "vlseg5e64ff.v" => parse_vlseg5e64ff_v(&ops, ctx),
        "vlseg5e8.v" => parse_vlseg5e8_v(&ops, ctx),
        "vlseg5e8ff.v" => parse_vlseg5e8ff_v(&ops, ctx),
        "vlseg6e16.v" => parse_vlseg6e16_v(&ops, ctx),
        "vlseg6e16ff.v" => parse_vlseg6e16ff_v(&ops, ctx),
        "vlseg6e32.v" => parse_vlseg6e32_v(&ops, ctx),
        "vlseg6e32ff.v" => parse_vlseg6e32ff_v(&ops, ctx),
        "vlseg6e64.v" => parse_vlseg6e64_v(&ops, ctx),
        "vlseg6e64ff.v" => parse_vlseg6e64ff_v(&ops, ctx),
        "vlseg6e8.v" => parse_vlseg6e8_v(&ops, ctx),
        "vlseg6e8ff.v" => parse_vlseg6e8ff_v(&ops, ctx),
        "vlseg7e16.v" => parse_vlseg7e16_v(&ops, ctx),
        "vlseg7e16ff.v" => parse_vlseg7e16ff_v(&ops, ctx),
        "vlseg7e32.v" => parse_vlseg7e32_v(&ops, ctx),
        "vlseg7e32ff.v" => parse_vlseg7e32ff_v(&ops, ctx),
        "vlseg7e64.v" => parse_vlseg7e64_v(&ops, ctx),
        "vlseg7e64ff.v" => parse_vlseg7e64ff_v(&ops, ctx),
        "vlseg7e8.v" => parse_vlseg7e8_v(&ops, ctx),
        "vlseg7e8ff.v" => parse_vlseg7e8ff_v(&ops, ctx),
        "vlseg8e16.v" => parse_vlseg8e16_v(&ops, ctx),
        "vlseg8e16ff.v" => parse_vlseg8e16ff_v(&ops, ctx),
        "vlseg8e32.v" => parse_vlseg8e32_v(&ops, ctx),
        "vlseg8e32ff.v" => parse_vlseg8e32ff_v(&ops, ctx),
        "vlseg8e64.v" => parse_vlseg8e64_v(&ops, ctx),
        "vlseg8e64ff.v" => parse_vlseg8e64ff_v(&ops, ctx),
        "vlseg8e8.v" => parse_vlseg8e8_v(&ops, ctx),
        "vlseg8e8ff.v" => parse_vlseg8e8ff_v(&ops, ctx),
        "vlsseg2e16.v" => parse_vlsseg2e16_v(&ops, ctx),
        "vlsseg2e32.v" => parse_vlsseg2e32_v(&ops, ctx),
        "vlsseg2e64.v" => parse_vlsseg2e64_v(&ops, ctx),
        "vlsseg2e8.v" => parse_vlsseg2e8_v(&ops, ctx),
        "vlsseg3e16.v" => parse_vlsseg3e16_v(&ops, ctx),
        "vlsseg3e32.v" => parse_vlsseg3e32_v(&ops, ctx),
        "vlsseg3e64.v" => parse_vlsseg3e64_v(&ops, ctx),
        "vlsseg3e8.v" => parse_vlsseg3e8_v(&ops, ctx),
        "vlsseg4e16.v" => parse_vlsseg4e16_v(&ops, ctx),
        "vlsseg4e32.v" => parse_vlsseg4e32_v(&ops, ctx),
        "vlsseg4e64.v" => parse_vlsseg4e64_v(&ops, ctx),
        "vlsseg4e8.v" => parse_vlsseg4e8_v(&ops, ctx),
        "vlsseg5e16.v" => parse_vlsseg5e16_v(&ops, ctx),
        "vlsseg5e32.v" => parse_vlsseg5e32_v(&ops, ctx),
        "vlsseg5e64.v" => parse_vlsseg5e64_v(&ops, ctx),
        "vlsseg5e8.v" => parse_vlsseg5e8_v(&ops, ctx),
        "vlsseg6e16.v" => parse_vlsseg6e16_v(&ops, ctx),
        "vlsseg6e32.v" => parse_vlsseg6e32_v(&ops, ctx),
        "vlsseg6e64.v" => parse_vlsseg6e64_v(&ops, ctx),
        "vlsseg6e8.v" => parse_vlsseg6e8_v(&ops, ctx),
        "vlsseg7e16.v" => parse_vlsseg7e16_v(&ops, ctx),
        "vlsseg7e32.v" => parse_vlsseg7e32_v(&ops, ctx),
        "vlsseg7e64.v" => parse_vlsseg7e64_v(&ops, ctx),
        "vlsseg7e8.v" => parse_vlsseg7e8_v(&ops, ctx),
        "vlsseg8e16.v" => parse_vlsseg8e16_v(&ops, ctx),
        "vlsseg8e32.v" => parse_vlsseg8e32_v(&ops, ctx),
        "vlsseg8e64.v" => parse_vlsseg8e64_v(&ops, ctx),
        "vlsseg8e8.v" => parse_vlsseg8e8_v(&ops, ctx),
        "vluxei16.v" => parse_vluxei16_v(&ops, ctx),
        "vluxei32.v" => parse_vluxei32_v(&ops, ctx),
        "vluxei64.v" => parse_vluxei64_v(&ops, ctx),
        "vluxei8.v" => parse_vluxei8_v(&ops, ctx),
        "vluxseg2ei16.v" => parse_vluxseg2ei16_v(&ops, ctx),
        "vluxseg2ei32.v" => parse_vluxseg2ei32_v(&ops, ctx),
        "vluxseg2ei64.v" => parse_vluxseg2ei64_v(&ops, ctx),
        "vluxseg2ei8.v" => parse_vluxseg2ei8_v(&ops, ctx),
        "vluxseg3ei16.v" => parse_vluxseg3ei16_v(&ops, ctx),
        "vluxseg3ei32.v" => parse_vluxseg3ei32_v(&ops, ctx),
        "vluxseg3ei64.v" => parse_vluxseg3ei64_v(&ops, ctx),
        "vluxseg3ei8.v" => parse_vluxseg3ei8_v(&ops, ctx),
        "vluxseg4ei16.v" => parse_vluxseg4ei16_v(&ops, ctx),
        "vluxseg4ei32.v" => parse_vluxseg4ei32_v(&ops, ctx),
        "vluxseg4ei64.v" => parse_vluxseg4ei64_v(&ops, ctx),
        "vluxseg4ei8.v" => parse_vluxseg4ei8_v(&ops, ctx),
        "vluxseg5ei16.v" => parse_vluxseg5ei16_v(&ops, ctx),
        "vluxseg5ei32.v" => parse_vluxseg5ei32_v(&ops, ctx),
        "vluxseg5ei64.v" => parse_vluxseg5ei64_v(&ops, ctx),
        "vluxseg5ei8.v" => parse_vluxseg5ei8_v(&ops, ctx),
        "vluxseg6ei16.v" => parse_vluxseg6ei16_v(&ops, ctx),
        "vluxseg6ei32.v" => parse_vluxseg6ei32_v(&ops, ctx),
        "vluxseg6ei64.v" => parse_vluxseg6ei64_v(&ops, ctx),
        "vluxseg6ei8.v" => parse_vluxseg6ei8_v(&ops, ctx),
        "vluxseg7ei16.v" => parse_vluxseg7ei16_v(&ops, ctx),
        "vluxseg7ei32.v" => parse_vluxseg7ei32_v(&ops, ctx),
        "vluxseg7ei64.v" => parse_vluxseg7ei64_v(&ops, ctx),
        "vluxseg7ei8.v" => parse_vluxseg7ei8_v(&ops, ctx),
        "vluxseg8ei16.v" => parse_vluxseg8ei16_v(&ops, ctx),
        "vluxseg8ei32.v" => parse_vluxseg8ei32_v(&ops, ctx),
        "vluxseg8ei64.v" => parse_vluxseg8ei64_v(&ops, ctx),
        "vluxseg8ei8.v" => parse_vluxseg8ei8_v(&ops, ctx),
        "vmacc.vv" => parse_vmacc_vv(&ops, ctx),
        "vmacc.vx" => parse_vmacc_vx(&ops, ctx),
        "vmadc.vi" => parse_vmadc_vi(&ops, ctx),
        "vmadc.vim" => parse_vmadc_vim(&ops, ctx),
        "vmadc.vv" => parse_vmadc_vv(&ops, ctx),
        "vmadc.vvm" => parse_vmadc_vvm(&ops, ctx),
        "vmadc.vx" => parse_vmadc_vx(&ops, ctx),
        "vmadc.vxm" => parse_vmadc_vxm(&ops, ctx),
        "vmadd.vv" => parse_vmadd_vv(&ops, ctx),
        "vmadd.vx" => parse_vmadd_vx(&ops, ctx),
        "vmand.mm" => parse_vmand_mm(&ops, ctx),
        "vmandn.mm" => parse_vmandn_mm(&ops, ctx),
        "vmax.vv" => parse_vmax_vv(&ops, ctx),
        "vmax.vx" => parse_vmax_vx(&ops, ctx),
        "vmaxu.vv" => parse_vmaxu_vv(&ops, ctx),
        "vmaxu.vx" => parse_vmaxu_vx(&ops, ctx),
        "vmclr.m" => parse_vmclr_m(&ops, ctx),
        "vmerge.vim" => parse_vmerge_vim(&ops, ctx),
        "vmerge.vvm" => parse_vmerge_vvm(&ops, ctx),
        "vmerge.vxm" => parse_vmerge_vxm(&ops, ctx),
        "vmfeq.vf" => parse_vmfeq_vf(&ops, ctx),
        "vmfeq.vv" => parse_vmfeq_vv(&ops, ctx),
        "vmfge.vf" => parse_vmfge_vf(&ops, ctx),
        "vmfge.vv" => parse_vmfge_vv(&ops, ctx),
        "vmfgt.vf" => parse_vmfgt_vf(&ops, ctx),
        "vmfgt.vv" => parse_vmfgt_vv(&ops, ctx),
        "vmfle.vf" => parse_vmfle_vf(&ops, ctx),
        "vmfle.vv" => parse_vmfle_vv(&ops, ctx),
        "vmflt.vf" => parse_vmflt_vf(&ops, ctx),
        "vmflt.vv" => parse_vmflt_vv(&ops, ctx),
        "vmfne.vf" => parse_vmfne_vf(&ops, ctx),
        "vmfne.vv" => parse_vmfne_vv(&ops, ctx),
        "vmin.vv" => parse_vmin_vv(&ops, ctx),
        "vmin.vx" => parse_vmin_vx(&ops, ctx),
        "vminu.vv" => parse_vminu_vv(&ops, ctx),
        "vminu.vx" => parse_vminu_vx(&ops, ctx),
        "vmmv.m" => parse_vmmv_m(&ops, ctx),
        "vmnand.mm" => parse_vmnand_mm(&ops, ctx),
        "vmnor.mm" => parse_vmnor_mm(&ops, ctx),
        "vmnot.m" => parse_vmnot_m(&ops, ctx),
        "vmor.mm" => parse_vmor_mm(&ops, ctx),
        "vmorn.mm" => parse_vmorn_mm(&ops, ctx),
        "vmsbc.vv" => parse_vmsbc_vv(&ops, ctx),
        "vmsbc.vvm" => parse_vmsbc_vvm(&ops, ctx),
        "vmsbc.vx" => parse_vmsbc_vx(&ops, ctx),
        "vmsbc.vxm" => parse_vmsbc_vxm(&ops, ctx),
        "vmsbf.m" => parse_vmsbf_m(&ops, ctx),
        "vmseq.vi" => parse_vmseq_vi(&ops, ctx),
        "vmseq.vv" => parse_vmseq_vv(&ops, ctx),
        "vmseq.vx" => parse_vmseq_vx(&ops, ctx),
        "vmset.m" => parse_vmset_m(&ops, ctx),
        "vmsge.vi" => parse_vmsge_vi(&ops, ctx),
        "vmsge.vv" => parse_vmsge_vv(&ops, ctx),
        "vmsgeu.vv" => parse_vmsgeu_vv(&ops, ctx),
        "vmsgt.vi" => parse_vmsgt_vi(&ops, ctx),
        "vmsgt.vv" => parse_vmsgt_vv(&ops, ctx),
        "vmsgt.vx" => parse_vmsgt_vx(&ops, ctx),
        "vmsgtu.vi" => parse_vmsgtu_vi(&ops, ctx),
        "vmsgtu.vv" => parse_vmsgtu_vv(&ops, ctx),
        "vmsgtu.vx" => parse_vmsgtu_vx(&ops, ctx),
        "vmsif.m" => parse_vmsif_m(&ops, ctx),
        "vmsle.vi" => parse_vmsle_vi(&ops, ctx),
        "vmsle.vv" => parse_vmsle_vv(&ops, ctx),
        "vmsle.vx" => parse_vmsle_vx(&ops, ctx),
        "vmsleu.vi" => parse_vmsleu_vi(&ops, ctx),
        "vmsleu.vv" => parse_vmsleu_vv(&ops, ctx),
        "vmsleu.vx" => parse_vmsleu_vx(&ops, ctx),
        "vmslt.vi" => parse_vmslt_vi(&ops, ctx),
        "vmslt.vv" => parse_vmslt_vv(&ops, ctx),
        "vmslt.vx" => parse_vmslt_vx(&ops, ctx),
        "vmsltu.vi" => parse_vmsltu_vi(&ops, ctx),
        "vmsltu.vv" => parse_vmsltu_vv(&ops, ctx),
        "vmsltu.vx" => parse_vmsltu_vx(&ops, ctx),
        "vmsne.vi" => parse_vmsne_vi(&ops, ctx),
        "vmsne.vv" => parse_vmsne_vv(&ops, ctx),
        "vmsne.vx" => parse_vmsne_vx(&ops, ctx),
        "vmsof.m" => parse_vmsof_m(&ops, ctx),
        "vmul.vv" => parse_vmul_vv(&ops, ctx),
        "vmul.vx" => parse_vmul_vx(&ops, ctx),
        "vmulh.vv" => parse_vmulh_vv(&ops, ctx),
        "vmulh.vx" => parse_vmulh_vx(&ops, ctx),
        "vmulhsu.vv" => parse_vmulhsu_vv(&ops, ctx),
        "vmulhsu.vx" => parse_vmulhsu_vx(&ops, ctx),
        "vmulhu.vv" => parse_vmulhu_vv(&ops, ctx),
        "vmulhu.vx" => parse_vmulhu_vx(&ops, ctx),
        "vmv.s.x" => parse_vmv_s_x(&ops, ctx),
        "vmv.v.i" => parse_vmv_v_i(&ops, ctx),
        "vmv.v.v" => parse_vmv_v_v(&ops, ctx),
        "vmv.v.x" => parse_vmv_v_x(&ops, ctx),
        "vmv.x.s" => parse_vmv_x_s(&ops, ctx),
        "vmv1r.v" => parse_vmv1r_v(&ops, ctx),
        "vmv2r.v" => parse_vmv2r_v(&ops, ctx),
        "vmv4r.v" => parse_vmv4r_v(&ops, ctx),
        "vmv8r.v" => parse_vmv8r_v(&ops, ctx),
        "vmxnor.mm" => parse_vmxnor_mm(&ops, ctx),
        "vmxor.mm" => parse_vmxor_mm(&ops, ctx),
        "vnclip.wi" => parse_vnclip_wi(&ops, ctx),
        "vnclip.wv" => parse_vnclip_wv(&ops, ctx),
        "vnclip.wx" => parse_vnclip_wx(&ops, ctx),
        "vnclipu.wi" => parse_vnclipu_wi(&ops, ctx),
        "vnclipu.wv" => parse_vnclipu_wv(&ops, ctx),
        "vnclipu.wx" => parse_vnclipu_wx(&ops, ctx),
        "vncvt.x.x.w" => parse_vncvt_x_x_w(&ops, ctx),
        "vneg.v" => parse_vneg_v(&ops, ctx),
        "vnmsac.vv" => parse_vnmsac_vv(&ops, ctx),
        "vnmsac.vx" => parse_vnmsac_vx(&ops, ctx),
        "vnmsub.vv" => parse_vnmsub_vv(&ops, ctx),
        "vnmsub.vx" => parse_vnmsub_vx(&ops, ctx),
        "vnot.v" => parse_vnot_v(&ops, ctx),
        "vnsra.wi" => parse_vnsra_wi(&ops, ctx),
        "vnsra.wv" => parse_vnsra_wv(&ops, ctx),
        "vnsra.wx" => parse_vnsra_wx(&ops, ctx),
        "vnsrl.wi" => parse_vnsrl_wi(&ops, ctx),
        "vnsrl.wv" => parse_vnsrl_wv(&ops, ctx),
        "vnsrl.wx" => parse_vnsrl_wx(&ops, ctx),
        "vor.vi" => parse_vor_vi(&ops, ctx),
        "vor.vv" => parse_vor_vv(&ops, ctx),
        "vor.vx" => parse_vor_vx(&ops, ctx),
        "vredand.vs" => parse_vredand_vs(&ops, ctx),
        "vredmax.vs" => parse_vredmax_vs(&ops, ctx),
        "vredmaxu.vs" => parse_vredmaxu_vs(&ops, ctx),
        "vredmin.vs" => parse_vredmin_vs(&ops, ctx),
        "vredminu.vs" => parse_vredminu_vs(&ops, ctx),
        "vredor.vs" => parse_vredor_vs(&ops, ctx),
        "vredsum.vs" => parse_vredsum_vs(&ops, ctx),
        "vredxor.vs" => parse_vredxor_vs(&ops, ctx),
        "vrem.vv" => parse_vrem_vv(&ops, ctx),
        "vrem.vx" => parse_vrem_vx(&ops, ctx),
        "vremu.vv" => parse_vremu_vv(&ops, ctx),
        "vremu.vx" => parse_vremu_vx(&ops, ctx),
        "vrev8.v" => parse_vrev8_v(&ops, ctx),
        "vrgather.vi" => parse_vrgather_vi(&ops, ctx),
        "vrgather.vv" => parse_vrgather_vv(&ops, ctx),
        "vrgather.vx" => parse_vrgather_vx(&ops, ctx),
        "vrgatherei16.vv" => parse_vrgatherei16_vv(&ops, ctx),
        "vrol.vv" => parse_vrol_vv(&ops, ctx),
        "vrol.vx" => parse_vrol_vx(&ops, ctx),
        "vror.vi" => parse_vror_vi(&ops, ctx),
        "vror.vv" => parse_vror_vv(&ops, ctx),
        "vror.vx" => parse_vror_vx(&ops, ctx),
        "vrsub.vi" => parse_vrsub_vi(&ops, ctx),
        "vrsub.vx" => parse_vrsub_vx(&ops, ctx),
        "vs1r.v" => parse_vs1r_v(&ops, ctx),
        "vs2r.v" => parse_vs2r_v(&ops, ctx),
        "vs4r.v" => parse_vs4r_v(&ops, ctx),
        "vs8r.v" => parse_vs8r_v(&ops, ctx),
        "vsadd.vi" => parse_vsadd_vi(&ops, ctx),
        "vsadd.vv" => parse_vsadd_vv(&ops, ctx),
        "vsadd.vx" => parse_vsadd_vx(&ops, ctx),
        "vsaddu.vi" => parse_vsaddu_vi(&ops, ctx),
        "vsaddu.vv" => parse_vsaddu_vv(&ops, ctx),
        "vsaddu.vx" => parse_vsaddu_vx(&ops, ctx),
        "vsbc.vvm" => parse_vsbc_vvm(&ops, ctx),
        "vsbc.vxm" => parse_vsbc_vxm(&ops, ctx),
        "vse16.v" => parse_vse16_v(&ops, ctx),
        "vse32.v" => parse_vse32_v(&ops, ctx),
        "vse64.v" => parse_vse64_v(&ops, ctx),
        "vse8.v" => parse_vse8_v(&ops, ctx),
        "vsetivli" => parse_vsetivli(&ops, ctx),
        "vsetvl" => parse_vsetvl(&ops, ctx),
        "vsetvli" => parse_vsetvli(&ops, ctx),
        "vsext.vf2" => parse_vsext_vf2(&ops, ctx),
        "vsext.vf4" => parse_vsext_vf4(&ops, ctx),
        "vsext.vf8" => parse_vsext_vf8(&ops, ctx),
        "vsha2ch.vv" => parse_vsha2ch_vv(&ops, ctx),
        "vsha2cl.vv" => parse_vsha2cl_vv(&ops, ctx),
        "vsha2ms.vv" => parse_vsha2ms_vv(&ops, ctx),
        "vslide1down.vx" => parse_vslide1down_vx(&ops, ctx),
        "vslide1up.vx" => parse_vslide1up_vx(&ops, ctx),
        "vslidedown.vi" => parse_vslidedown_vi(&ops, ctx),
        "vslidedown.vx" => parse_vslidedown_vx(&ops, ctx),
        "vslideup.vi" => parse_vslideup_vi(&ops, ctx),
        "vslideup.vx" => parse_vslideup_vx(&ops, ctx),
        "vsll.vi" => parse_vsll_vi(&ops, ctx),
        "vsll.vv" => parse_vsll_vv(&ops, ctx),
        "vsll.vx" => parse_vsll_vx(&ops, ctx),
        "vsm.v" => parse_vsm_v(&ops, ctx),
        "vsm3c.vi" => parse_vsm3c_vi(&ops, ctx),
        "vsm3me.vv" => parse_vsm3me_vv(&ops, ctx),
        "vsm4k.vi" => parse_vsm4k_vi(&ops, ctx),
        "vsm4r.vs" => parse_vsm4r_vs(&ops, ctx),
        "vsm4r.vv" => parse_vsm4r_vv(&ops, ctx),
        "vsmul.vv" => parse_vsmul_vv(&ops, ctx),
        "vsmul.vx" => parse_vsmul_vx(&ops, ctx),
        "vsoxei16.v" => parse_vsoxei16_v(&ops, ctx),
        "vsoxei32.v" => parse_vsoxei32_v(&ops, ctx),
        "vsoxei64.v" => parse_vsoxei64_v(&ops, ctx),
        "vsoxei8.v" => parse_vsoxei8_v(&ops, ctx),
        "vsoxseg2ei16.v" => parse_vsoxseg2ei16_v(&ops, ctx),
        "vsoxseg2ei32.v" => parse_vsoxseg2ei32_v(&ops, ctx),
        "vsoxseg2ei64.v" => parse_vsoxseg2ei64_v(&ops, ctx),
        "vsoxseg2ei8.v" => parse_vsoxseg2ei8_v(&ops, ctx),
        "vsoxseg3ei16.v" => parse_vsoxseg3ei16_v(&ops, ctx),
        "vsoxseg3ei32.v" => parse_vsoxseg3ei32_v(&ops, ctx),
        "vsoxseg3ei64.v" => parse_vsoxseg3ei64_v(&ops, ctx),
        "vsoxseg3ei8.v" => parse_vsoxseg3ei8_v(&ops, ctx),
        "vsoxseg4ei16.v" => parse_vsoxseg4ei16_v(&ops, ctx),
        "vsoxseg4ei32.v" => parse_vsoxseg4ei32_v(&ops, ctx),
        "vsoxseg4ei64.v" => parse_vsoxseg4ei64_v(&ops, ctx),
        "vsoxseg4ei8.v" => parse_vsoxseg4ei8_v(&ops, ctx),
        "vsoxseg5ei16.v" => parse_vsoxseg5ei16_v(&ops, ctx),
        "vsoxseg5ei32.v" => parse_vsoxseg5ei32_v(&ops, ctx),
        "vsoxseg5ei64.v" => parse_vsoxseg5ei64_v(&ops, ctx),
        "vsoxseg5ei8.v" => parse_vsoxseg5ei8_v(&ops, ctx),
        "vsoxseg6ei16.v" => parse_vsoxseg6ei16_v(&ops, ctx),
        "vsoxseg6ei32.v" => parse_vsoxseg6ei32_v(&ops, ctx),
        "vsoxseg6ei64.v" => parse_vsoxseg6ei64_v(&ops, ctx),
        "vsoxseg6ei8.v" => parse_vsoxseg6ei8_v(&ops, ctx),
        "vsoxseg7ei16.v" => parse_vsoxseg7ei16_v(&ops, ctx),
        "vsoxseg7ei32.v" => parse_vsoxseg7ei32_v(&ops, ctx),
        "vsoxseg7ei64.v" => parse_vsoxseg7ei64_v(&ops, ctx),
        "vsoxseg7ei8.v" => parse_vsoxseg7ei8_v(&ops, ctx),
        "vsoxseg8ei16.v" => parse_vsoxseg8ei16_v(&ops, ctx),
        "vsoxseg8ei32.v" => parse_vsoxseg8ei32_v(&ops, ctx),
        "vsoxseg8ei64.v" => parse_vsoxseg8ei64_v(&ops, ctx),
        "vsoxseg8ei8.v" => parse_vsoxseg8ei8_v(&ops, ctx),
        "vsra.vi" => parse_vsra_vi(&ops, ctx),
        "vsra.vv" => parse_vsra_vv(&ops, ctx),
        "vsra.vx" => parse_vsra_vx(&ops, ctx),
        "vsrl.vi" => parse_vsrl_vi(&ops, ctx),
        "vsrl.vv" => parse_vsrl_vv(&ops, ctx),
        "vsrl.vx" => parse_vsrl_vx(&ops, ctx),
        "vsse16.v" => parse_vsse16_v(&ops, ctx),
        "vsse32.v" => parse_vsse32_v(&ops, ctx),
        "vsse64.v" => parse_vsse64_v(&ops, ctx),
        "vsse8.v" => parse_vsse8_v(&ops, ctx),
        "vsseg2e16.v" => parse_vsseg2e16_v(&ops, ctx),
        "vsseg2e32.v" => parse_vsseg2e32_v(&ops, ctx),
        "vsseg2e64.v" => parse_vsseg2e64_v(&ops, ctx),
        "vsseg2e8.v" => parse_vsseg2e8_v(&ops, ctx),
        "vsseg3e16.v" => parse_vsseg3e16_v(&ops, ctx),
        "vsseg3e32.v" => parse_vsseg3e32_v(&ops, ctx),
        "vsseg3e64.v" => parse_vsseg3e64_v(&ops, ctx),
        "vsseg3e8.v" => parse_vsseg3e8_v(&ops, ctx),
        "vsseg4e16.v" => parse_vsseg4e16_v(&ops, ctx),
        "vsseg4e32.v" => parse_vsseg4e32_v(&ops, ctx),
        "vsseg4e64.v" => parse_vsseg4e64_v(&ops, ctx),
        "vsseg4e8.v" => parse_vsseg4e8_v(&ops, ctx),
        "vsseg5e16.v" => parse_vsseg5e16_v(&ops, ctx),
        "vsseg5e32.v" => parse_vsseg5e32_v(&ops, ctx),
        "vsseg5e64.v" => parse_vsseg5e64_v(&ops, ctx),
        "vsseg5e8.v" => parse_vsseg5e8_v(&ops, ctx),
        "vsseg6e16.v" => parse_vsseg6e16_v(&ops, ctx),
        "vsseg6e32.v" => parse_vsseg6e32_v(&ops, ctx),
        "vsseg6e64.v" => parse_vsseg6e64_v(&ops, ctx),
        "vsseg6e8.v" => parse_vsseg6e8_v(&ops, ctx),
        "vsseg7e16.v" => parse_vsseg7e16_v(&ops, ctx),
        "vsseg7e32.v" => parse_vsseg7e32_v(&ops, ctx),
        "vsseg7e64.v" => parse_vsseg7e64_v(&ops, ctx),
        "vsseg7e8.v" => parse_vsseg7e8_v(&ops, ctx),
        "vsseg8e16.v" => parse_vsseg8e16_v(&ops, ctx),
        "vsseg8e32.v" => parse_vsseg8e32_v(&ops, ctx),
        "vsseg8e64.v" => parse_vsseg8e64_v(&ops, ctx),
        "vsseg8e8.v" => parse_vsseg8e8_v(&ops, ctx),
        "vssra.vi" => parse_vssra_vi(&ops, ctx),
        "vssra.vv" => parse_vssra_vv(&ops, ctx),
        "vssra.vx" => parse_vssra_vx(&ops, ctx),
        "vssrl.vi" => parse_vssrl_vi(&ops, ctx),
        "vssrl.vv" => parse_vssrl_vv(&ops, ctx),
        "vssrl.vx" => parse_vssrl_vx(&ops, ctx),
        "vssseg2e16.v" => parse_vssseg2e16_v(&ops, ctx),
        "vssseg2e32.v" => parse_vssseg2e32_v(&ops, ctx),
        "vssseg2e64.v" => parse_vssseg2e64_v(&ops, ctx),
        "vssseg2e8.v" => parse_vssseg2e8_v(&ops, ctx),
        "vssseg3e16.v" => parse_vssseg3e16_v(&ops, ctx),
        "vssseg3e32.v" => parse_vssseg3e32_v(&ops, ctx),
        "vssseg3e64.v" => parse_vssseg3e64_v(&ops, ctx),
        "vssseg3e8.v" => parse_vssseg3e8_v(&ops, ctx),
        "vssseg4e16.v" => parse_vssseg4e16_v(&ops, ctx),
        "vssseg4e32.v" => parse_vssseg4e32_v(&ops, ctx),
        "vssseg4e64.v" => parse_vssseg4e64_v(&ops, ctx),
        "vssseg4e8.v" => parse_vssseg4e8_v(&ops, ctx),
        "vssseg5e16.v" => parse_vssseg5e16_v(&ops, ctx),
        "vssseg5e32.v" => parse_vssseg5e32_v(&ops, ctx),
        "vssseg5e64.v" => parse_vssseg5e64_v(&ops, ctx),
        "vssseg5e8.v" => parse_vssseg5e8_v(&ops, ctx),
        "vssseg6e16.v" => parse_vssseg6e16_v(&ops, ctx),
        "vssseg6e32.v" => parse_vssseg6e32_v(&ops, ctx),
        "vssseg6e64.v" => parse_vssseg6e64_v(&ops, ctx),
        "vssseg6e8.v" => parse_vssseg6e8_v(&ops, ctx),
        "vssseg7e16.v" => parse_vssseg7e16_v(&ops, ctx),
        "vssseg7e32.v" => parse_vssseg7e32_v(&ops, ctx),
        "vssseg7e64.v" => parse_vssseg7e64_v(&ops, ctx),
        "vssseg7e8.v" => parse_vssseg7e8_v(&ops, ctx),
        "vssseg8e16.v" => parse_vssseg8e16_v(&ops, ctx),
        "vssseg8e32.v" => parse_vssseg8e32_v(&ops, ctx),
        "vssseg8e64.v" => parse_vssseg8e64_v(&ops, ctx),
        "vssseg8e8.v" => parse_vssseg8e8_v(&ops, ctx),
        "vssub.vv" => parse_vssub_vv(&ops, ctx),
        "vssub.vx" => parse_vssub_vx(&ops, ctx),
        "vssubu.vv" => parse_vssubu_vv(&ops, ctx),
        "vssubu.vx" => parse_vssubu_vx(&ops, ctx),
        "vsub.vv" => parse_vsub_vv(&ops, ctx),
        "vsub.vx" => parse_vsub_vx(&ops, ctx),
        "vsuxei16.v" => parse_vsuxei16_v(&ops, ctx),
        "vsuxei32.v" => parse_vsuxei32_v(&ops, ctx),
        "vsuxei64.v" => parse_vsuxei64_v(&ops, ctx),
        "vsuxei8.v" => parse_vsuxei8_v(&ops, ctx),
        "vsuxseg2ei16.v" => parse_vsuxseg2ei16_v(&ops, ctx),
        "vsuxseg2ei32.v" => parse_vsuxseg2ei32_v(&ops, ctx),
        "vsuxseg2ei64.v" => parse_vsuxseg2ei64_v(&ops, ctx),
        "vsuxseg2ei8.v" => parse_vsuxseg2ei8_v(&ops, ctx),
        "vsuxseg3ei16.v" => parse_vsuxseg3ei16_v(&ops, ctx),
        "vsuxseg3ei32.v" => parse_vsuxseg3ei32_v(&ops, ctx),
        "vsuxseg3ei64.v" => parse_vsuxseg3ei64_v(&ops, ctx),
        "vsuxseg3ei8.v" => parse_vsuxseg3ei8_v(&ops, ctx),
        "vsuxseg4ei16.v" => parse_vsuxseg4ei16_v(&ops, ctx),
        "vsuxseg4ei32.v" => parse_vsuxseg4ei32_v(&ops, ctx),
        "vsuxseg4ei64.v" => parse_vsuxseg4ei64_v(&ops, ctx),
        "vsuxseg4ei8.v" => parse_vsuxseg4ei8_v(&ops, ctx),
        "vsuxseg5ei16.v" => parse_vsuxseg5ei16_v(&ops, ctx),
        "vsuxseg5ei32.v" => parse_vsuxseg5ei32_v(&ops, ctx),
        "vsuxseg5ei64.v" => parse_vsuxseg5ei64_v(&ops, ctx),
        "vsuxseg5ei8.v" => parse_vsuxseg5ei8_v(&ops, ctx),
        "vsuxseg6ei16.v" => parse_vsuxseg6ei16_v(&ops, ctx),
        "vsuxseg6ei32.v" => parse_vsuxseg6ei32_v(&ops, ctx),
        "vsuxseg6ei64.v" => parse_vsuxseg6ei64_v(&ops, ctx),
        "vsuxseg6ei8.v" => parse_vsuxseg6ei8_v(&ops, ctx),
        "vsuxseg7ei16.v" => parse_vsuxseg7ei16_v(&ops, ctx),
        "vsuxseg7ei32.v" => parse_vsuxseg7ei32_v(&ops, ctx),
        "vsuxseg7ei64.v" => parse_vsuxseg7ei64_v(&ops, ctx),
        "vsuxseg7ei8.v" => parse_vsuxseg7ei8_v(&ops, ctx),
        "vsuxseg8ei16.v" => parse_vsuxseg8ei16_v(&ops, ctx),
        "vsuxseg8ei32.v" => parse_vsuxseg8ei32_v(&ops, ctx),
        "vsuxseg8ei64.v" => parse_vsuxseg8ei64_v(&ops, ctx),
        "vsuxseg8ei8.v" => parse_vsuxseg8ei8_v(&ops, ctx),
        "vwabda.vv" => parse_vwabda_vv(&ops, ctx),
        "vwabda.vx" => parse_vwabda_vx(&ops, ctx),
        "vwabdau.vv" => parse_vwabdau_vv(&ops, ctx),
        "vwabdau.vx" => parse_vwabdau_vx(&ops, ctx),
        "vwadd.vv" => parse_vwadd_vv(&ops, ctx),
        "vwadd.vx" => parse_vwadd_vx(&ops, ctx),
        "vwadd.wv" => parse_vwadd_wv(&ops, ctx),
        "vwadd.wx" => parse_vwadd_wx(&ops, ctx),
        "vwaddu.vv" => parse_vwaddu_vv(&ops, ctx),
        "vwaddu.vx" => parse_vwaddu_vx(&ops, ctx),
        "vwaddu.wv" => parse_vwaddu_wv(&ops, ctx),
        "vwaddu.wx" => parse_vwaddu_wx(&ops, ctx),
        "vwcvt.x.x.v" => parse_vwcvt_x_x_v(&ops, ctx),
        "vwcvtu.x.x.v" => parse_vwcvtu_x_x_v(&ops, ctx),
        "vwmacc.vv" => parse_vwmacc_vv(&ops, ctx),
        "vwmacc.vx" => parse_vwmacc_vx(&ops, ctx),
        "vwmaccsu.vv" => parse_vwmaccsu_vv(&ops, ctx),
        "vwmaccsu.vx" => parse_vwmaccsu_vx(&ops, ctx),
        "vwmaccu.vv" => parse_vwmaccu_vv(&ops, ctx),
        "vwmaccu.vx" => parse_vwmaccu_vx(&ops, ctx),
        "vwmaccus.vx" => parse_vwmaccus_vx(&ops, ctx),
        "vwmul.vv" => parse_vwmul_vv(&ops, ctx),
        "vwmul.vx" => parse_vwmul_vx(&ops, ctx),
        "vwmulsu.vv" => parse_vwmulsu_vv(&ops, ctx),
        "vwmulsu.vx" => parse_vwmulsu_vx(&ops, ctx),
        "vwmulu.vv" => parse_vwmulu_vv(&ops, ctx),
        "vwmulu.vx" => parse_vwmulu_vx(&ops, ctx),
        "vwredsum.vs" => parse_vwredsum_vs(&ops, ctx),
        "vwredsumu.vs" => parse_vwredsumu_vs(&ops, ctx),
        "vwsll.vi" => parse_vwsll_vi(&ops, ctx),
        "vwsll.vv" => parse_vwsll_vv(&ops, ctx),
        "vwsll.vx" => parse_vwsll_vx(&ops, ctx),
        "vwsub.vv" => parse_vwsub_vv(&ops, ctx),
        "vwsub.vx" => parse_vwsub_vx(&ops, ctx),
        "vwsub.wv" => parse_vwsub_wv(&ops, ctx),
        "vwsub.wx" => parse_vwsub_wx(&ops, ctx),
        "vwsubu.vv" => parse_vwsubu_vv(&ops, ctx),
        "vwsubu.vx" => parse_vwsubu_vx(&ops, ctx),
        "vwsubu.wv" => parse_vwsubu_wv(&ops, ctx),
        "vwsubu.wx" => parse_vwsubu_wx(&ops, ctx),
        "vxor.vi" => parse_vxor_vi(&ops, ctx),
        "vxor.vv" => parse_vxor_vv(&ops, ctx),
        "vxor.vx" => parse_vxor_vx(&ops, ctx),
        "vzext.vf2" => parse_vzext_vf2(&ops, ctx),
        "vzext.vf4" => parse_vzext_vf4(&ops, ctx),
        "vzext.vf8" => parse_vzext_vf8(&ops, ctx),
        "wfi" => parse_wfi(&ops),
        "wrs.nto" => parse_wrs_nto(&ops, ctx),
        "wrs.sto" => parse_wrs_sto(&ops, ctx),
        "xnor" => parse_xnor(&ops, ctx),
        "xor" => parse_xor(&ops),
        "xori" => parse_xori(&ops),
        "xperm4" => parse_xperm4(&ops, ctx),
        "xperm8" => parse_xperm8(&ops, ctx),
        "zext.b" => parse_zext_b(&ops),
        "zext.h" => parse_zext_h(&ops, ctx),
        "zip" => parse_zip(&ops, ctx),
        _ => err!("`{ident}` is not a recognized instruction"),
    }
}
pub fn csr_code(s: &str) -> Option<BitVector<12>> {
    match s {
        "cycle" => Some(BitVector::<12>::new(0b110000000000)),
        "cycleh" => Some(BitVector::<12>::new(0b110010000000)),
        "fcsr" => Some(BitVector::<12>::new(0b000000000011)),
        "fflags" => Some(BitVector::<12>::new(0b000000000001)),
        "frm" => Some(BitVector::<12>::new(0b000000000010)),
        "hcontext" => Some(BitVector::<12>::new(0b011010101000)),
        "hcounteren" => Some(BitVector::<12>::new(0b011000000110)),
        "hedeleg" => Some(BitVector::<12>::new(0b011000000010)),
        "hedelegh" => Some(BitVector::<12>::new(0b011000010010)),
        "henvcfg" => Some(BitVector::<12>::new(0b011000001010)),
        "henvcfgh" => Some(BitVector::<12>::new(0b011000011010)),
        "hgatp" => Some(BitVector::<12>::new(0b011010000000)),
        "hgeie" => Some(BitVector::<12>::new(0b011000000111)),
        "hgeip" => Some(BitVector::<12>::new(0b111000010010)),
        "hideleg" => Some(BitVector::<12>::new(0b011000000011)),
        "hie" => Some(BitVector::<12>::new(0b011000000100)),
        "hip" => Some(BitVector::<12>::new(0b011001000100)),
        "hpmcounter10" => Some(BitVector::<12>::new(0b110000001010)),
        "hpmcounter10h" => Some(BitVector::<12>::new(0b110010001010)),
        "hpmcounter11" => Some(BitVector::<12>::new(0b110000001011)),
        "hpmcounter11h" => Some(BitVector::<12>::new(0b110010001011)),
        "hpmcounter12" => Some(BitVector::<12>::new(0b110000001100)),
        "hpmcounter12h" => Some(BitVector::<12>::new(0b110010001100)),
        "hpmcounter13" => Some(BitVector::<12>::new(0b110000001101)),
        "hpmcounter13h" => Some(BitVector::<12>::new(0b110010001101)),
        "hpmcounter14" => Some(BitVector::<12>::new(0b110000001110)),
        "hpmcounter14h" => Some(BitVector::<12>::new(0b110010001110)),
        "hpmcounter15" => Some(BitVector::<12>::new(0b110000001111)),
        "hpmcounter15h" => Some(BitVector::<12>::new(0b110010001111)),
        "hpmcounter16" => Some(BitVector::<12>::new(0b110000010000)),
        "hpmcounter16h" => Some(BitVector::<12>::new(0b110010010000)),
        "hpmcounter17" => Some(BitVector::<12>::new(0b110000010001)),
        "hpmcounter17h" => Some(BitVector::<12>::new(0b110010010001)),
        "hpmcounter18" => Some(BitVector::<12>::new(0b110000010010)),
        "hpmcounter18h" => Some(BitVector::<12>::new(0b110010010010)),
        "hpmcounter19" => Some(BitVector::<12>::new(0b110000010011)),
        "hpmcounter19h" => Some(BitVector::<12>::new(0b110010010011)),
        "hpmcounter20" => Some(BitVector::<12>::new(0b110000010100)),
        "hpmcounter20h" => Some(BitVector::<12>::new(0b110010010100)),
        "hpmcounter21" => Some(BitVector::<12>::new(0b110000010101)),
        "hpmcounter21h" => Some(BitVector::<12>::new(0b110010010101)),
        "hpmcounter22" => Some(BitVector::<12>::new(0b110000010110)),
        "hpmcounter22h" => Some(BitVector::<12>::new(0b110010010110)),
        "hpmcounter23" => Some(BitVector::<12>::new(0b110000010111)),
        "hpmcounter23h" => Some(BitVector::<12>::new(0b110010010111)),
        "hpmcounter24" => Some(BitVector::<12>::new(0b110000011000)),
        "hpmcounter24h" => Some(BitVector::<12>::new(0b110010011000)),
        "hpmcounter25" => Some(BitVector::<12>::new(0b110000011001)),
        "hpmcounter25h" => Some(BitVector::<12>::new(0b110010011001)),
        "hpmcounter26" => Some(BitVector::<12>::new(0b110000011010)),
        "hpmcounter26h" => Some(BitVector::<12>::new(0b110010011010)),
        "hpmcounter27" => Some(BitVector::<12>::new(0b110000011011)),
        "hpmcounter27h" => Some(BitVector::<12>::new(0b110010011011)),
        "hpmcounter28" => Some(BitVector::<12>::new(0b110000011100)),
        "hpmcounter28h" => Some(BitVector::<12>::new(0b110010011100)),
        "hpmcounter29" => Some(BitVector::<12>::new(0b110000011101)),
        "hpmcounter29h" => Some(BitVector::<12>::new(0b110010011101)),
        "hpmcounter3" => Some(BitVector::<12>::new(0b110000000011)),
        "hpmcounter30" => Some(BitVector::<12>::new(0b110000011110)),
        "hpmcounter30h" => Some(BitVector::<12>::new(0b110010011110)),
        "hpmcounter31" => Some(BitVector::<12>::new(0b110000011111)),
        "hpmcounter31h" => Some(BitVector::<12>::new(0b110010011111)),
        "hpmcounter3h" => Some(BitVector::<12>::new(0b110010000011)),
        "hpmcounter4" => Some(BitVector::<12>::new(0b110000000100)),
        "hpmcounter4h" => Some(BitVector::<12>::new(0b110010000100)),
        "hpmcounter5" => Some(BitVector::<12>::new(0b110000000101)),
        "hpmcounter5h" => Some(BitVector::<12>::new(0b110010000101)),
        "hpmcounter6" => Some(BitVector::<12>::new(0b110000000110)),
        "hpmcounter6h" => Some(BitVector::<12>::new(0b110010000110)),
        "hpmcounter7" => Some(BitVector::<12>::new(0b110000000111)),
        "hpmcounter7h" => Some(BitVector::<12>::new(0b110010000111)),
        "hpmcounter8" => Some(BitVector::<12>::new(0b110000001000)),
        "hpmcounter8h" => Some(BitVector::<12>::new(0b110010001000)),
        "hpmcounter9" => Some(BitVector::<12>::new(0b110000001001)),
        "hpmcounter9h" => Some(BitVector::<12>::new(0b110010001001)),
        "hstateen0" => Some(BitVector::<12>::new(0b011000001100)),
        "hstateen0h" => Some(BitVector::<12>::new(0b011000011100)),
        "hstateen1" => Some(BitVector::<12>::new(0b011000001101)),
        "hstateen1h" => Some(BitVector::<12>::new(0b011000011101)),
        "hstateen2" => Some(BitVector::<12>::new(0b011000001110)),
        "hstateen2h" => Some(BitVector::<12>::new(0b011000011110)),
        "hstateen3" => Some(BitVector::<12>::new(0b011000001111)),
        "hstateen3h" => Some(BitVector::<12>::new(0b011000011111)),
        "hstatus" => Some(BitVector::<12>::new(0b011000000000)),
        "htimedelta" => Some(BitVector::<12>::new(0b011000000101)),
        "htimedeltah" => Some(BitVector::<12>::new(0b011000010101)),
        "htinst" => Some(BitVector::<12>::new(0b011001001010)),
        "htval" => Some(BitVector::<12>::new(0b011001000011)),
        "hvip" => Some(BitVector::<12>::new(0b011001000101)),
        "instret" => Some(BitVector::<12>::new(0b110000000010)),
        "instreth" => Some(BitVector::<12>::new(0b110010000010)),
        "marchid" => Some(BitVector::<12>::new(0b111100010010)),
        "mcause" => Some(BitVector::<12>::new(0b001101000010)),
        "mconfigptr" => Some(BitVector::<12>::new(0b111100010101)),
        "mcontext" => Some(BitVector::<12>::new(0b011110101000)),
        "mcounteren" => Some(BitVector::<12>::new(0b001100000110)),
        "mcountinhibit" => Some(BitVector::<12>::new(0b001100100000)),
        "mcycle" => Some(BitVector::<12>::new(0b101100000000)),
        "mcyclecfg" => Some(BitVector::<12>::new(0b001100100001)),
        "mcyclecfgh" => Some(BitVector::<12>::new(0b011100100001)),
        "mcycleh" => Some(BitVector::<12>::new(0b101110000000)),
        "medeleg" => Some(BitVector::<12>::new(0b001100000010)),
        "medelegh" => Some(BitVector::<12>::new(0b001100010010)),
        "menvcfg" => Some(BitVector::<12>::new(0b001100001010)),
        "menvcfgh" => Some(BitVector::<12>::new(0b001100011010)),
        "mepc" => Some(BitVector::<12>::new(0b001101000001)),
        "mhartid" => Some(BitVector::<12>::new(0b111100010100)),
        "mhpmcounter10" => Some(BitVector::<12>::new(0b101100001010)),
        "mhpmcounter10h" => Some(BitVector::<12>::new(0b101110001010)),
        "mhpmcounter11" => Some(BitVector::<12>::new(0b101100001011)),
        "mhpmcounter11h" => Some(BitVector::<12>::new(0b101110001011)),
        "mhpmcounter12" => Some(BitVector::<12>::new(0b101100001100)),
        "mhpmcounter12h" => Some(BitVector::<12>::new(0b101110001100)),
        "mhpmcounter13" => Some(BitVector::<12>::new(0b101100001101)),
        "mhpmcounter13h" => Some(BitVector::<12>::new(0b101110001101)),
        "mhpmcounter14" => Some(BitVector::<12>::new(0b101100001110)),
        "mhpmcounter14h" => Some(BitVector::<12>::new(0b101110001110)),
        "mhpmcounter15" => Some(BitVector::<12>::new(0b101100001111)),
        "mhpmcounter15h" => Some(BitVector::<12>::new(0b101110001111)),
        "mhpmcounter16" => Some(BitVector::<12>::new(0b101100010000)),
        "mhpmcounter16h" => Some(BitVector::<12>::new(0b101110010000)),
        "mhpmcounter17" => Some(BitVector::<12>::new(0b101100010001)),
        "mhpmcounter17h" => Some(BitVector::<12>::new(0b101110010001)),
        "mhpmcounter18" => Some(BitVector::<12>::new(0b101100010010)),
        "mhpmcounter18h" => Some(BitVector::<12>::new(0b101110010010)),
        "mhpmcounter19" => Some(BitVector::<12>::new(0b101100010011)),
        "mhpmcounter19h" => Some(BitVector::<12>::new(0b101110010011)),
        "mhpmcounter20" => Some(BitVector::<12>::new(0b101100010100)),
        "mhpmcounter20h" => Some(BitVector::<12>::new(0b101110010100)),
        "mhpmcounter21" => Some(BitVector::<12>::new(0b101100010101)),
        "mhpmcounter21h" => Some(BitVector::<12>::new(0b101110010101)),
        "mhpmcounter22" => Some(BitVector::<12>::new(0b101100010110)),
        "mhpmcounter22h" => Some(BitVector::<12>::new(0b101110010110)),
        "mhpmcounter23" => Some(BitVector::<12>::new(0b101100010111)),
        "mhpmcounter23h" => Some(BitVector::<12>::new(0b101110010111)),
        "mhpmcounter24" => Some(BitVector::<12>::new(0b101100011000)),
        "mhpmcounter24h" => Some(BitVector::<12>::new(0b101110011000)),
        "mhpmcounter25" => Some(BitVector::<12>::new(0b101100011001)),
        "mhpmcounter25h" => Some(BitVector::<12>::new(0b101110011001)),
        "mhpmcounter26" => Some(BitVector::<12>::new(0b101100011010)),
        "mhpmcounter26h" => Some(BitVector::<12>::new(0b101110011010)),
        "mhpmcounter27" => Some(BitVector::<12>::new(0b101100011011)),
        "mhpmcounter27h" => Some(BitVector::<12>::new(0b101110011011)),
        "mhpmcounter28" => Some(BitVector::<12>::new(0b101100011100)),
        "mhpmcounter28h" => Some(BitVector::<12>::new(0b101110011100)),
        "mhpmcounter29" => Some(BitVector::<12>::new(0b101100011101)),
        "mhpmcounter29h" => Some(BitVector::<12>::new(0b101110011101)),
        "mhpmcounter3" => Some(BitVector::<12>::new(0b101100000011)),
        "mhpmcounter30" => Some(BitVector::<12>::new(0b101100011110)),
        "mhpmcounter30h" => Some(BitVector::<12>::new(0b101110011110)),
        "mhpmcounter31" => Some(BitVector::<12>::new(0b101100011111)),
        "mhpmcounter31h" => Some(BitVector::<12>::new(0b101110011111)),
        "mhpmcounter3h" => Some(BitVector::<12>::new(0b101110000011)),
        "mhpmcounter4" => Some(BitVector::<12>::new(0b101100000100)),
        "mhpmcounter4h" => Some(BitVector::<12>::new(0b101110000100)),
        "mhpmcounter5" => Some(BitVector::<12>::new(0b101100000101)),
        "mhpmcounter5h" => Some(BitVector::<12>::new(0b101110000101)),
        "mhpmcounter6" => Some(BitVector::<12>::new(0b101100000110)),
        "mhpmcounter6h" => Some(BitVector::<12>::new(0b101110000110)),
        "mhpmcounter7" => Some(BitVector::<12>::new(0b101100000111)),
        "mhpmcounter7h" => Some(BitVector::<12>::new(0b101110000111)),
        "mhpmcounter8" => Some(BitVector::<12>::new(0b101100001000)),
        "mhpmcounter8h" => Some(BitVector::<12>::new(0b101110001000)),
        "mhpmcounter9" => Some(BitVector::<12>::new(0b101100001001)),
        "mhpmcounter9h" => Some(BitVector::<12>::new(0b101110001001)),
        "mhpmevent10" => Some(BitVector::<12>::new(0b001100101010)),
        "mhpmevent10h" => Some(BitVector::<12>::new(0b011100101010)),
        "mhpmevent11" => Some(BitVector::<12>::new(0b001100101011)),
        "mhpmevent11h" => Some(BitVector::<12>::new(0b011100101011)),
        "mhpmevent12" => Some(BitVector::<12>::new(0b001100101100)),
        "mhpmevent12h" => Some(BitVector::<12>::new(0b011100101100)),
        "mhpmevent13" => Some(BitVector::<12>::new(0b001100101101)),
        "mhpmevent13h" => Some(BitVector::<12>::new(0b011100101101)),
        "mhpmevent14" => Some(BitVector::<12>::new(0b001100101110)),
        "mhpmevent14h" => Some(BitVector::<12>::new(0b011100101110)),
        "mhpmevent15" => Some(BitVector::<12>::new(0b001100101111)),
        "mhpmevent15h" => Some(BitVector::<12>::new(0b011100101111)),
        "mhpmevent16" => Some(BitVector::<12>::new(0b001100110000)),
        "mhpmevent16h" => Some(BitVector::<12>::new(0b011100110000)),
        "mhpmevent17" => Some(BitVector::<12>::new(0b001100110001)),
        "mhpmevent17h" => Some(BitVector::<12>::new(0b011100110001)),
        "mhpmevent18" => Some(BitVector::<12>::new(0b001100110010)),
        "mhpmevent18h" => Some(BitVector::<12>::new(0b011100110010)),
        "mhpmevent19" => Some(BitVector::<12>::new(0b001100110011)),
        "mhpmevent19h" => Some(BitVector::<12>::new(0b011100110011)),
        "mhpmevent20" => Some(BitVector::<12>::new(0b001100110100)),
        "mhpmevent20h" => Some(BitVector::<12>::new(0b011100110100)),
        "mhpmevent21" => Some(BitVector::<12>::new(0b001100110101)),
        "mhpmevent21h" => Some(BitVector::<12>::new(0b011100110101)),
        "mhpmevent22" => Some(BitVector::<12>::new(0b001100110110)),
        "mhpmevent22h" => Some(BitVector::<12>::new(0b011100110110)),
        "mhpmevent23" => Some(BitVector::<12>::new(0b001100110111)),
        "mhpmevent23h" => Some(BitVector::<12>::new(0b011100110111)),
        "mhpmevent24" => Some(BitVector::<12>::new(0b001100111000)),
        "mhpmevent24h" => Some(BitVector::<12>::new(0b011100111000)),
        "mhpmevent25" => Some(BitVector::<12>::new(0b001100111001)),
        "mhpmevent25h" => Some(BitVector::<12>::new(0b011100111001)),
        "mhpmevent26" => Some(BitVector::<12>::new(0b001100111010)),
        "mhpmevent26h" => Some(BitVector::<12>::new(0b011100111010)),
        "mhpmevent27" => Some(BitVector::<12>::new(0b001100111011)),
        "mhpmevent27h" => Some(BitVector::<12>::new(0b011100111011)),
        "mhpmevent28" => Some(BitVector::<12>::new(0b001100111100)),
        "mhpmevent28h" => Some(BitVector::<12>::new(0b011100111100)),
        "mhpmevent29" => Some(BitVector::<12>::new(0b001100111101)),
        "mhpmevent29h" => Some(BitVector::<12>::new(0b011100111101)),
        "mhpmevent3" => Some(BitVector::<12>::new(0b001100100011)),
        "mhpmevent30" => Some(BitVector::<12>::new(0b001100111110)),
        "mhpmevent30h" => Some(BitVector::<12>::new(0b011100111110)),
        "mhpmevent31" => Some(BitVector::<12>::new(0b001100111111)),
        "mhpmevent31h" => Some(BitVector::<12>::new(0b011100111111)),
        "mhpmevent3h" => Some(BitVector::<12>::new(0b011100100011)),
        "mhpmevent4" => Some(BitVector::<12>::new(0b001100100100)),
        "mhpmevent4h" => Some(BitVector::<12>::new(0b011100100100)),
        "mhpmevent5" => Some(BitVector::<12>::new(0b001100100101)),
        "mhpmevent5h" => Some(BitVector::<12>::new(0b011100100101)),
        "mhpmevent6" => Some(BitVector::<12>::new(0b001100100110)),
        "mhpmevent6h" => Some(BitVector::<12>::new(0b011100100110)),
        "mhpmevent7" => Some(BitVector::<12>::new(0b001100100111)),
        "mhpmevent7h" => Some(BitVector::<12>::new(0b011100100111)),
        "mhpmevent8" => Some(BitVector::<12>::new(0b001100101000)),
        "mhpmevent8h" => Some(BitVector::<12>::new(0b011100101000)),
        "mhpmevent9" => Some(BitVector::<12>::new(0b001100101001)),
        "mhpmevent9h" => Some(BitVector::<12>::new(0b011100101001)),
        "mideleg" => Some(BitVector::<12>::new(0b001100000011)),
        "mie" => Some(BitVector::<12>::new(0b001100000100)),
        "mimpid" => Some(BitVector::<12>::new(0b111100010011)),
        "minstret" => Some(BitVector::<12>::new(0b101100000010)),
        "minstretcfg" => Some(BitVector::<12>::new(0b001100100010)),
        "minstretcfgh" => Some(BitVector::<12>::new(0b011100100010)),
        "minstreth" => Some(BitVector::<12>::new(0b101110000010)),
        "mip" => Some(BitVector::<12>::new(0b001101000100)),
        "mireg" => Some(BitVector::<12>::new(0b001101010001)),
        "mireg2" => Some(BitVector::<12>::new(0b001101010010)),
        "mireg3" => Some(BitVector::<12>::new(0b001101010011)),
        "mireg4" => Some(BitVector::<12>::new(0b001101010101)),
        "mireg5" => Some(BitVector::<12>::new(0b001101010110)),
        "mireg6" => Some(BitVector::<12>::new(0b001101010111)),
        "misa" => Some(BitVector::<12>::new(0b001100000001)),
        "miselect" => Some(BitVector::<12>::new(0b001101010000)),
        "mscratch" => Some(BitVector::<12>::new(0b001101000000)),
        "mseccfg" => Some(BitVector::<12>::new(0b011101000111)),
        "mseccfgh" => Some(BitVector::<12>::new(0b011101010111)),
        "mstateen0" => Some(BitVector::<12>::new(0b001100001100)),
        "mstateen0h" => Some(BitVector::<12>::new(0b001100011100)),
        "mstateen1" => Some(BitVector::<12>::new(0b001100001101)),
        "mstateen1h" => Some(BitVector::<12>::new(0b001100011101)),
        "mstateen2" => Some(BitVector::<12>::new(0b001100001110)),
        "mstateen2h" => Some(BitVector::<12>::new(0b001100011110)),
        "mstateen3" => Some(BitVector::<12>::new(0b001100001111)),
        "mstateen3h" => Some(BitVector::<12>::new(0b001100011111)),
        "mstatus" => Some(BitVector::<12>::new(0b001100000000)),
        "mstatush" => Some(BitVector::<12>::new(0b001100010000)),
        "mtinst" => Some(BitVector::<12>::new(0b001101001010)),
        "mtval" => Some(BitVector::<12>::new(0b001101000011)),
        "mtval2" => Some(BitVector::<12>::new(0b001101001011)),
        "mtvec" => Some(BitVector::<12>::new(0b001100000101)),
        "mvendorid" => Some(BitVector::<12>::new(0b111100010001)),
        "pmpaddr0" => Some(BitVector::<12>::new(0b001110110000)),
        "pmpaddr1" => Some(BitVector::<12>::new(0b001110110001)),
        "pmpaddr10" => Some(BitVector::<12>::new(0b001110111010)),
        "pmpaddr11" => Some(BitVector::<12>::new(0b001110111011)),
        "pmpaddr12" => Some(BitVector::<12>::new(0b001110111100)),
        "pmpaddr13" => Some(BitVector::<12>::new(0b001110111101)),
        "pmpaddr14" => Some(BitVector::<12>::new(0b001110111110)),
        "pmpaddr15" => Some(BitVector::<12>::new(0b001110111111)),
        "pmpaddr16" => Some(BitVector::<12>::new(0b001111000000)),
        "pmpaddr17" => Some(BitVector::<12>::new(0b001111000001)),
        "pmpaddr18" => Some(BitVector::<12>::new(0b001111000010)),
        "pmpaddr19" => Some(BitVector::<12>::new(0b001111000011)),
        "pmpaddr2" => Some(BitVector::<12>::new(0b001110110010)),
        "pmpaddr20" => Some(BitVector::<12>::new(0b001111000100)),
        "pmpaddr21" => Some(BitVector::<12>::new(0b001111000101)),
        "pmpaddr22" => Some(BitVector::<12>::new(0b001111000110)),
        "pmpaddr23" => Some(BitVector::<12>::new(0b001111000111)),
        "pmpaddr24" => Some(BitVector::<12>::new(0b001111001000)),
        "pmpaddr25" => Some(BitVector::<12>::new(0b001111001001)),
        "pmpaddr26" => Some(BitVector::<12>::new(0b001111001010)),
        "pmpaddr27" => Some(BitVector::<12>::new(0b001111001011)),
        "pmpaddr28" => Some(BitVector::<12>::new(0b001111001100)),
        "pmpaddr29" => Some(BitVector::<12>::new(0b001111001101)),
        "pmpaddr3" => Some(BitVector::<12>::new(0b001110110011)),
        "pmpaddr30" => Some(BitVector::<12>::new(0b001111001110)),
        "pmpaddr31" => Some(BitVector::<12>::new(0b001111001111)),
        "pmpaddr32" => Some(BitVector::<12>::new(0b001111010000)),
        "pmpaddr33" => Some(BitVector::<12>::new(0b001111010001)),
        "pmpaddr34" => Some(BitVector::<12>::new(0b001111010010)),
        "pmpaddr35" => Some(BitVector::<12>::new(0b001111010011)),
        "pmpaddr36" => Some(BitVector::<12>::new(0b001111010100)),
        "pmpaddr37" => Some(BitVector::<12>::new(0b001111010101)),
        "pmpaddr38" => Some(BitVector::<12>::new(0b001111010110)),
        "pmpaddr39" => Some(BitVector::<12>::new(0b001111010111)),
        "pmpaddr4" => Some(BitVector::<12>::new(0b001110110100)),
        "pmpaddr40" => Some(BitVector::<12>::new(0b001111011000)),
        "pmpaddr41" => Some(BitVector::<12>::new(0b001111011001)),
        "pmpaddr42" => Some(BitVector::<12>::new(0b001111011010)),
        "pmpaddr43" => Some(BitVector::<12>::new(0b001111011011)),
        "pmpaddr44" => Some(BitVector::<12>::new(0b001111011100)),
        "pmpaddr45" => Some(BitVector::<12>::new(0b001111011101)),
        "pmpaddr46" => Some(BitVector::<12>::new(0b001111011110)),
        "pmpaddr47" => Some(BitVector::<12>::new(0b001111011111)),
        "pmpaddr48" => Some(BitVector::<12>::new(0b001111100000)),
        "pmpaddr49" => Some(BitVector::<12>::new(0b001111100001)),
        "pmpaddr5" => Some(BitVector::<12>::new(0b001110110101)),
        "pmpaddr50" => Some(BitVector::<12>::new(0b001111100010)),
        "pmpaddr51" => Some(BitVector::<12>::new(0b001111100011)),
        "pmpaddr52" => Some(BitVector::<12>::new(0b001111100100)),
        "pmpaddr53" => Some(BitVector::<12>::new(0b001111100101)),
        "pmpaddr54" => Some(BitVector::<12>::new(0b001111100110)),
        "pmpaddr55" => Some(BitVector::<12>::new(0b001111100111)),
        "pmpaddr56" => Some(BitVector::<12>::new(0b001111101000)),
        "pmpaddr57" => Some(BitVector::<12>::new(0b001111101001)),
        "pmpaddr58" => Some(BitVector::<12>::new(0b001111101010)),
        "pmpaddr59" => Some(BitVector::<12>::new(0b001111101011)),
        "pmpaddr6" => Some(BitVector::<12>::new(0b001110110110)),
        "pmpaddr60" => Some(BitVector::<12>::new(0b001111101100)),
        "pmpaddr61" => Some(BitVector::<12>::new(0b001111101101)),
        "pmpaddr62" => Some(BitVector::<12>::new(0b001111101110)),
        "pmpaddr63" => Some(BitVector::<12>::new(0b001111101111)),
        "pmpaddr7" => Some(BitVector::<12>::new(0b001110110111)),
        "pmpaddr8" => Some(BitVector::<12>::new(0b001110111000)),
        "pmpaddr9" => Some(BitVector::<12>::new(0b001110111001)),
        "pmpcfg0" => Some(BitVector::<12>::new(0b001110100000)),
        "pmpcfg1" => Some(BitVector::<12>::new(0b001110100001)),
        "pmpcfg10" => Some(BitVector::<12>::new(0b001110101010)),
        "pmpcfg11" => Some(BitVector::<12>::new(0b001110101011)),
        "pmpcfg12" => Some(BitVector::<12>::new(0b001110101100)),
        "pmpcfg13" => Some(BitVector::<12>::new(0b001110101101)),
        "pmpcfg14" => Some(BitVector::<12>::new(0b001110101110)),
        "pmpcfg15" => Some(BitVector::<12>::new(0b001110101111)),
        "pmpcfg2" => Some(BitVector::<12>::new(0b001110100010)),
        "pmpcfg3" => Some(BitVector::<12>::new(0b001110100011)),
        "pmpcfg4" => Some(BitVector::<12>::new(0b001110100100)),
        "pmpcfg5" => Some(BitVector::<12>::new(0b001110100101)),
        "pmpcfg6" => Some(BitVector::<12>::new(0b001110100110)),
        "pmpcfg7" => Some(BitVector::<12>::new(0b001110100111)),
        "pmpcfg8" => Some(BitVector::<12>::new(0b001110101000)),
        "pmpcfg9" => Some(BitVector::<12>::new(0b001110101001)),
        "satp" => Some(BitVector::<12>::new(0b000110000000)),
        "scause" => Some(BitVector::<12>::new(0b000101000010)),
        "scontext" => Some(BitVector::<12>::new(0b010110101000)),
        "scounteren" => Some(BitVector::<12>::new(0b000100000110)),
        "scountinhibit" => Some(BitVector::<12>::new(0b000100100000)),
        "scountovf" => Some(BitVector::<12>::new(0b110110100000)),
        "seed" => Some(BitVector::<12>::new(0b000000010101)),
        "senvcfg" => Some(BitVector::<12>::new(0b000100001010)),
        "sepc" => Some(BitVector::<12>::new(0b000101000001)),
        "sie" => Some(BitVector::<12>::new(0b000100000100)),
        "sip" => Some(BitVector::<12>::new(0b000101000100)),
        "sireg" => Some(BitVector::<12>::new(0b000101010001)),
        "sireg2" => Some(BitVector::<12>::new(0b000101010010)),
        "sireg3" => Some(BitVector::<12>::new(0b000101010011)),
        "sireg4" => Some(BitVector::<12>::new(0b000101010101)),
        "sireg5" => Some(BitVector::<12>::new(0b000101010110)),
        "sireg6" => Some(BitVector::<12>::new(0b000101010111)),
        "siselect" => Some(BitVector::<12>::new(0b000101010000)),
        "srmcfg" => Some(BitVector::<12>::new(0b000110000001)),
        "sscratch" => Some(BitVector::<12>::new(0b000101000000)),
        "ssp" => Some(BitVector::<12>::new(0b000000010001)),
        "sstateen0" => Some(BitVector::<12>::new(0b000100001100)),
        "sstateen1" => Some(BitVector::<12>::new(0b000100001101)),
        "sstateen2" => Some(BitVector::<12>::new(0b000100001110)),
        "sstateen3" => Some(BitVector::<12>::new(0b000100001111)),
        "sstatus" => Some(BitVector::<12>::new(0b000100000000)),
        "stimecmp" => Some(BitVector::<12>::new(0b000101001101)),
        "stimecmph" => Some(BitVector::<12>::new(0b000101011101)),
        "stval" => Some(BitVector::<12>::new(0b000101000011)),
        "stvec" => Some(BitVector::<12>::new(0b000100000101)),
        "tcontrol" => Some(BitVector::<12>::new(0b011110100101)),
        "tdata1" => Some(BitVector::<12>::new(0b011110100001)),
        "tdata2" => Some(BitVector::<12>::new(0b011110100010)),
        "tdata3" => Some(BitVector::<12>::new(0b011110100011)),
        "time" => Some(BitVector::<12>::new(0b110000000001)),
        "timeh" => Some(BitVector::<12>::new(0b110010000001)),
        "tinfo" => Some(BitVector::<12>::new(0b011110100100)),
        "tselect" => Some(BitVector::<12>::new(0b011110100000)),
        "vcsr" => Some(BitVector::<12>::new(0b000000001111)),
        "vl" => Some(BitVector::<12>::new(0b110000100000)),
        "vlenb" => Some(BitVector::<12>::new(0b110000100010)),
        "vsatp" => Some(BitVector::<12>::new(0b001010000000)),
        "vscause" => Some(BitVector::<12>::new(0b001001000010)),
        "vsepc" => Some(BitVector::<12>::new(0b001001000001)),
        "vsie" => Some(BitVector::<12>::new(0b001000000100)),
        "vsip" => Some(BitVector::<12>::new(0b001001000100)),
        "vsireg" => Some(BitVector::<12>::new(0b001001010001)),
        "vsireg2" => Some(BitVector::<12>::new(0b001001010010)),
        "vsireg3" => Some(BitVector::<12>::new(0b001001010011)),
        "vsireg4" => Some(BitVector::<12>::new(0b001001010101)),
        "vsireg5" => Some(BitVector::<12>::new(0b001001010110)),
        "vsireg6" => Some(BitVector::<12>::new(0b001001010111)),
        "vsiselect" => Some(BitVector::<12>::new(0b001001010000)),
        "vsscratch" => Some(BitVector::<12>::new(0b001001000000)),
        "vsstatus" => Some(BitVector::<12>::new(0b001000000000)),
        "vstart" => Some(BitVector::<12>::new(0b000000001000)),
        "vstimecmp" => Some(BitVector::<12>::new(0b001001001101)),
        "vstimecmph" => Some(BitVector::<12>::new(0b001001011101)),
        "vstval" => Some(BitVector::<12>::new(0b001001000011)),
        "vstvec" => Some(BitVector::<12>::new(0b001000000101)),
        "vtype" => Some(BitVector::<12>::new(0b110000100001)),
        "vxrm" => Some(BitVector::<12>::new(0b000000001010)),
        "vxsat" => Some(BitVector::<12>::new(0b000000001001)),
        _ => None,
    }
}
pub fn csr_name_map(p: &mut Parser) -> crate::Result<BitVector<12>> {
    let ident = p.expect_alpha_num()?;
    match csr_code(ident) {
        Some(code) => Ok(code),
        None => {
            let v = crate::parser::parse_u64(ident)?;
            Ok(BitVector::<12>::new(v as u32))
        }
    }
}
#[allow(non_upper_case_globals)]
const fcsr: csreg = csreg::new(0x3);
#[allow(non_upper_case_globals)]
const fflags: csreg = csreg::new(0x1);
#[allow(non_upper_case_globals)]
const frm: csreg = csreg::new(0x2);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Extension {
    Ext_M,
    Ext_A,
    Ext_F,
    Ext_D,
    Ext_B,
    Ext_V,
    Ext_S,
    Ext_U,
    Ext_H,
    Ext_Sha,
    Ext_Shcounterenw,
    Ext_Shgatpa,
    Ext_Shlcofideleg,
    Ext_Shtvala,
    Ext_Shvsatpa,
    Ext_Shvstvala,
    Ext_Shvstvecd,
    Ext_Zibi,
    Ext_Zic64b,
    Ext_Zicbom,
    Ext_Zicbop,
    Ext_Zicboz,
    Ext_Zicfilp,
    Ext_Zicfiss,
    Ext_Zicntr,
    Ext_Zicond,
    Ext_Zicsr,
    Ext_Zifencei,
    Ext_Zihintntl,
    Ext_Zihintpause,
    Ext_Zihpm,
    Ext_Zilx,
    Ext_Zimop,
    Ext_Zmmul,
    Ext_Zaamo,
    Ext_Zabha,
    Ext_Zacas,
    Ext_Zalrsc,
    Ext_Zama16b,
    Ext_Zawrs,
    Ext_Za64rs,
    Ext_Za128rs,
    Ext_Zfa,
    Ext_Zfbfmin,
    Ext_Zfh,
    Ext_Zfhmin,
    Ext_Zfinx,
    Ext_Zdinx,
    Ext_Zca,
    Ext_Zcb,
    Ext_Zcd,
    Ext_Zcf,
    Ext_Zcmop,
    Ext_C,
    Ext_Zba,
    Ext_Zbb,
    Ext_Zbc,
    Ext_Zbkb,
    Ext_Zbkc,
    Ext_Zbkx,
    Ext_Zbs,
    Ext_Ziccamoa,
    Ext_Ziccamoc,
    Ext_Ziccif,
    Ext_Zicclsm,
    Ext_Ziccrse,
    Ext_Zknd,
    Ext_Zkne,
    Ext_Zknh,
    Ext_Zkr,
    Ext_Zksed,
    Ext_Zksh,
    Ext_Zkt,
    Ext_Zhinx,
    Ext_Zhinxmin,
    Ext_Zvl32b,
    Ext_Zvl64b,
    Ext_Zvl128b,
    Ext_Zvl256b,
    Ext_Zvl512b,
    Ext_Zvl1024b,
    Ext_Zvl2048b,
    Ext_Zvl4096b,
    Ext_Zvl8192b,
    Ext_Zvl16384b,
    Ext_Zvl32768b,
    Ext_Zvl65536b,
    Ext_Zve32f,
    Ext_Zve32x,
    Ext_Zve64d,
    Ext_Zve64f,
    Ext_Zve64x,
    Ext_Zvabd,
    Ext_Zvfbfmin,
    Ext_Zvfbfwma,
    Ext_Zvfh,
    Ext_Zvfhmin,
    Ext_Zvbb,
    Ext_Zvbc,
    Ext_Zvkb,
    Ext_Zvkg,
    Ext_Zvkned,
    Ext_Zvknha,
    Ext_Zvknhb,
    Ext_Zvksed,
    Ext_Zvksh,
    Ext_Zvkt,
    Ext_Zvkn,
    Ext_Zvknc,
    Ext_Zvkng,
    Ext_Zvks,
    Ext_Zvksc,
    Ext_Zvksg,
    Ext_Ss1p12,
    Ext_Ss1p13,
    Ext_Ssccptr,
    Ext_Ssccfg,
    Ext_Sscofpmf,
    Ext_Sscounterenw,
    Ext_Sscsrind,
    Ext_Ssdbltrp,
    Ext_Ssnpm,
    Ext_Ssstateen,
    Ext_Ssstrict,
    Ext_Sdtrig,
    Ext_Sstc,
    Ext_Sstvala,
    Ext_Sstvecd,
    Ext_Ssu64xl,
    Ext_Svbare,
    Ext_Sv32,
    Ext_Sv39,
    Ext_Sv48,
    Ext_Sv57,
    Ext_Svade,
    Ext_Svadu,
    Ext_Svinval,
    Ext_Svnapot,
    Ext_Svpbmt,
    Ext_Svrsw60t59b,
    Ext_Svukte,
    Ext_Svvptc,
    Ext_Smcdeleg,
    Ext_Smcntrpmf,
    Ext_Smcsrind,
    Ext_Smdbltrp,
    Ext_Smmpm,
    Ext_Smnpm,
    Ext_Smstateen,
    Ext_Ssqosid,
    Ext_Sspm,
    Ext_Supm,
}
impl Extension {
    pub const ALL: [Extension; 152] = [
        Extension::Ext_M,
        Extension::Ext_A,
        Extension::Ext_F,
        Extension::Ext_D,
        Extension::Ext_B,
        Extension::Ext_V,
        Extension::Ext_S,
        Extension::Ext_U,
        Extension::Ext_H,
        Extension::Ext_Sha,
        Extension::Ext_Shcounterenw,
        Extension::Ext_Shgatpa,
        Extension::Ext_Shlcofideleg,
        Extension::Ext_Shtvala,
        Extension::Ext_Shvsatpa,
        Extension::Ext_Shvstvala,
        Extension::Ext_Shvstvecd,
        Extension::Ext_Zibi,
        Extension::Ext_Zic64b,
        Extension::Ext_Zicbom,
        Extension::Ext_Zicbop,
        Extension::Ext_Zicboz,
        Extension::Ext_Zicfilp,
        Extension::Ext_Zicfiss,
        Extension::Ext_Zicntr,
        Extension::Ext_Zicond,
        Extension::Ext_Zicsr,
        Extension::Ext_Zifencei,
        Extension::Ext_Zihintntl,
        Extension::Ext_Zihintpause,
        Extension::Ext_Zihpm,
        Extension::Ext_Zilx,
        Extension::Ext_Zimop,
        Extension::Ext_Zmmul,
        Extension::Ext_Zaamo,
        Extension::Ext_Zabha,
        Extension::Ext_Zacas,
        Extension::Ext_Zalrsc,
        Extension::Ext_Zama16b,
        Extension::Ext_Zawrs,
        Extension::Ext_Za64rs,
        Extension::Ext_Za128rs,
        Extension::Ext_Zfa,
        Extension::Ext_Zfbfmin,
        Extension::Ext_Zfh,
        Extension::Ext_Zfhmin,
        Extension::Ext_Zfinx,
        Extension::Ext_Zdinx,
        Extension::Ext_Zca,
        Extension::Ext_Zcb,
        Extension::Ext_Zcd,
        Extension::Ext_Zcf,
        Extension::Ext_Zcmop,
        Extension::Ext_C,
        Extension::Ext_Zba,
        Extension::Ext_Zbb,
        Extension::Ext_Zbc,
        Extension::Ext_Zbkb,
        Extension::Ext_Zbkc,
        Extension::Ext_Zbkx,
        Extension::Ext_Zbs,
        Extension::Ext_Ziccamoa,
        Extension::Ext_Ziccamoc,
        Extension::Ext_Ziccif,
        Extension::Ext_Zicclsm,
        Extension::Ext_Ziccrse,
        Extension::Ext_Zknd,
        Extension::Ext_Zkne,
        Extension::Ext_Zknh,
        Extension::Ext_Zkr,
        Extension::Ext_Zksed,
        Extension::Ext_Zksh,
        Extension::Ext_Zkt,
        Extension::Ext_Zhinx,
        Extension::Ext_Zhinxmin,
        Extension::Ext_Zvl32b,
        Extension::Ext_Zvl64b,
        Extension::Ext_Zvl128b,
        Extension::Ext_Zvl256b,
        Extension::Ext_Zvl512b,
        Extension::Ext_Zvl1024b,
        Extension::Ext_Zvl2048b,
        Extension::Ext_Zvl4096b,
        Extension::Ext_Zvl8192b,
        Extension::Ext_Zvl16384b,
        Extension::Ext_Zvl32768b,
        Extension::Ext_Zvl65536b,
        Extension::Ext_Zve32f,
        Extension::Ext_Zve32x,
        Extension::Ext_Zve64d,
        Extension::Ext_Zve64f,
        Extension::Ext_Zve64x,
        Extension::Ext_Zvabd,
        Extension::Ext_Zvfbfmin,
        Extension::Ext_Zvfbfwma,
        Extension::Ext_Zvfh,
        Extension::Ext_Zvfhmin,
        Extension::Ext_Zvbb,
        Extension::Ext_Zvbc,
        Extension::Ext_Zvkb,
        Extension::Ext_Zvkg,
        Extension::Ext_Zvkned,
        Extension::Ext_Zvknha,
        Extension::Ext_Zvknhb,
        Extension::Ext_Zvksed,
        Extension::Ext_Zvksh,
        Extension::Ext_Zvkt,
        Extension::Ext_Zvkn,
        Extension::Ext_Zvknc,
        Extension::Ext_Zvkng,
        Extension::Ext_Zvks,
        Extension::Ext_Zvksc,
        Extension::Ext_Zvksg,
        Extension::Ext_Ss1p12,
        Extension::Ext_Ss1p13,
        Extension::Ext_Ssccptr,
        Extension::Ext_Ssccfg,
        Extension::Ext_Sscofpmf,
        Extension::Ext_Sscounterenw,
        Extension::Ext_Sscsrind,
        Extension::Ext_Ssdbltrp,
        Extension::Ext_Ssnpm,
        Extension::Ext_Ssstateen,
        Extension::Ext_Ssstrict,
        Extension::Ext_Sdtrig,
        Extension::Ext_Sstc,
        Extension::Ext_Sstvala,
        Extension::Ext_Sstvecd,
        Extension::Ext_Ssu64xl,
        Extension::Ext_Svbare,
        Extension::Ext_Sv32,
        Extension::Ext_Sv39,
        Extension::Ext_Sv48,
        Extension::Ext_Sv57,
        Extension::Ext_Svade,
        Extension::Ext_Svadu,
        Extension::Ext_Svinval,
        Extension::Ext_Svnapot,
        Extension::Ext_Svpbmt,
        Extension::Ext_Svrsw60t59b,
        Extension::Ext_Svukte,
        Extension::Ext_Svvptc,
        Extension::Ext_Smcdeleg,
        Extension::Ext_Smcntrpmf,
        Extension::Ext_Smcsrind,
        Extension::Ext_Smdbltrp,
        Extension::Ext_Smmpm,
        Extension::Ext_Smnpm,
        Extension::Ext_Smstateen,
        Extension::Ext_Ssqosid,
        Extension::Ext_Sspm,
        Extension::Ext_Supm,
    ];
    /// What the hart must support for the extension to count, e.g. `Ext_F` for `D`.
    pub const fn requirements(self) -> &'static str {
        match self {
            Extension::Ext_M => "",
            Extension::Ext_A => "",
            Extension::Ext_F => "",
            Extension::Ext_D => "Ext_F",
            Extension::Ext_B => "",
            Extension::Ext_V => "",
            Extension::Ext_S => "",
            Extension::Ext_U => "",
            Extension::Ext_H => "",
            Extension::Ext_Sha => "",
            Extension::Ext_Shcounterenw => "",
            Extension::Ext_Shgatpa => "",
            Extension::Ext_Shlcofideleg => "",
            Extension::Ext_Shtvala => "",
            Extension::Ext_Shvsatpa => "",
            Extension::Ext_Shvstvala => "",
            Extension::Ext_Shvstvecd => "",
            Extension::Ext_Zibi => "",
            Extension::Ext_Zic64b => "",
            Extension::Ext_Zicbom => "",
            Extension::Ext_Zicbop => "",
            Extension::Ext_Zicboz => "",
            Extension::Ext_Zicfilp => "",
            Extension::Ext_Zicfiss => "",
            Extension::Ext_Zicntr => "",
            Extension::Ext_Zicond => "",
            Extension::Ext_Zicsr => "",
            Extension::Ext_Zifencei => "",
            Extension::Ext_Zihintntl => "",
            Extension::Ext_Zihintpause => "",
            Extension::Ext_Zihpm => "",
            Extension::Ext_Zilx => "",
            Extension::Ext_Zimop => "",
            Extension::Ext_Zmmul => "",
            Extension::Ext_Zaamo => "",
            Extension::Ext_Zabha => "",
            Extension::Ext_Zacas => "",
            Extension::Ext_Zalrsc => "",
            Extension::Ext_Zama16b => "",
            Extension::Ext_Zawrs => "",
            Extension::Ext_Za64rs => "",
            Extension::Ext_Za128rs => "",
            Extension::Ext_Zfa => "",
            Extension::Ext_Zfbfmin => "",
            Extension::Ext_Zfh => "",
            Extension::Ext_Zfhmin => "",
            Extension::Ext_Zfinx => "",
            Extension::Ext_Zdinx => "",
            Extension::Ext_Zca => "",
            Extension::Ext_Zcb => "",
            Extension::Ext_Zcd => "",
            Extension::Ext_Zcf => "32-bit mode",
            Extension::Ext_Zcmop => "",
            Extension::Ext_C => {
                "Ext_Zca and (Ext_Zcf or not Ext_F or not 32-bit mode) and (Ext_Zcd or not Ext_D)"
            }
            Extension::Ext_Zba => "",
            Extension::Ext_Zbb => "",
            Extension::Ext_Zbc => "",
            Extension::Ext_Zbkb => "",
            Extension::Ext_Zbkc => "",
            Extension::Ext_Zbkx => "",
            Extension::Ext_Zbs => "",
            Extension::Ext_Ziccamoa => "",
            Extension::Ext_Ziccamoc => "",
            Extension::Ext_Ziccif => "",
            Extension::Ext_Zicclsm => "",
            Extension::Ext_Ziccrse => "",
            Extension::Ext_Zknd => "",
            Extension::Ext_Zkne => "",
            Extension::Ext_Zknh => "",
            Extension::Ext_Zkr => "",
            Extension::Ext_Zksed => "",
            Extension::Ext_Zksh => "",
            Extension::Ext_Zkt => "",
            Extension::Ext_Zhinx => "",
            Extension::Ext_Zhinxmin => "",
            Extension::Ext_Zvl32b => "",
            Extension::Ext_Zvl64b => "",
            Extension::Ext_Zvl128b => "",
            Extension::Ext_Zvl256b => "",
            Extension::Ext_Zvl512b => "",
            Extension::Ext_Zvl1024b => "",
            Extension::Ext_Zvl2048b => "",
            Extension::Ext_Zvl4096b => "",
            Extension::Ext_Zvl8192b => "",
            Extension::Ext_Zvl16384b => "",
            Extension::Ext_Zvl32768b => "",
            Extension::Ext_Zvl65536b => "",
            Extension::Ext_Zve32f => "",
            Extension::Ext_Zve32x => "",
            Extension::Ext_Zve64d => "",
            Extension::Ext_Zve64f => "",
            Extension::Ext_Zve64x => "",
            Extension::Ext_Zvabd => "",
            Extension::Ext_Zvfbfmin => "",
            Extension::Ext_Zvfbfwma => "",
            Extension::Ext_Zvfh => "",
            Extension::Ext_Zvfhmin => "",
            Extension::Ext_Zvbb => "",
            Extension::Ext_Zvbc => "",
            Extension::Ext_Zvkb => "",
            Extension::Ext_Zvkg => "",
            Extension::Ext_Zvkned => "",
            Extension::Ext_Zvknha => "",
            Extension::Ext_Zvknhb => "",
            Extension::Ext_Zvksed => "",
            Extension::Ext_Zvksh => "",
            Extension::Ext_Zvkt => "",
            Extension::Ext_Zvkn => "Ext_Zvkned and Ext_Zvknhb and Ext_Zvkb and Ext_Zvkt",
            Extension::Ext_Zvknc => "Ext_Zvkn and Ext_Zvbc",
            Extension::Ext_Zvkng => "Ext_Zvkn and Ext_Zvkg",
            Extension::Ext_Zvks => "Ext_Zvksed and Ext_Zvksh and Ext_Zvkb and Ext_Zvkt",
            Extension::Ext_Zvksc => "Ext_Zvks and Ext_Zvbc",
            Extension::Ext_Zvksg => "Ext_Zvks and Ext_Zvkg",
            Extension::Ext_Ss1p12 => "Ext_S",
            Extension::Ext_Ss1p13 => "Ext_S",
            Extension::Ext_Ssccptr => "",
            Extension::Ext_Ssccfg => "",
            Extension::Ext_Sscofpmf => "",
            Extension::Ext_Sscounterenw => "",
            Extension::Ext_Sscsrind => "",
            Extension::Ext_Ssdbltrp => "",
            Extension::Ext_Ssnpm => "64-bit mode",
            Extension::Ext_Ssstateen => "",
            Extension::Ext_Ssstrict => "",
            Extension::Ext_Sdtrig => "",
            Extension::Ext_Sstc => "",
            Extension::Ext_Sstvala => "",
            Extension::Ext_Sstvecd => "",
            Extension::Ext_Ssu64xl => "Ext_S and 64-bit mode",
            Extension::Ext_Svbare => "",
            Extension::Ext_Sv32 => "32-bit mode",
            Extension::Ext_Sv39 => "64-bit mode",
            Extension::Ext_Sv48 => "64-bit mode",
            Extension::Ext_Sv57 => "64-bit mode",
            Extension::Ext_Svade => "",
            Extension::Ext_Svadu => "",
            Extension::Ext_Svinval => "",
            Extension::Ext_Svnapot => "64-bit mode",
            Extension::Ext_Svpbmt => "64-bit mode",
            Extension::Ext_Svrsw60t59b => "",
            Extension::Ext_Svukte => "64-bit mode",
            Extension::Ext_Svvptc => "",
            Extension::Ext_Smcdeleg => "",
            Extension::Ext_Smcntrpmf => "",
            Extension::Ext_Smcsrind => "",
            Extension::Ext_Smdbltrp => "",
            Extension::Ext_Smmpm => "64-bit mode",
            Extension::Ext_Smnpm => "64-bit mode",
            Extension::Ext_Smstateen => "",
            Extension::Ext_Ssqosid => "",
            Extension::Ext_Sspm => "Ext_Smnpm and Ext_S",
            Extension::Ext_Supm => "Ext_U",
        }
    }
}
/// A bit vector, the bit of an extension says if the hart supports it
#[derive(Default, Debug, Clone)]
pub struct Extensions {
    bits: [u64; 3],
}
impl Extensions {
    pub fn new(extensions: &[&String]) -> crate::Result<Self> {
        let mut res = Self::default();
        for ext in extensions {
            match ext.to_lowercase().as_str() {
                "m" => res.set(Extension::Ext_M, true),
                "a" => res.set(Extension::Ext_A, true),
                "f" => res.set(Extension::Ext_F, true),
                "d" => res.set(Extension::Ext_D, true),
                "b" => res.set(Extension::Ext_B, true),
                "v" => res.set(Extension::Ext_V, true),
                "s" => res.set(Extension::Ext_S, true),
                "u" => res.set(Extension::Ext_U, true),
                "h" => res.set(Extension::Ext_H, true),
                "sha" => res.set(Extension::Ext_Sha, true),
                "shcounterenw" => res.set(Extension::Ext_Shcounterenw, true),
                "shgatpa" => res.set(Extension::Ext_Shgatpa, true),
                "shlcofideleg" => res.set(Extension::Ext_Shlcofideleg, true),
                "shtvala" => res.set(Extension::Ext_Shtvala, true),
                "shvsatpa" => res.set(Extension::Ext_Shvsatpa, true),
                "shvstvala" => res.set(Extension::Ext_Shvstvala, true),
                "shvstvecd" => res.set(Extension::Ext_Shvstvecd, true),
                "zibi" => res.set(Extension::Ext_Zibi, true),
                "zic64b" => res.set(Extension::Ext_Zic64b, true),
                "zicbom" => res.set(Extension::Ext_Zicbom, true),
                "zicbop" => res.set(Extension::Ext_Zicbop, true),
                "zicboz" => res.set(Extension::Ext_Zicboz, true),
                "zicfilp" => res.set(Extension::Ext_Zicfilp, true),
                "zicfiss" => res.set(Extension::Ext_Zicfiss, true),
                "zicntr" => res.set(Extension::Ext_Zicntr, true),
                "zicond" => res.set(Extension::Ext_Zicond, true),
                "zicsr" => res.set(Extension::Ext_Zicsr, true),
                "zifencei" => res.set(Extension::Ext_Zifencei, true),
                "zihintntl" => res.set(Extension::Ext_Zihintntl, true),
                "zihintpause" => res.set(Extension::Ext_Zihintpause, true),
                "zihpm" => res.set(Extension::Ext_Zihpm, true),
                "zilx" => res.set(Extension::Ext_Zilx, true),
                "zimop" => res.set(Extension::Ext_Zimop, true),
                "zmmul" => res.set(Extension::Ext_Zmmul, true),
                "zaamo" => res.set(Extension::Ext_Zaamo, true),
                "zabha" => res.set(Extension::Ext_Zabha, true),
                "zacas" => res.set(Extension::Ext_Zacas, true),
                "zalrsc" => res.set(Extension::Ext_Zalrsc, true),
                "zama16b" => res.set(Extension::Ext_Zama16b, true),
                "zawrs" => res.set(Extension::Ext_Zawrs, true),
                "za64rs" => res.set(Extension::Ext_Za64rs, true),
                "za128rs" => res.set(Extension::Ext_Za128rs, true),
                "zfa" => res.set(Extension::Ext_Zfa, true),
                "zfbfmin" => res.set(Extension::Ext_Zfbfmin, true),
                "zfh" => res.set(Extension::Ext_Zfh, true),
                "zfhmin" => res.set(Extension::Ext_Zfhmin, true),
                "zfinx" => res.set(Extension::Ext_Zfinx, true),
                "zdinx" => res.set(Extension::Ext_Zdinx, true),
                "zca" => res.set(Extension::Ext_Zca, true),
                "zcb" => res.set(Extension::Ext_Zcb, true),
                "zcd" => res.set(Extension::Ext_Zcd, true),
                "zcf" => res.set(Extension::Ext_Zcf, true),
                "zcmop" => res.set(Extension::Ext_Zcmop, true),
                "c" => res.set(Extension::Ext_C, true),
                "zba" => res.set(Extension::Ext_Zba, true),
                "zbb" => res.set(Extension::Ext_Zbb, true),
                "zbc" => res.set(Extension::Ext_Zbc, true),
                "zbkb" => res.set(Extension::Ext_Zbkb, true),
                "zbkc" => res.set(Extension::Ext_Zbkc, true),
                "zbkx" => res.set(Extension::Ext_Zbkx, true),
                "zbs" => res.set(Extension::Ext_Zbs, true),
                "ziccamoa" => res.set(Extension::Ext_Ziccamoa, true),
                "ziccamoc" => res.set(Extension::Ext_Ziccamoc, true),
                "ziccif" => res.set(Extension::Ext_Ziccif, true),
                "zicclsm" => res.set(Extension::Ext_Zicclsm, true),
                "ziccrse" => res.set(Extension::Ext_Ziccrse, true),
                "zknd" => res.set(Extension::Ext_Zknd, true),
                "zkne" => res.set(Extension::Ext_Zkne, true),
                "zknh" => res.set(Extension::Ext_Zknh, true),
                "zkr" => res.set(Extension::Ext_Zkr, true),
                "zksed" => res.set(Extension::Ext_Zksed, true),
                "zksh" => res.set(Extension::Ext_Zksh, true),
                "zkt" => res.set(Extension::Ext_Zkt, true),
                "zhinx" => res.set(Extension::Ext_Zhinx, true),
                "zhinxmin" => res.set(Extension::Ext_Zhinxmin, true),
                "zvl32b" => res.set(Extension::Ext_Zvl32b, true),
                "zvl64b" => res.set(Extension::Ext_Zvl64b, true),
                "zvl128b" => res.set(Extension::Ext_Zvl128b, true),
                "zvl256b" => res.set(Extension::Ext_Zvl256b, true),
                "zvl512b" => res.set(Extension::Ext_Zvl512b, true),
                "zvl1024b" => res.set(Extension::Ext_Zvl1024b, true),
                "zvl2048b" => res.set(Extension::Ext_Zvl2048b, true),
                "zvl4096b" => res.set(Extension::Ext_Zvl4096b, true),
                "zvl8192b" => res.set(Extension::Ext_Zvl8192b, true),
                "zvl16384b" => res.set(Extension::Ext_Zvl16384b, true),
                "zvl32768b" => res.set(Extension::Ext_Zvl32768b, true),
                "zvl65536b" => res.set(Extension::Ext_Zvl65536b, true),
                "zve32f" => res.set(Extension::Ext_Zve32f, true),
                "zve32x" => res.set(Extension::Ext_Zve32x, true),
                "zve64d" => res.set(Extension::Ext_Zve64d, true),
                "zve64f" => res.set(Extension::Ext_Zve64f, true),
                "zve64x" => res.set(Extension::Ext_Zve64x, true),
                "zvabd" => res.set(Extension::Ext_Zvabd, true),
                "zvfbfmin" => res.set(Extension::Ext_Zvfbfmin, true),
                "zvfbfwma" => res.set(Extension::Ext_Zvfbfwma, true),
                "zvfh" => res.set(Extension::Ext_Zvfh, true),
                "zvfhmin" => res.set(Extension::Ext_Zvfhmin, true),
                "zvbb" => res.set(Extension::Ext_Zvbb, true),
                "zvbc" => res.set(Extension::Ext_Zvbc, true),
                "zvkb" => res.set(Extension::Ext_Zvkb, true),
                "zvkg" => res.set(Extension::Ext_Zvkg, true),
                "zvkned" => res.set(Extension::Ext_Zvkned, true),
                "zvknha" => res.set(Extension::Ext_Zvknha, true),
                "zvknhb" => res.set(Extension::Ext_Zvknhb, true),
                "zvksed" => res.set(Extension::Ext_Zvksed, true),
                "zvksh" => res.set(Extension::Ext_Zvksh, true),
                "zvkt" => res.set(Extension::Ext_Zvkt, true),
                "zvkn" => res.set(Extension::Ext_Zvkn, true),
                "zvknc" => res.set(Extension::Ext_Zvknc, true),
                "zvkng" => res.set(Extension::Ext_Zvkng, true),
                "zvks" => res.set(Extension::Ext_Zvks, true),
                "zvksc" => res.set(Extension::Ext_Zvksc, true),
                "zvksg" => res.set(Extension::Ext_Zvksg, true),
                "ss1p12" => res.set(Extension::Ext_Ss1p12, true),
                "ss1p13" => res.set(Extension::Ext_Ss1p13, true),
                "ssccptr" => res.set(Extension::Ext_Ssccptr, true),
                "ssccfg" => res.set(Extension::Ext_Ssccfg, true),
                "sscofpmf" => res.set(Extension::Ext_Sscofpmf, true),
                "sscounterenw" => res.set(Extension::Ext_Sscounterenw, true),
                "sscsrind" => res.set(Extension::Ext_Sscsrind, true),
                "ssdbltrp" => res.set(Extension::Ext_Ssdbltrp, true),
                "ssnpm" => res.set(Extension::Ext_Ssnpm, true),
                "ssstateen" => res.set(Extension::Ext_Ssstateen, true),
                "ssstrict" => res.set(Extension::Ext_Ssstrict, true),
                "sdtrig" => res.set(Extension::Ext_Sdtrig, true),
                "sstc" => res.set(Extension::Ext_Sstc, true),
                "sstvala" => res.set(Extension::Ext_Sstvala, true),
                "sstvecd" => res.set(Extension::Ext_Sstvecd, true),
                "ssu64xl" => res.set(Extension::Ext_Ssu64xl, true),
                "svbare" => res.set(Extension::Ext_Svbare, true),
                "sv32" => res.set(Extension::Ext_Sv32, true),
                "sv39" => res.set(Extension::Ext_Sv39, true),
                "sv48" => res.set(Extension::Ext_Sv48, true),
                "sv57" => res.set(Extension::Ext_Sv57, true),
                "svade" => res.set(Extension::Ext_Svade, true),
                "svadu" => res.set(Extension::Ext_Svadu, true),
                "svinval" => res.set(Extension::Ext_Svinval, true),
                "svnapot" => res.set(Extension::Ext_Svnapot, true),
                "svpbmt" => res.set(Extension::Ext_Svpbmt, true),
                "svrsw60t59b" => res.set(Extension::Ext_Svrsw60t59b, true),
                "svukte" => res.set(Extension::Ext_Svukte, true),
                "svvptc" => res.set(Extension::Ext_Svvptc, true),
                "smcdeleg" => res.set(Extension::Ext_Smcdeleg, true),
                "smcntrpmf" => res.set(Extension::Ext_Smcntrpmf, true),
                "smcsrind" => res.set(Extension::Ext_Smcsrind, true),
                "smdbltrp" => res.set(Extension::Ext_Smdbltrp, true),
                "smmpm" => res.set(Extension::Ext_Smmpm, true),
                "smnpm" => res.set(Extension::Ext_Smnpm, true),
                "smstateen" => res.set(Extension::Ext_Smstateen, true),
                "ssqosid" => res.set(Extension::Ext_Ssqosid, true),
                "sspm" => res.set(Extension::Ext_Sspm, true),
                "supm" => res.set(Extension::Ext_Supm, true),
                _ => return err!("unknown extension '{ext}'"),
            }
        }
        Ok(res)
    }
    pub const fn all() -> Self {
        Self {
            bits: [0xffffffffffffffff, 0xffffffffffffffff, 0xffffff],
        }
    }
    pub const fn has(&self, ext: Extension) -> bool {
        let index = ext as usize;
        (self.bits[index / 64] >> (index % 64)) & 1 == 1
    }
    pub fn set(&mut self, ext: Extension, supported: bool) {
        let index = ext as usize;
        let mask = 1_u64 << (index % 64);
        if supported {
            self.bits[index / 64] |= mask;
        } else {
            self.bits[index / 64] &= !mask;
        }
    }
}
/// Tells if the bit of the extension is set and its requirements are met,
/// as `hartSupports` does in Sail. For instance `D` needs `F`.
pub fn is_extension_supported(ctx: &Context, ext: Extension) -> bool {
    let bit = ctx.extensions.has(ext);
    match ext {
        Extension::Ext_M => bit,
        Extension::Ext_A => bit,
        Extension::Ext_F => bit,
        Extension::Ext_D => bit && (is_extension_supported(ctx, Extension::Ext_F)),
        Extension::Ext_B => bit,
        Extension::Ext_V => bit,
        Extension::Ext_S => bit,
        Extension::Ext_U => bit,
        Extension::Ext_H => bit,
        Extension::Ext_Sha => bit,
        Extension::Ext_Shcounterenw => bit,
        Extension::Ext_Shgatpa => bit,
        Extension::Ext_Shlcofideleg => bit,
        Extension::Ext_Shtvala => bit,
        Extension::Ext_Shvsatpa => bit,
        Extension::Ext_Shvstvala => bit,
        Extension::Ext_Shvstvecd => bit,
        Extension::Ext_Zibi => bit,
        Extension::Ext_Zic64b => bit,
        Extension::Ext_Zicbom => bit,
        Extension::Ext_Zicbop => bit,
        Extension::Ext_Zicboz => bit,
        Extension::Ext_Zicfilp => bit,
        Extension::Ext_Zicfiss => bit,
        Extension::Ext_Zicntr => bit,
        Extension::Ext_Zicond => bit,
        Extension::Ext_Zicsr => bit,
        Extension::Ext_Zifencei => bit,
        Extension::Ext_Zihintntl => bit,
        Extension::Ext_Zihintpause => bit,
        Extension::Ext_Zihpm => bit,
        Extension::Ext_Zilx => bit,
        Extension::Ext_Zimop => bit,
        Extension::Ext_Zmmul => bit,
        Extension::Ext_Zaamo => bit,
        Extension::Ext_Zabha => bit,
        Extension::Ext_Zacas => bit,
        Extension::Ext_Zalrsc => bit,
        Extension::Ext_Zama16b => bit,
        Extension::Ext_Zawrs => bit,
        Extension::Ext_Za64rs => bit,
        Extension::Ext_Za128rs => bit,
        Extension::Ext_Zfa => bit,
        Extension::Ext_Zfbfmin => bit,
        Extension::Ext_Zfh => bit,
        Extension::Ext_Zfhmin => bit,
        Extension::Ext_Zfinx => bit,
        Extension::Ext_Zdinx => bit,
        Extension::Ext_Zca => bit,
        Extension::Ext_Zcb => bit,
        Extension::Ext_Zcd => bit,
        Extension::Ext_Zcf => bit && (ctx.is_32bit()),
        Extension::Ext_Zcmop => bit,
        Extension::Ext_C => {
            bit && ((is_extension_supported(ctx, Extension::Ext_Zca))
                && (((is_extension_supported(ctx, Extension::Ext_Zcf))
                    || ((!(is_extension_supported(ctx, Extension::Ext_F)))
                        || (!(ctx.is_32bit()))))
                    && ((is_extension_supported(ctx, Extension::Ext_Zcd))
                        || (!(is_extension_supported(ctx, Extension::Ext_D))))))
        }
        Extension::Ext_Zba => bit,
        Extension::Ext_Zbb => bit,
        Extension::Ext_Zbc => bit,
        Extension::Ext_Zbkb => bit,
        Extension::Ext_Zbkc => bit,
        Extension::Ext_Zbkx => bit,
        Extension::Ext_Zbs => bit,
        Extension::Ext_Ziccamoa => bit,
        Extension::Ext_Ziccamoc => bit,
        Extension::Ext_Ziccif => bit,
        Extension::Ext_Zicclsm => bit,
        Extension::Ext_Ziccrse => bit,
        Extension::Ext_Zknd => bit,
        Extension::Ext_Zkne => bit,
        Extension::Ext_Zknh => bit,
        Extension::Ext_Zkr => bit,
        Extension::Ext_Zksed => bit,
        Extension::Ext_Zksh => bit,
        Extension::Ext_Zkt => bit,
        Extension::Ext_Zhinx => bit,
        Extension::Ext_Zhinxmin => bit,
        Extension::Ext_Zvl32b => bit,
        Extension::Ext_Zvl64b => bit,
        Extension::Ext_Zvl128b => bit,
        Extension::Ext_Zvl256b => bit,
        Extension::Ext_Zvl512b => bit,
        Extension::Ext_Zvl1024b => bit,
        Extension::Ext_Zvl2048b => bit,
        Extension::Ext_Zvl4096b => bit,
        Extension::Ext_Zvl8192b => bit,
        Extension::Ext_Zvl16384b => bit,
        Extension::Ext_Zvl32768b => bit,
        Extension::Ext_Zvl65536b => bit,
        Extension::Ext_Zve32f => bit,
        Extension::Ext_Zve32x => bit,
        Extension::Ext_Zve64d => bit,
        Extension::Ext_Zve64f => bit,
        Extension::Ext_Zve64x => bit,
        Extension::Ext_Zvabd => bit,
        Extension::Ext_Zvfbfmin => bit,
        Extension::Ext_Zvfbfwma => bit,
        Extension::Ext_Zvfh => bit,
        Extension::Ext_Zvfhmin => bit,
        Extension::Ext_Zvbb => bit,
        Extension::Ext_Zvbc => bit,
        Extension::Ext_Zvkb => bit,
        Extension::Ext_Zvkg => bit,
        Extension::Ext_Zvkned => bit,
        Extension::Ext_Zvknha => bit,
        Extension::Ext_Zvknhb => bit,
        Extension::Ext_Zvksed => bit,
        Extension::Ext_Zvksh => bit,
        Extension::Ext_Zvkt => bit,
        Extension::Ext_Zvkn => {
            bit && ((is_extension_supported(ctx, Extension::Ext_Zvkned))
                && ((is_extension_supported(ctx, Extension::Ext_Zvknhb))
                    && ((is_extension_supported(ctx, Extension::Ext_Zvkb))
                        && (is_extension_supported(ctx, Extension::Ext_Zvkt)))))
        }
        Extension::Ext_Zvknc => {
            bit && ((is_extension_supported(ctx, Extension::Ext_Zvkn))
                && (is_extension_supported(ctx, Extension::Ext_Zvbc)))
        }
        Extension::Ext_Zvkng => {
            bit && ((is_extension_supported(ctx, Extension::Ext_Zvkn))
                && (is_extension_supported(ctx, Extension::Ext_Zvkg)))
        }
        Extension::Ext_Zvks => {
            bit && ((is_extension_supported(ctx, Extension::Ext_Zvksed))
                && ((is_extension_supported(ctx, Extension::Ext_Zvksh))
                    && ((is_extension_supported(ctx, Extension::Ext_Zvkb))
                        && (is_extension_supported(ctx, Extension::Ext_Zvkt)))))
        }
        Extension::Ext_Zvksc => {
            bit && ((is_extension_supported(ctx, Extension::Ext_Zvks))
                && (is_extension_supported(ctx, Extension::Ext_Zvbc)))
        }
        Extension::Ext_Zvksg => {
            bit && ((is_extension_supported(ctx, Extension::Ext_Zvks))
                && (is_extension_supported(ctx, Extension::Ext_Zvkg)))
        }
        Extension::Ext_Ss1p12 => bit && (is_extension_supported(ctx, Extension::Ext_S)),
        Extension::Ext_Ss1p13 => bit && (is_extension_supported(ctx, Extension::Ext_S)),
        Extension::Ext_Ssccptr => bit,
        Extension::Ext_Ssccfg => bit,
        Extension::Ext_Sscofpmf => bit,
        Extension::Ext_Sscounterenw => bit,
        Extension::Ext_Sscsrind => bit,
        Extension::Ext_Ssdbltrp => bit,
        Extension::Ext_Ssnpm => bit && (ctx.is_64bit()),
        Extension::Ext_Ssstateen => bit,
        Extension::Ext_Ssstrict => bit,
        Extension::Ext_Sdtrig => bit,
        Extension::Ext_Sstc => bit,
        Extension::Ext_Sstvala => bit,
        Extension::Ext_Sstvecd => bit,
        Extension::Ext_Ssu64xl => {
            bit && ((is_extension_supported(ctx, Extension::Ext_S)) && (ctx.is_64bit()))
        }
        Extension::Ext_Svbare => bit,
        Extension::Ext_Sv32 => bit && (ctx.is_32bit()),
        Extension::Ext_Sv39 => bit && (ctx.is_64bit()),
        Extension::Ext_Sv48 => bit && (ctx.is_64bit()),
        Extension::Ext_Sv57 => bit && (ctx.is_64bit()),
        Extension::Ext_Svade => bit,
        Extension::Ext_Svadu => bit,
        Extension::Ext_Svinval => bit,
        Extension::Ext_Svnapot => bit && (ctx.is_64bit()),
        Extension::Ext_Svpbmt => bit && (ctx.is_64bit()),
        Extension::Ext_Svrsw60t59b => bit,
        Extension::Ext_Svukte => bit && (ctx.is_64bit()),
        Extension::Ext_Svvptc => bit,
        Extension::Ext_Smcdeleg => bit,
        Extension::Ext_Smcntrpmf => bit,
        Extension::Ext_Smcsrind => bit,
        Extension::Ext_Smdbltrp => bit,
        Extension::Ext_Smmpm => bit && (ctx.is_64bit()),
        Extension::Ext_Smnpm => bit && (ctx.is_64bit()),
        Extension::Ext_Smstateen => bit,
        Extension::Ext_Ssqosid => bit,
        Extension::Ext_Sspm => {
            bit && ((is_extension_supported(ctx, Extension::Ext_Smnpm))
                && (is_extension_supported(ctx, Extension::Ext_S)))
        }
        Extension::Ext_Supm => bit && (is_extension_supported(ctx, Extension::Ext_U)),
    }
}
/// Tells if the extension is enabled, as `currentlyEnabled` does in Sail.
/// The state of the hart, such as `misa`, is not known and assumed to allow it.
pub fn is_extension_enabled(ctx: &Context, ext: Extension) -> bool {
    match ext {
        Extension::Ext_M => is_extension_supported(ctx, Extension::Ext_M),
        Extension::Ext_A => is_extension_supported(ctx, Extension::Ext_A),
        Extension::Ext_F => {
            (is_extension_supported(ctx, Extension::Ext_F))
                && (is_extension_enabled(ctx, Extension::Ext_Zicsr))
        }
        Extension::Ext_D => {
            (is_extension_supported(ctx, Extension::Ext_D))
                && (is_extension_enabled(ctx, Extension::Ext_F))
        }
        Extension::Ext_B => is_extension_supported(ctx, Extension::Ext_B),
        Extension::Ext_V => {
            (is_extension_supported(ctx, Extension::Ext_V))
                && ((is_extension_enabled(ctx, Extension::Ext_Zvl128b))
                    && (is_extension_enabled(ctx, Extension::Ext_Zve64d)))
        }
        Extension::Ext_S => {
            (is_extension_supported(ctx, Extension::Ext_S))
                && (is_extension_enabled(ctx, Extension::Ext_Zicsr))
        }
        Extension::Ext_U => {
            (is_extension_supported(ctx, Extension::Ext_U))
                && (is_extension_enabled(ctx, Extension::Ext_Zicsr))
        }
        Extension::Ext_H => {
            (is_extension_supported(ctx, Extension::Ext_H))
                && ((is_extension_enabled(ctx, Extension::Ext_S))
                    && ((is_extension_enabled(ctx, Extension::Ext_Sv32))
                        || (is_extension_enabled(ctx, Extension::Ext_Sv39))))
        }
        Extension::Ext_Sha => {
            (is_extension_supported(ctx, Extension::Ext_Sha))
                && ((is_extension_enabled(ctx, Extension::Ext_H))
                    && ((is_extension_enabled(ctx, Extension::Ext_Ssstateen))
                        && ((is_extension_enabled(ctx, Extension::Ext_Shcounterenw))
                            && ((is_extension_enabled(ctx, Extension::Ext_Shgatpa))
                                && ((is_extension_enabled(ctx, Extension::Ext_Shtvala))
                                    && ((is_extension_enabled(ctx, Extension::Ext_Shvsatpa))
                                        && ((is_extension_enabled(
                                            ctx,
                                            Extension::Ext_Shvstvala,
                                        )) && (is_extension_enabled(
                                            ctx,
                                            Extension::Ext_Shvstvecd,
                                        )))))))))
        }
        Extension::Ext_Shcounterenw => {
            (is_extension_supported(ctx, Extension::Ext_Shcounterenw))
                && (is_extension_enabled(ctx, Extension::Ext_H))
        }
        Extension::Ext_Shgatpa => {
            (is_extension_supported(ctx, Extension::Ext_Shgatpa))
                && (is_extension_enabled(ctx, Extension::Ext_H))
        }
        Extension::Ext_Shlcofideleg => {
            (is_extension_supported(ctx, Extension::Ext_Shlcofideleg))
                && ((is_extension_enabled(ctx, Extension::Ext_H))
                    && (is_extension_enabled(ctx, Extension::Ext_Sscofpmf)))
        }
        Extension::Ext_Shtvala => {
            (is_extension_supported(ctx, Extension::Ext_Shtvala))
                && (is_extension_enabled(ctx, Extension::Ext_H))
        }
        Extension::Ext_Shvsatpa => {
            (is_extension_supported(ctx, Extension::Ext_Shvsatpa))
                && (is_extension_enabled(ctx, Extension::Ext_H))
        }
        Extension::Ext_Shvstvala => {
            (is_extension_supported(ctx, Extension::Ext_Shvstvala))
                && (is_extension_enabled(ctx, Extension::Ext_H))
        }
        Extension::Ext_Shvstvecd => {
            (is_extension_supported(ctx, Extension::Ext_Shvstvecd))
                && (is_extension_enabled(ctx, Extension::Ext_H))
        }
        Extension::Ext_Zibi => is_extension_supported(ctx, Extension::Ext_Zibi),
        Extension::Ext_Zic64b => is_extension_supported(ctx, Extension::Ext_Zic64b),
        Extension::Ext_Zicbom => is_extension_supported(ctx, Extension::Ext_Zicbom),
        Extension::Ext_Zicbop => is_extension_supported(ctx, Extension::Ext_Zicbop),
        Extension::Ext_Zicboz => is_extension_supported(ctx, Extension::Ext_Zicboz),
        Extension::Ext_Zicfilp => {
            (is_extension_enabled(ctx, Extension::Ext_Zicsr))
                && (is_extension_supported(ctx, Extension::Ext_Zicfilp))
        }
        Extension::Ext_Zicfiss => {
            (is_extension_supported(ctx, Extension::Ext_Zicfiss))
                && ((is_extension_enabled(ctx, Extension::Ext_Zicsr))
                    && ((is_extension_enabled(ctx, Extension::Ext_Zimop))
                        && (is_extension_enabled(ctx, Extension::Ext_Zaamo))))
        }
        Extension::Ext_Zicntr => {
            (is_extension_supported(ctx, Extension::Ext_Zicntr))
                && (is_extension_enabled(ctx, Extension::Ext_Zicsr))
        }
        Extension::Ext_Zicond => is_extension_supported(ctx, Extension::Ext_Zicond),
        Extension::Ext_Zicsr => is_extension_supported(ctx, Extension::Ext_Zicsr),
        Extension::Ext_Zifencei => is_extension_supported(ctx, Extension::Ext_Zifencei),
        Extension::Ext_Zihintntl => is_extension_supported(ctx, Extension::Ext_Zihintntl),
        Extension::Ext_Zihintpause => is_extension_supported(ctx, Extension::Ext_Zihintpause),
        Extension::Ext_Zihpm => {
            (is_extension_supported(ctx, Extension::Ext_Zihpm))
                && (is_extension_enabled(ctx, Extension::Ext_Zicsr))
        }
        Extension::Ext_Zilx => is_extension_supported(ctx, Extension::Ext_Zilx),
        Extension::Ext_Zimop => is_extension_supported(ctx, Extension::Ext_Zimop),
        Extension::Ext_Zmmul => {
            (is_extension_supported(ctx, Extension::Ext_Zmmul))
                || (is_extension_enabled(ctx, Extension::Ext_M))
        }
        Extension::Ext_Zaamo => {
            (is_extension_supported(ctx, Extension::Ext_Zaamo))
                || (is_extension_enabled(ctx, Extension::Ext_A))
        }
        Extension::Ext_Zabha => {
            (is_extension_supported(ctx, Extension::Ext_Zabha))
                && (is_extension_enabled(ctx, Extension::Ext_Zaamo))
        }
        Extension::Ext_Zacas => {
            (is_extension_supported(ctx, Extension::Ext_Zacas))
                && (is_extension_enabled(ctx, Extension::Ext_Zaamo))
        }
        Extension::Ext_Zalrsc => {
            (is_extension_supported(ctx, Extension::Ext_Zalrsc))
                || (is_extension_enabled(ctx, Extension::Ext_A))
        }
        Extension::Ext_Zama16b => is_extension_supported(ctx, Extension::Ext_Zama16b),
        Extension::Ext_Zawrs => is_extension_supported(ctx, Extension::Ext_Zawrs),
        Extension::Ext_Za64rs => {
            (is_extension_supported(ctx, Extension::Ext_Za64rs))
                && (is_extension_enabled(ctx, Extension::Ext_Zalrsc))
        }
        Extension::Ext_Za128rs => {
            (is_extension_supported(ctx, Extension::Ext_Za128rs))
                && (is_extension_enabled(ctx, Extension::Ext_Zalrsc))
        }
        Extension::Ext_Zfa => {
            (is_extension_supported(ctx, Extension::Ext_Zfa))
                && (is_extension_enabled(ctx, Extension::Ext_F))
        }
        Extension::Ext_Zfbfmin => {
            (is_extension_supported(ctx, Extension::Ext_Zfbfmin))
                && (is_extension_enabled(ctx, Extension::Ext_F))
        }
        Extension::Ext_Zfh => {
            (is_extension_supported(ctx, Extension::Ext_Zfh))
                && (is_extension_enabled(ctx, Extension::Ext_F))
        }
        Extension::Ext_Zfhmin => {
            ((is_extension_supported(ctx, Extension::Ext_Zfhmin))
                && (is_extension_enabled(ctx, Extension::Ext_F)))
                || (is_extension_enabled(ctx, Extension::Ext_Zfh))
        }
        Extension::Ext_Zfinx => {
            (is_extension_supported(ctx, Extension::Ext_Zfinx))
                && (is_extension_enabled(ctx, Extension::Ext_Zicsr))
        }
        Extension::Ext_Zdinx => {
            (is_extension_supported(ctx, Extension::Ext_Zdinx))
                && (is_extension_enabled(ctx, Extension::Ext_Zfinx))
        }
        Extension::Ext_Zca => {
            (is_extension_supported(ctx, Extension::Ext_Zca))
                && ((is_extension_enabled(ctx, Extension::Ext_C))
                    || (!(is_extension_supported(ctx, Extension::Ext_C))))
        }
        Extension::Ext_Zcb => {
            (is_extension_supported(ctx, Extension::Ext_Zcb))
                && (is_extension_enabled(ctx, Extension::Ext_Zca))
        }
        Extension::Ext_Zcd => {
            (is_extension_supported(ctx, Extension::Ext_Zcd))
                && ((is_extension_enabled(ctx, Extension::Ext_D))
                    && ((is_extension_enabled(ctx, Extension::Ext_Zca))
                        && ((is_extension_enabled(ctx, Extension::Ext_C))
                            || (!(is_extension_supported(ctx, Extension::Ext_C))))))
        }
        Extension::Ext_Zcf => {
            (is_extension_supported(ctx, Extension::Ext_Zcf))
                && ((is_extension_enabled(ctx, Extension::Ext_F))
                    && ((is_extension_enabled(ctx, Extension::Ext_Zca))
                        && ((is_extension_enabled(ctx, Extension::Ext_C))
                            || (!(is_extension_supported(ctx, Extension::Ext_C))))))
        }
        Extension::Ext_Zcmop => {
            (is_extension_supported(ctx, Extension::Ext_Zcmop))
                && (is_extension_enabled(ctx, Extension::Ext_Zca))
        }
        Extension::Ext_C => is_extension_supported(ctx, Extension::Ext_C),
        Extension::Ext_Zba => {
            (is_extension_supported(ctx, Extension::Ext_Zba))
                || (is_extension_enabled(ctx, Extension::Ext_B))
        }
        Extension::Ext_Zbb => {
            (is_extension_supported(ctx, Extension::Ext_Zbb))
                || (is_extension_enabled(ctx, Extension::Ext_B))
        }
        Extension::Ext_Zbc => is_extension_supported(ctx, Extension::Ext_Zbc),
        Extension::Ext_Zbkb => is_extension_supported(ctx, Extension::Ext_Zbkb),
        Extension::Ext_Zbkc => is_extension_supported(ctx, Extension::Ext_Zbkc),
        Extension::Ext_Zbkx => is_extension_supported(ctx, Extension::Ext_Zbkx),
        Extension::Ext_Zbs => {
            (is_extension_supported(ctx, Extension::Ext_Zbs))
                || (is_extension_enabled(ctx, Extension::Ext_B))
        }
        Extension::Ext_Ziccamoa => is_extension_supported(ctx, Extension::Ext_Ziccamoa),
        Extension::Ext_Ziccamoc => is_extension_supported(ctx, Extension::Ext_Ziccamoc),
        Extension::Ext_Ziccif => is_extension_supported(ctx, Extension::Ext_Ziccif),
        Extension::Ext_Zicclsm => is_extension_supported(ctx, Extension::Ext_Zicclsm),
        Extension::Ext_Ziccrse => is_extension_supported(ctx, Extension::Ext_Ziccrse),
        Extension::Ext_Zknd => is_extension_supported(ctx, Extension::Ext_Zknd),
        Extension::Ext_Zkne => is_extension_supported(ctx, Extension::Ext_Zkne),
        Extension::Ext_Zknh => is_extension_supported(ctx, Extension::Ext_Zknh),
        Extension::Ext_Zkr => is_extension_supported(ctx, Extension::Ext_Zkr),
        Extension::Ext_Zksed => is_extension_supported(ctx, Extension::Ext_Zksed),
        Extension::Ext_Zksh => is_extension_supported(ctx, Extension::Ext_Zksh),
        Extension::Ext_Zkt => is_extension_supported(ctx, Extension::Ext_Zkt),
        Extension::Ext_Zhinx => {
            (is_extension_supported(ctx, Extension::Ext_Zhinx))
                && (is_extension_enabled(ctx, Extension::Ext_Zfinx))
        }
        Extension::Ext_Zhinxmin => {
            ((is_extension_supported(ctx, Extension::Ext_Zhinxmin))
                && (is_extension_enabled(ctx, Extension::Ext_Zfinx)))
                || (is_extension_enabled(ctx, Extension::Ext_Zhinx))
        }
        Extension::Ext_Zvl32b => is_extension_supported(ctx, Extension::Ext_Zvl32b),
        Extension::Ext_Zvl64b => is_extension_supported(ctx, Extension::Ext_Zvl64b),
        Extension::Ext_Zvl128b => is_extension_supported(ctx, Extension::Ext_Zvl128b),
        Extension::Ext_Zvl256b => is_extension_supported(ctx, Extension::Ext_Zvl256b),
        Extension::Ext_Zvl512b => is_extension_supported(ctx, Extension::Ext_Zvl512b),
        Extension::Ext_Zvl1024b => is_extension_supported(ctx, Extension::Ext_Zvl1024b),
        Extension::Ext_Zvl2048b => is_extension_supported(ctx, Extension::Ext_Zvl2048b),
        Extension::Ext_Zvl4096b => is_extension_supported(ctx, Extension::Ext_Zvl4096b),
        Extension::Ext_Zvl8192b => is_extension_supported(ctx, Extension::Ext_Zvl8192b),
        Extension::Ext_Zvl16384b => is_extension_supported(ctx, Extension::Ext_Zvl16384b),
        Extension::Ext_Zvl32768b => is_extension_supported(ctx, Extension::Ext_Zvl32768b),
        Extension::Ext_Zvl65536b => is_extension_supported(ctx, Extension::Ext_Zvl65536b),
        Extension::Ext_Zve32f => {
            (is_extension_supported(ctx, Extension::Ext_Zve32f))
                && ((is_extension_enabled(ctx, Extension::Ext_Zve32x))
                    && (is_extension_enabled(ctx, Extension::Ext_F)))
        }
        Extension::Ext_Zve32x => {
            (is_extension_supported(ctx, Extension::Ext_Zve32x))
                && ((is_extension_enabled(ctx, Extension::Ext_Zvl32b))
                    && (is_extension_enabled(ctx, Extension::Ext_Zicsr)))
        }
        Extension::Ext_Zve64d => {
            (is_extension_supported(ctx, Extension::Ext_Zve64d))
                && ((is_extension_enabled(ctx, Extension::Ext_Zve64f))
                    && (is_extension_enabled(ctx, Extension::Ext_D)))
        }
        Extension::Ext_Zve64f => {
            (is_extension_supported(ctx, Extension::Ext_Zve64f))
                && ((is_extension_enabled(ctx, Extension::Ext_Zve64x))
                    && (is_extension_enabled(ctx, Extension::Ext_Zve32f)))
        }
        Extension::Ext_Zve64x => {
            (is_extension_supported(ctx, Extension::Ext_Zve64x))
                && ((is_extension_enabled(ctx, Extension::Ext_Zvl64b))
                    && (is_extension_enabled(ctx, Extension::Ext_Zve32x)))
        }
        Extension::Ext_Zvabd => {
            (is_extension_supported(ctx, Extension::Ext_Zvabd))
                && (is_extension_enabled(ctx, Extension::Ext_Zve32x))
        }
        Extension::Ext_Zvfbfmin => {
            (is_extension_supported(ctx, Extension::Ext_Zvfbfmin))
                && (is_extension_enabled(ctx, Extension::Ext_Zve32f))
        }
        Extension::Ext_Zvfbfwma => {
            (is_extension_supported(ctx, Extension::Ext_Zvfbfwma))
                && ((is_extension_enabled(ctx, Extension::Ext_Zvfbfmin))
                    && (is_extension_enabled(ctx, Extension::Ext_Zfbfmin)))
        }
        Extension::Ext_Zvfh => {
            (is_extension_supported(ctx, Extension::Ext_Zvfh))
                && ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
                    && (is_extension_enabled(ctx, Extension::Ext_Zfhmin)))
        }
        Extension::Ext_Zvfhmin => {
            ((is_extension_supported(ctx, Extension::Ext_Zvfhmin))
                && (is_extension_enabled(ctx, Extension::Ext_Zve32f)))
                || (is_extension_enabled(ctx, Extension::Ext_Zvfh))
        }
        Extension::Ext_Zvbb => {
            (is_extension_supported(ctx, Extension::Ext_Zvbb))
                && (is_extension_enabled(ctx, Extension::Ext_Zve32x))
        }
        Extension::Ext_Zvbc => {
            (is_extension_supported(ctx, Extension::Ext_Zvbc))
                && (is_extension_enabled(ctx, Extension::Ext_Zve64x))
        }
        Extension::Ext_Zvkb => {
            ((is_extension_supported(ctx, Extension::Ext_Zvkb))
                && (is_extension_enabled(ctx, Extension::Ext_Zve32x)))
                || (is_extension_enabled(ctx, Extension::Ext_Zvbb))
        }
        Extension::Ext_Zvkg => {
            (is_extension_supported(ctx, Extension::Ext_Zvkg))
                && (is_extension_enabled(ctx, Extension::Ext_Zve32x))
        }
        Extension::Ext_Zvkned => {
            (is_extension_supported(ctx, Extension::Ext_Zvkned))
                && (is_extension_enabled(ctx, Extension::Ext_Zve32x))
        }
        Extension::Ext_Zvknha => {
            (is_extension_supported(ctx, Extension::Ext_Zvknha))
                && (is_extension_enabled(ctx, Extension::Ext_Zve32x))
        }
        Extension::Ext_Zvknhb => {
            (is_extension_supported(ctx, Extension::Ext_Zvknhb))
                && (is_extension_enabled(ctx, Extension::Ext_Zve64x))
        }
        Extension::Ext_Zvksed => {
            (is_extension_supported(ctx, Extension::Ext_Zvksed))
                && (is_extension_enabled(ctx, Extension::Ext_Zve32x))
        }
        Extension::Ext_Zvksh => {
            (is_extension_supported(ctx, Extension::Ext_Zvksh))
                && (is_extension_enabled(ctx, Extension::Ext_Zve32x))
        }
        Extension::Ext_Zvkt => is_extension_supported(ctx, Extension::Ext_Zvkt),
        Extension::Ext_Zvkn => is_extension_supported(ctx, Extension::Ext_Zvkn),
        Extension::Ext_Zvknc => is_extension_supported(ctx, Extension::Ext_Zvknc),
        Extension::Ext_Zvkng => is_extension_supported(ctx, Extension::Ext_Zvkng),
        Extension::Ext_Zvks => is_extension_supported(ctx, Extension::Ext_Zvks),
        Extension::Ext_Zvksc => is_extension_supported(ctx, Extension::Ext_Zvksc),
        Extension::Ext_Zvksg => is_extension_supported(ctx, Extension::Ext_Zvksg),
        Extension::Ext_Ss1p12 => is_extension_supported(ctx, Extension::Ext_Ss1p12),
        Extension::Ext_Ss1p13 => is_extension_supported(ctx, Extension::Ext_Ss1p13),
        Extension::Ext_Ssccptr => {
            (is_extension_supported(ctx, Extension::Ext_Ssccptr))
                && ((is_extension_enabled(ctx, Extension::Ext_Sv32))
                    || (is_extension_enabled(ctx, Extension::Ext_Sv39)))
        }
        Extension::Ext_Ssccfg => {
            (is_extension_supported(ctx, Extension::Ext_Ssccfg))
                && (is_extension_enabled(ctx, Extension::Ext_Sscsrind))
        }
        Extension::Ext_Sscofpmf => {
            (is_extension_supported(ctx, Extension::Ext_Sscofpmf))
                && (is_extension_enabled(ctx, Extension::Ext_Zihpm))
        }
        Extension::Ext_Sscounterenw => {
            (is_extension_supported(ctx, Extension::Ext_Sscounterenw))
                && (is_extension_enabled(ctx, Extension::Ext_S))
        }
        Extension::Ext_Sscsrind => {
            ((is_extension_supported(ctx, Extension::Ext_Sscsrind))
                || (is_extension_enabled(ctx, Extension::Ext_Smcsrind)))
                && ((is_extension_enabled(ctx, Extension::Ext_Zicsr))
                    && (is_extension_enabled(ctx, Extension::Ext_S)))
        }
        Extension::Ext_Ssdbltrp => {
            (is_extension_supported(ctx, Extension::Ext_Ssdbltrp))
                && (is_extension_enabled(ctx, Extension::Ext_S))
        }
        Extension::Ext_Ssnpm => {
            (is_extension_supported(ctx, Extension::Ext_Ssnpm))
                && (is_extension_enabled(ctx, Extension::Ext_S))
        }
        Extension::Ext_Ssstateen => {
            (is_extension_supported(ctx, Extension::Ext_Ssstateen))
                && (is_extension_enabled(ctx, Extension::Ext_Zicsr))
        }
        Extension::Ext_Ssstrict => {
            (is_extension_supported(ctx, Extension::Ext_Ssstrict))
                && (is_extension_enabled(ctx, Extension::Ext_S))
        }
        Extension::Ext_Sdtrig => is_extension_supported(ctx, Extension::Ext_Sdtrig),
        Extension::Ext_Sstc => {
            (is_extension_supported(ctx, Extension::Ext_Sstc))
                && (is_extension_enabled(ctx, Extension::Ext_S))
        }
        Extension::Ext_Sstvala => {
            (is_extension_supported(ctx, Extension::Ext_Sstvala))
                && (is_extension_enabled(ctx, Extension::Ext_S))
        }
        Extension::Ext_Sstvecd => {
            (is_extension_supported(ctx, Extension::Ext_Sstvecd))
                && (is_extension_enabled(ctx, Extension::Ext_S))
        }
        Extension::Ext_Ssu64xl => {
            (is_extension_supported(ctx, Extension::Ext_Ssu64xl))
                && (is_extension_enabled(ctx, Extension::Ext_S))
        }
        Extension::Ext_Svbare => {
            (is_extension_supported(ctx, Extension::Ext_Svbare))
                && (is_extension_enabled(ctx, Extension::Ext_S))
        }
        Extension::Ext_Sv32 => {
            (is_extension_supported(ctx, Extension::Ext_Sv32))
                && (is_extension_enabled(ctx, Extension::Ext_S))
        }
        Extension::Ext_Sv39 => {
            (is_extension_supported(ctx, Extension::Ext_Sv39))
                && (is_extension_enabled(ctx, Extension::Ext_S))
        }
        Extension::Ext_Sv48 => {
            (is_extension_supported(ctx, Extension::Ext_Sv48))
                && (is_extension_enabled(ctx, Extension::Ext_S))
        }
        Extension::Ext_Sv57 => {
            (is_extension_supported(ctx, Extension::Ext_Sv57))
                && (is_extension_enabled(ctx, Extension::Ext_S))
        }
        Extension::Ext_Svade => is_extension_supported(ctx, Extension::Ext_Svade),
        Extension::Ext_Svadu => is_extension_supported(ctx, Extension::Ext_Svadu),
        Extension::Ext_Svinval => is_extension_supported(ctx, Extension::Ext_Svinval),
        Extension::Ext_Svnapot => {
            (is_extension_supported(ctx, Extension::Ext_Svnapot))
                && (is_extension_enabled(ctx, Extension::Ext_Sv39))
        }
        Extension::Ext_Svpbmt => {
            (is_extension_supported(ctx, Extension::Ext_Svpbmt))
                && (is_extension_enabled(ctx, Extension::Ext_Sv39))
        }
        Extension::Ext_Svrsw60t59b => {
            (is_extension_supported(ctx, Extension::Ext_Svrsw60t59b))
                && (is_extension_enabled(ctx, Extension::Ext_Sv39))
        }
        Extension::Ext_Svukte => {
            (is_extension_supported(ctx, Extension::Ext_Svukte))
                && (is_extension_enabled(ctx, Extension::Ext_Sv39))
        }
        Extension::Ext_Svvptc => {
            (is_extension_supported(ctx, Extension::Ext_Svvptc))
                && ((is_extension_enabled(ctx, Extension::Ext_Sv32))
                    || (is_extension_enabled(ctx, Extension::Ext_Sv39)))
        }
        Extension::Ext_Smcdeleg => {
            (is_extension_supported(ctx, Extension::Ext_Smcdeleg))
                && (is_extension_enabled(ctx, Extension::Ext_Sscsrind))
        }
        Extension::Ext_Smcntrpmf => {
            (is_extension_supported(ctx, Extension::Ext_Smcntrpmf))
                && (is_extension_enabled(ctx, Extension::Ext_Zicntr))
        }
        Extension::Ext_Smcsrind => {
            (is_extension_supported(ctx, Extension::Ext_Smcsrind))
                && (is_extension_enabled(ctx, Extension::Ext_Zicsr))
        }
        Extension::Ext_Smdbltrp => is_extension_supported(ctx, Extension::Ext_Smdbltrp),
        Extension::Ext_Smmpm => is_extension_supported(ctx, Extension::Ext_Smmpm),
        Extension::Ext_Smnpm => is_extension_supported(ctx, Extension::Ext_Smnpm),
        Extension::Ext_Smstateen => {
            (is_extension_supported(ctx, Extension::Ext_Smstateen))
                && (is_extension_enabled(ctx, Extension::Ext_Zicsr))
        }
        Extension::Ext_Ssqosid => {
            (is_extension_supported(ctx, Extension::Ext_Ssqosid))
                && (is_extension_enabled(ctx, Extension::Ext_Zicsr))
        }
        Extension::Ext_Sspm => {
            (is_extension_supported(ctx, Extension::Ext_Sspm))
                && (is_extension_enabled(ctx, Extension::Ext_S))
        }
        Extension::Ext_Supm => {
            (is_extension_supported(ctx, Extension::Ext_Supm))
                && (is_extension_enabled(ctx, Extension::Ext_U))
        }
    }
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum Signedness {
    Signed,
    Unsigned,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum VectorHalf {
    High,
    Low,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum amoop {
    AMOSWAP,
    AMOAND,
    AMOOR,
    AMOXOR,
    AMOADD,
    AMOMIN,
    AMOMAX,
    AMOMINU,
    AMOMAXU,
    AMOCAS,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum biop {
    BEQI,
    BNEI,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum biop_zbs {
    BCLRI,
    BEXTI,
    BINVI,
    BSETI,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum bop {
    BEQ,
    BNE,
    BLT,
    BGE,
    BLTU,
    BGEU,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum brop_zbb {
    ANDN,
    ORN,
    XNOR,
    MAX,
    MAXU,
    MIN,
    MINU,
    ROL,
    ROR,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum brop_zbkb {
    PACK,
    PACKH,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum brop_zbs {
    BCLR,
    BEXT,
    BINV,
    BSET,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum bropw_zbb {
    ROLW,
    RORW,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum cbop_zicbom {
    CBO_CLEAN,
    CBO_FLUSH,
    CBO_INVAL,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum cbop_zicbop {
    PREFETCH_I,
    PREFETCH_R,
    PREFETCH_W,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum csrop {
    CSRRW,
    CSRRS,
    CSRRC,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum extop_zbb {
    SEXTB,
    SEXTH,
    ZEXTH,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_bin_f_op_D {
    FSGNJ_D,
    FSGNJN_D,
    FSGNJX_D,
    FMIN_D,
    FMAX_D,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_bin_f_op_H {
    FSGNJ_H,
    FSGNJN_H,
    FSGNJX_H,
    FMIN_H,
    FMAX_H,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_bin_op_f_S {
    FSGNJ_S,
    FSGNJN_S,
    FSGNJX_S,
    FMIN_S,
    FMAX_S,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_bin_op_x_S {
    FEQ_S,
    FLT_S,
    FLE_S,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_bin_rm_op_D {
    FADD_D,
    FSUB_D,
    FMUL_D,
    FDIV_D,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_bin_rm_op_H {
    FADD_H,
    FSUB_H,
    FMUL_H,
    FDIV_H,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_bin_rm_op_S {
    FADD_S,
    FSUB_S,
    FMUL_S,
    FDIV_S,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_bin_x_op_D {
    FEQ_D,
    FLT_D,
    FLE_D,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_bin_x_op_H {
    FEQ_H,
    FLT_H,
    FLE_H,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_madd_op_D {
    FMADD_D,
    FMSUB_D,
    FNMSUB_D,
    FNMADD_D,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_madd_op_H {
    FMADD_H,
    FMSUB_H,
    FNMSUB_H,
    FNMADD_H,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_madd_op_S {
    FMADD_S,
    FMSUB_S,
    FNMSUB_S,
    FNMADD_S,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_un_f_op_D {
    FMV_D_X,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_un_f_op_H {
    FMV_H_X,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_un_op_f_S {
    FMV_W_X,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_un_op_x_S {
    FCLASS_S,
    FMV_X_W,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_un_rm_ff_op_D {
    FSQRT_D,
    FCVT_S_D,
    FCVT_D_S,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_un_rm_ff_op_H {
    FSQRT_H,
    FCVT_H_S,
    FCVT_H_D,
    FCVT_S_H,
    FCVT_D_H,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_un_rm_ff_op_S {
    FSQRT_S,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_un_rm_fx_op_D {
    FCVT_W_D,
    FCVT_WU_D,
    FCVT_L_D,
    FCVT_LU_D,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_un_rm_fx_op_H {
    FCVT_W_H,
    FCVT_WU_H,
    FCVT_L_H,
    FCVT_LU_H,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_un_rm_fx_op_S {
    FCVT_W_S,
    FCVT_WU_S,
    FCVT_L_S,
    FCVT_LU_S,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_un_rm_xf_op_D {
    FCVT_D_W,
    FCVT_D_WU,
    FCVT_D_L,
    FCVT_D_LU,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_un_rm_xf_op_H {
    FCVT_H_W,
    FCVT_H_WU,
    FCVT_H_L,
    FCVT_H_LU,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_un_rm_xf_op_S {
    FCVT_S_W,
    FCVT_S_WU,
    FCVT_S_L,
    FCVT_S_LU,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_un_x_op_D {
    FCLASS_D,
    FMV_X_D,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum f_un_x_op_H {
    FCLASS_H,
    FMV_X_H,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum fvffunct6 {
    VF_VADD,
    VF_VSUB,
    VF_VMIN,
    VF_VMAX,
    VF_VSGNJ,
    VF_VSGNJN,
    VF_VSGNJX,
    VF_VDIV,
    VF_VRDIV,
    VF_VMUL,
    VF_VRSUB,
    VF_VSLIDE1UP,
    VF_VSLIDE1DOWN,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum fvfmafunct6 {
    VF_VMADD,
    VF_VNMADD,
    VF_VMSUB,
    VF_VNMSUB,
    VF_VMACC,
    VF_VNMACC,
    VF_VMSAC,
    VF_VNMSAC,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum fvfmfunct6 {
    VFM_VMFEQ,
    VFM_VMFLE,
    VFM_VMFLT,
    VFM_VMFNE,
    VFM_VMFGT,
    VFM_VMFGE,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum fvvfunct6 {
    FVV_VADD,
    FVV_VSUB,
    FVV_VMIN,
    FVV_VMAX,
    FVV_VSGNJ,
    FVV_VSGNJN,
    FVV_VSGNJX,
    FVV_VDIV,
    FVV_VMUL,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum fvvmafunct6 {
    FVV_VMADD,
    FVV_VNMADD,
    FVV_VMSUB,
    FVV_VNMSUB,
    FVV_VMACC,
    FVV_VNMACC,
    FVV_VMSAC,
    FVV_VNMSAC,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum fvvmfunct6 {
    FVVM_VMFEQ,
    FVVM_VMFLE,
    FVVM_VMFLT,
    FVVM_VMFNE,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum fwffunct6 {
    FWF_VADD,
    FWF_VSUB,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum fwvffunct6 {
    FWVF_VADD,
    FWVF_VSUB,
    FWVF_VMUL,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum fwvfmafunct6 {
    FWVF_VMACC,
    FWVF_VNMACC,
    FWVF_VMSAC,
    FWVF_VNMSAC,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum fwvfunct6 {
    FWV_VADD,
    FWV_VSUB,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum fwvvfunct6 {
    FWVV_VADD,
    FWVV_VSUB,
    FWVV_VMUL,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum fwvvmafunct6 {
    FWVV_VMACC,
    FWVV_VNMACC,
    FWVV_VMSAC,
    FWVV_VNMSAC,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum hlvop {
    HLV,
    HLVX,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum indexed_mop {
    INDEXED_UNORDERED,
    INDEXED_ORDERED,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum iop {
    ADDI,
    SLTI,
    SLTIU,
    XORI,
    ORI,
    ANDI,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum mmfunct6 {
    MM_VMAND,
    MM_VMNAND,
    MM_VMANDN,
    MM_VMXOR,
    MM_VMOR,
    MM_VMNOR,
    MM_VMORN,
    MM_VMXNOR,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum mvvfunct6 {
    MVV_VAADDU,
    MVV_VAADD,
    MVV_VASUBU,
    MVV_VASUB,
    MVV_VMUL,
    MVV_VMULH,
    MVV_VMULHU,
    MVV_VMULHSU,
    MVV_VDIVU,
    MVV_VDIV,
    MVV_VREMU,
    MVV_VREM,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum mvvmafunct6 {
    MVV_VMACC,
    MVV_VNMSAC,
    MVV_VMADD,
    MVV_VNMSUB,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum mvxfunct6 {
    MVX_VAADDU,
    MVX_VAADD,
    MVX_VASUBU,
    MVX_VASUB,
    MVX_VSLIDE1UP,
    MVX_VSLIDE1DOWN,
    MVX_VMUL,
    MVX_VMULH,
    MVX_VMULHU,
    MVX_VMULHSU,
    MVX_VDIVU,
    MVX_VDIV,
    MVX_VREMU,
    MVX_VREM,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum mvxmafunct6 {
    MVX_VMACC,
    MVX_VNMSAC,
    MVX_VMADD,
    MVX_VNMSUB,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum nifunct6 {
    NI_VNCLIPU,
    NI_VNCLIP,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum nisfunct6 {
    NIS_VNSRL,
    NIS_VNSRA,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum ntl_type {
    NTL_P1,
    NTL_PALL,
    NTL_S1,
    NTL_ALL,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum nvfunct6 {
    NV_VNCLIPU,
    NV_VNCLIP,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum nvsfunct6 {
    NVS_VNSRL,
    NVS_VNSRA,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum nxfunct6 {
    NX_VNCLIPU,
    NX_VNCLIP,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum nxsfunct6 {
    NXS_VNSRL,
    NXS_VNSRA,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum rfvvfunct6 {
    FVV_VFREDOSUM,
    FVV_VFREDUSUM,
    FVV_VFREDMAX,
    FVV_VFREDMIN,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum rfwvvfunct6 {
    FVV_VFWREDOSUM,
    FVV_VFWREDUSUM,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum rivvfunct6 {
    IVV_VWREDSUMU,
    IVV_VWREDSUM,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum rmvvfunct6 {
    MVV_VREDSUM,
    MVV_VREDAND,
    MVV_VREDOR,
    MVV_VREDXOR,
    MVV_VREDMINU,
    MVV_VREDMIN,
    MVV_VREDMAXU,
    MVV_VREDMAX,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum rop {
    ADD,
    SUB,
    SLL,
    SLT,
    SLTU,
    XOR,
    SRL,
    SRA,
    OR,
    AND,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum ropw {
    ADDW,
    SUBW,
    SLLW,
    SRLW,
    SRAW,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum rounding_mode {
    RM_RNE,
    RM_RTZ,
    RM_RDN,
    RM_RUP,
    RM_RMM,
    RM_DYN,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum sop {
    SLLI,
    SRLI,
    SRAI,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum sopw {
    SLLIW,
    SRLIW,
    SRAIW,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum uop {
    LUI,
    AUIPC,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vextfunct6 {
    VEXT2_ZVF2,
    VEXT2_SVF2,
    VEXT4_ZVF4,
    VEXT4_SVF4,
    VEXT8_ZVF8,
    VEXT8_SVF8,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vfnunary0 {
    FNV_CVT_XU_F,
    FNV_CVT_X_F,
    FNV_CVT_F_XU,
    FNV_CVT_F_X,
    FNV_CVT_F_F,
    FNV_CVT_ROD_F_F,
    FNV_CVT_RTZ_XU_F,
    FNV_CVT_RTZ_X_F,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vfunary0 {
    FV_CVT_XU_F,
    FV_CVT_X_F,
    FV_CVT_F_XU,
    FV_CVT_F_X,
    FV_CVT_RTZ_XU_F,
    FV_CVT_RTZ_X_F,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vfunary1 {
    FVV_VSQRT,
    FVV_VRSQRT7,
    FVV_VREC7,
    FVV_VCLASS,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vfwunary0 {
    FWV_CVT_XU_F,
    FWV_CVT_X_F,
    FWV_CVT_F_XU,
    FWV_CVT_F_X,
    FWV_CVT_F_F,
    FWV_CVT_RTZ_XU_F,
    FWV_CVT_RTZ_X_F,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vicmpfunct6 {
    VICMP_VMSEQ,
    VICMP_VMSNE,
    VICMP_VMSLEU,
    VICMP_VMSLE,
    VICMP_VMSGTU,
    VICMP_VMSGT,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vifunct6 {
    VI_VADD,
    VI_VRSUB,
    VI_VAND,
    VI_VOR,
    VI_VXOR,
    VI_VSADDU,
    VI_VSADD,
    VI_VSLL,
    VI_VSRL,
    VI_VSRA,
    VI_VSSRL,
    VI_VSSRA,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vimcfunct6 {
    VIMC_VMADC,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vimfunct6 {
    VIM_VMADC,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vimsfunct6 {
    VIMS_VADC,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum visgfunct6 {
    VI_VSLIDEUP,
    VI_VSLIDEDOWN,
    VI_VRGATHER,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vlewidth {
    VLE8,
    VLE16,
    VLE32,
    VLE64,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vmlsop {
    VLM,
    VSM,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vvcmpfunct6 {
    VVCMP_VMSEQ,
    VVCMP_VMSNE,
    VVCMP_VMSLTU,
    VVCMP_VMSLT,
    VVCMP_VMSLEU,
    VVCMP_VMSLE,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vvfunct6 {
    VV_VADD,
    VV_VSUB,
    VV_VMINU,
    VV_VMIN,
    VV_VMAXU,
    VV_VMAX,
    VV_VAND,
    VV_VOR,
    VV_VXOR,
    VV_VRGATHER,
    VV_VRGATHEREI16,
    VV_VSADDU,
    VV_VSADD,
    VV_VSSUBU,
    VV_VSSUB,
    VV_VSLL,
    VV_VSMUL,
    VV_VSRL,
    VV_VSRA,
    VV_VSSRL,
    VV_VSSRA,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vvmcfunct6 {
    VVMC_VMADC,
    VVMC_VMSBC,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vvmfunct6 {
    VVM_VMADC,
    VVM_VMSBC,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vvmsfunct6 {
    VVMS_VADC,
    VVMS_VSBC,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vxcmpfunct6 {
    VXCMP_VMSEQ,
    VXCMP_VMSNE,
    VXCMP_VMSLTU,
    VXCMP_VMSLT,
    VXCMP_VMSLEU,
    VXCMP_VMSLE,
    VXCMP_VMSGTU,
    VXCMP_VMSGT,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vxfunct6 {
    VX_VADD,
    VX_VSUB,
    VX_VRSUB,
    VX_VMINU,
    VX_VMIN,
    VX_VMAXU,
    VX_VMAX,
    VX_VAND,
    VX_VOR,
    VX_VXOR,
    VX_VSADDU,
    VX_VSADD,
    VX_VSSUBU,
    VX_VSSUB,
    VX_VSLL,
    VX_VSMUL,
    VX_VSRL,
    VX_VSRA,
    VX_VSSRL,
    VX_VSSRA,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vxmcfunct6 {
    VXMC_VMADC,
    VXMC_VMSBC,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vxmfunct6 {
    VXM_VMADC,
    VXM_VMSBC,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vxmsfunct6 {
    VXMS_VADC,
    VXMS_VSBC,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum vxsgfunct6 {
    VX_VSLIDEUP,
    VX_VSLIDEDOWN,
    VX_VRGATHER,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum wmvvfunct6 {
    WMVV_VWMACCU,
    WMVV_VWMACC,
    WMVV_VWMACCSU,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum wmvxfunct6 {
    WMVX_VWMACCU,
    WMVX_VWMACC,
    WMVX_VWMACCUS,
    WMVX_VWMACCSU,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum wrsop {
    WRS_STO,
    WRS_NTO,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum wvfunct6 {
    WV_VADD,
    WV_VSUB,
    WV_VADDU,
    WV_VSUBU,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum wvvfunct6 {
    WVV_VADD,
    WVV_VSUB,
    WVV_VADDU,
    WVV_VSUBU,
    WVV_VWMUL,
    WVV_VWMULU,
    WVV_VWMULSU,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum wvxfunct6 {
    WVX_VADD,
    WVX_VSUB,
    WVX_VADDU,
    WVX_VSUBU,
    WVX_VWMUL,
    WVX_VWMULU,
    WVX_VWMULSU,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum wxfunct6 {
    WX_VADD,
    WX_VSUB,
    WX_VADDU,
    WX_VSUBU,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum zicondop {
    CZERO_EQZ,
    CZERO_NEZ,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum zilx_mode {
    ZILX_UNSCALED,
    ZILX_SCALED,
    ZILX_SCALED_UW,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum zvabd_vabd_func6 {
    VABD,
    VABDU,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum zvabd_vwabda_func6 {
    VWABDA,
    VWABDAU,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum zvk_vaesdf_funct6 {
    ZVK_VAESDF_VV,
    ZVK_VAESDF_VS,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum zvk_vaesdm_funct6 {
    ZVK_VAESDM_VV,
    ZVK_VAESDM_VS,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum zvk_vaesef_funct6 {
    ZVK_VAESEF_VV,
    ZVK_VAESEF_VS,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum zvk_vaesem_funct6 {
    ZVK_VAESEM_VV,
    ZVK_VAESEM_VS,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum zvk_vsha2_funct6 {
    ZVK_VSHA2CH_VV,
    ZVK_VSHA2CL_VV,
}
#[derive(PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub(crate) enum zvk_vsm4r_funct6 {
    ZVK_VSM4R_VV,
    ZVK_VSM4R_VS,
}
#[allow(non_camel_case_types)]
pub(crate) struct mul_op {
    pub(crate) result_part: VectorHalf,
    pub(crate) signed_rs1: Signedness,
    pub(crate) signed_rs2: Signedness,
}
fn parse_args_9ccd51c5(ops: &Operands) -> crate::Result<()> {
    ops.expect_arity(1, 1)?;
    let parser = &mut ops.operand(0);
    parser.expect("ra")?;
    ops.finish(parser, 0)?;

    Ok(())
}
fn parse_args_b4e0fcec(ops: &Operands) -> crate::Result<()> {
    ops.expect_arity(1, 1)?;
    let parser = &mut ops.operand(0);
    parser.expect("t0")?;
    ops.finish(parser, 0)?;

    Ok(())
}
fn parse_args_csr_imm_2a3cbd4b(ops: &Operands) -> crate::Result<(BitVector<12>, BitVector<5>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let csr = csr_name_map(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let imm = parser.expect_unsigned_immediate::<5>()?;
    ops.finish(parser, 1)?;

    Ok((csr, imm))
}
fn parse_args_csr_rs_ca4705cb(ops: &Operands) -> crate::Result<(BitVector<12>, regidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let csr = csr_name_map(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs = reg_name(parser)?;
    ops.finish(parser, 1)?;

    Ok((csr, rs))
}
fn parse_args_imm_179c5911(
    ops: &Operands,
    l: &mut dyn LabelResolverTrait,
) -> crate::Result<BitVector<21>> {
    ops.expect_arity(1, 1)?;
    let parser = &mut ops.operand(0);
    let imm = resolve_label::<21>(parser, l)?;
    ops.finish(parser, 0)?;

    Ok(imm)
}
fn parse_args_imm_59e95439(ops: &Operands) -> crate::Result<(BitVector<12>, BitVector<11>)> {
    ops.expect_arity(1, 1)?;
    let parser = &mut ops.operand(0);
    let tmp = parser.expect_signed_immediate::<12>()?;
    let actual = BitVector::<1>::from_subword(tmp.val);
    let expected = BitVector::<1>::new(0b0);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 2 (bit #0 has to be 0b0, got 0b{:01b})",
            actual.val
        );
    }
    let imm = BitVector::<11>::from_subword(tmp.val >> 1);
    ops.finish(parser, 0)?;

    Ok((tmp, imm))
}
fn parse_args_imm_5e2f2948(ops: &Operands) -> crate::Result<BitVector<5>> {
    ops.expect_arity(1, 1)?;
    let parser = &mut ops.operand(0);
    let imm = parser.expect_unsigned_immediate::<5>()?;
    ops.finish(parser, 0)?;

    Ok(imm)
}
fn parse_args_imm_6441cd0a(ops: &Operands) -> crate::Result<BitVector<6>> {
    ops.expect_arity(0, 1)?;
    let parser = &mut ops.operand(0);
    let imm = parser.optional_unsigned_nonzero::<6>()?;
    ops.finish(parser, 0)?;

    Ok(imm)
}
fn parse_args_imm_d2e75afa(ops: &Operands) -> crate::Result<(BitVector<10>, BitVector<6>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    sp_reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let tmp = parser.expect_signed_immediate::<10>()?;
    let actual = BitVector::<4>::from_subword(tmp.val);
    let expected = BitVector::<4>::new(0b0000);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 16 (bits [3:0] have to be 0b0000, got 0b{:04b})",
            actual.val
        );
    }
    let imm = BitVector::<6>::from_subword(tmp.val >> 4);
    ops.finish(parser, 1)?;

    Ok((tmp, imm))
}
fn parse_args_imm_rs1_2a0df1db(ops: &Operands) -> crate::Result<(BitVector<12>, regidx)> {
    ops.expect_arity(1, 1)?;
    let parser = &mut ops.operand(0);
    let imm = parser.expect_signed_immediate::<12>()?;
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 0)?;

    Ok((imm, rs1))
}
fn parse_args_lpl_39aa76e8(ops: &Operands) -> crate::Result<BitVector<20>> {
    ops.expect_arity(1, 1)?;
    let parser = &mut ops.operand(0);
    let lpl = parser.expect_unsigned_immediate::<20>()?;
    ops.finish(parser, 0)?;

    Ok(lpl)
}
fn parse_args_offset_rs1_9dac983c(ops: &Operands) -> crate::Result<(BitVector<12>, regidx)> {
    ops.expect_arity(1, 1)?;
    let parser = &mut ops.operand(0);
    let offset = parser.expect_unsigned_immediate::<12>()?;
    parser.expect("(")?;
    parser.skip_ws();
    let rs1 = reg_name(parser)?;
    parser.skip_ws();
    parser.expect(")")?;
    ops.finish(parser, 0)?;

    Ok((offset, rs1))
}
fn parse_args_rd_9fb2f24a(ops: &Operands) -> crate::Result<regidx> {
    ops.expect_arity(1, 1)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;

    Ok(rd)
}
fn parse_args_rd_constantidx_76354cec(ops: &Operands) -> crate::Result<(fregidx, BitVector<5>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = freg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let constantidx = parser.expect_unsigned_immediate::<5>()?;
    ops.finish(parser, 1)?;

    Ok((rd, constantidx))
}
fn parse_args_rd_csr_647ebe23(ops: &Operands) -> crate::Result<(regidx, BitVector<12>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let csr = csr_name_map(parser)?;
    ops.finish(parser, 1)?;

    Ok((rd, csr))
}
fn parse_args_rd_csr_imm_c1bb6f53(
    ops: &Operands,
) -> crate::Result<(regidx, BitVector<12>, BitVector<5>)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let csr = csr_name_map(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let imm = parser.expect_unsigned_immediate::<5>()?;
    ops.finish(parser, 2)?;

    Ok((rd, csr, imm))
}
fn parse_args_rd_csr_rs1_7ee88749(
    ops: &Operands,
) -> crate::Result<(regidx, BitVector<12>, regidx)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let csr = csr_name_map(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 2)?;

    Ok((rd, csr, rs1))
}
fn parse_args_rd_imm_4041c621(ops: &Operands) -> crate::Result<(regidx, BitVector<6>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let imm = parser.expect_signed_immediate::<6>()?;
    ops.finish(parser, 1)?;

    Ok((rd, imm))
}
fn parse_args_rd_imm_94ed18b8(
    ops: &Operands,
) -> crate::Result<(fregidx, BitVector<8>, BitVector<6>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = freg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let tmp = parser.expect_unsigned_immediate::<8>()?;
    let actual = BitVector::<2>::from_subword(tmp.val);
    let expected = BitVector::<2>::new(0b00);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 4 (bits [1:0] have to be 0b00, got 0b{:02b})",
            actual.val
        );
    }
    let imm = BitVector::<6>::from_subword(tmp.val >> 2);
    parser.expect("(")?;
    sp_reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rd, tmp, imm))
}
fn parse_args_rd_imm_f1865add(ops: &Operands) -> crate::Result<(regidx, BitVector<20>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let imm = parser.expect_signed_immediate::<20>()?;
    ops.finish(parser, 1)?;

    Ok((rd, imm))
}
fn parse_args_rd_imm_f5736ba9(ops: &Operands) -> crate::Result<(regidx, BitVector<21>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let imm = parser.expect_signed_immediate::<21>()?;
    ops.finish(parser, 1)?;

    Ok((rd, imm))
}
fn parse_args_rd_imm_feb34270(ops: &Operands) -> crate::Result<(regidx, BitVector<5>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let imm = parser.expect_unsigned_immediate::<5>()?;
    ops.finish(parser, 1)?;

    Ok((rd, imm))
}
fn parse_args_rd_imm_rs1_1a92ae4b(
    ops: &Operands,
) -> crate::Result<(regidx, BitVector<12>, regidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let imm = parser.expect_signed_immediate::<12>()?;
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rd, imm, rs1))
}
fn parse_args_rd_imm_rs1_2fa497ac(
    ops: &Operands,
) -> crate::Result<(regidx, BitVector<12>, regidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let imm = parser.optional_signed::<12>()?;
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rd, imm, rs1))
}
fn parse_args_rd_imm_rs1_62c7c026(
    ops: &Operands,
) -> crate::Result<(fregidx, BitVector<12>, regidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = freg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let imm = parser.expect_signed_immediate::<12>()?;
    parser.skip_ws();
    parser.expect("(")?;
    parser.skip_ws();
    let rs1 = reg_name(parser)?;
    parser.skip_ws();
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rd, imm, rs1))
}
fn parse_args_rd_rs1_62820170(ops: &Operands) -> crate::Result<(fregidx, regidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = freg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 1)?;

    Ok((rd, rs1))
}
fn parse_args_rd_rs1_8dddc3aa(ops: &Operands) -> crate::Result<(regidx, fregidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = freg_name(parser)?;
    ops.finish(parser, 1)?;

    Ok((rd, rs1))
}
fn parse_args_rd_rs1_9b94ed10(ops: &Operands) -> crate::Result<(regidx, fregidx)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = freg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    parser.expect("rtz")?;
    ops.finish(parser, 2)?;

    Ok((rd, rs1))
}
fn parse_args_rd_rs1_f6601e89(ops: &Operands) -> crate::Result<(regidx, fregidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = freg_or_reg_name(parser)?;
    ops.finish(parser, 1)?;

    Ok((rd, rs1))
}
fn parse_args_rd_rs1_fddb14ad(ops: &Operands) -> crate::Result<(regidx, regidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rd, rs1))
}
fn parse_args_rd_rs1_ff9c5610(ops: &Operands) -> crate::Result<(regidx, regidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 1)?;

    Ok((rd, rs1))
}
fn parse_args_rd_rs1_imm_b82337d1(
    ops: &Operands,
) -> crate::Result<(regidx, regidx, BitVector<12>)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let imm = parser.expect_signed_immediate::<12>()?;
    ops.finish(parser, 2)?;

    Ok((rd, rs1, imm))
}
fn parse_args_rd_rs1_lmul_sew_ta_ma_vtr_dd3a8765(
    ops: &Operands,
) -> crate::Result<(
    regidx,
    regidx,
    BitVector<3>,
    BitVector<3>,
    BitVector<1>,
    BitVector<1>,
    BitVector<3>,
)> {
    ops.expect_arity(3, 6)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 1)?;
    let tmp = vtype_assembly(ops, 2)?;
    let val = (tmp >> 0) & ((1 << 3) - 1);
    let lmul = BitVector::<3>::new(val);
    let val = (tmp >> 3) & ((1 << 3) - 1);
    let sew = BitVector::<3>::new(val);
    let val = (tmp >> 6) & ((1 << 1) - 1);
    let ta = BitVector::<1>::new(val);
    let val = (tmp >> 7) & ((1 << 1) - 1);
    let ma = BitVector::<1>::new(val);
    let val = (tmp >> 8) & ((1 << 3) - 1);
    let vtr = BitVector::<3>::new(val);

    Ok((rd, rs1, lmul, sew, ta, ma, vtr))
}
fn parse_args_rd_rs1_rm_04351705(
    ops: &Operands,
) -> crate::Result<(fregidx, fregidx, rounding_mode)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rd = freg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = freg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rm = frm_mnemonic(parser)?;
    ops.finish(parser, 2)?;

    Ok((rd, rs1, rm))
}
fn parse_args_rd_rs1_rm_460a05c2(
    ops: &Operands,
) -> crate::Result<(regidx, fregidx, rounding_mode)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = freg_or_reg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rm = frm_mnemonic(parser)?;
    ops.finish(parser, 2)?;

    Ok((rd, rs1, rm))
}
fn parse_args_rd_rs1_rm_873dbf7f(
    ops: &Operands,
) -> crate::Result<(fregidx, fregidx, rounding_mode)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rd = freg_or_reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = freg_or_reg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rm = frm_mnemonic(parser)?;
    ops.finish(parser, 2)?;

    Ok((rd, rs1, rm))
}
fn parse_args_rd_rs1_rm_ab5797c2(
    ops: &Operands,
) -> crate::Result<(fregidx, regidx, rounding_mode)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rd = freg_or_reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rm = frm_mnemonic(parser)?;
    ops.finish(parser, 2)?;

    Ok((rd, rs1, rm))
}
fn parse_args_rd_rs1_rnum_167fe012(
    ops: &Operands,
) -> crate::Result<(regidx, regidx, BitVector<4>)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rnum = parser.expect_unsigned_immediate::<4>()?;
    ops.finish(parser, 2)?;

    Ok((rd, rs1, rnum))
}
fn parse_args_rd_rs1_rs2_13fdb4bc(ops: &Operands) -> crate::Result<(fregidx, regidx, regidx)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rd = freg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rs2 = reg_name(parser)?;
    ops.finish(parser, 2)?;

    Ok((rd, rs1, rs2))
}
fn parse_args_rd_rs1_rs2_1b897ed2(ops: &Operands) -> crate::Result<(regidx, fregidx, fregidx)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = freg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rs2 = freg_name(parser)?;
    ops.finish(parser, 2)?;

    Ok((rd, rs1, rs2))
}
fn parse_args_rd_rs1_rs2_31ec5b6a(ops: &Operands) -> crate::Result<(regidx, fregidx, fregidx)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = freg_or_reg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rs2 = freg_or_reg_name(parser)?;
    ops.finish(parser, 2)?;

    Ok((rd, rs1, rs2))
}
fn parse_args_rd_rs1_rs2_3dca2593(ops: &Operands) -> crate::Result<(fregidx, fregidx, fregidx)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rd = freg_or_reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = freg_or_reg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rs2 = freg_or_reg_name(parser)?;
    ops.finish(parser, 2)?;

    Ok((rd, rs1, rs2))
}
fn parse_args_rd_rs1_rs2_7f7b6684(ops: &Operands) -> crate::Result<(fregidx, fregidx, fregidx)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rd = freg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = freg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rs2 = freg_name(parser)?;
    ops.finish(parser, 2)?;

    Ok((rd, rs1, rs2))
}
fn parse_args_rd_rs1_rs2_88c62652(ops: &Operands) -> crate::Result<(regidx, regidx, regidx)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rs2 = reg_name(parser)?;
    ops.finish(parser, 2)?;

    Ok((rd, rs1, rs2))
}
fn parse_args_rd_rs1_rs2_bs_393be7a4(
    ops: &Operands,
) -> crate::Result<(regidx, regidx, regidx, BitVector<2>)> {
    ops.expect_arity(4, 4)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rs2 = reg_name(parser)?;
    ops.finish(parser, 2)?;
    let parser = &mut ops.operand(3);
    let bs = parser.expect_unsigned_immediate::<2>()?;
    ops.finish(parser, 3)?;

    Ok((rd, rs1, rs2, bs))
}
fn parse_args_rd_rs1_rs2_rm_fd978100(
    ops: &Operands,
) -> crate::Result<(fregidx, fregidx, fregidx, rounding_mode)> {
    ops.expect_arity(4, 4)?;
    let parser = &mut ops.operand(0);
    let rd = freg_or_reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = freg_or_reg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rs2 = freg_or_reg_name(parser)?;
    ops.finish(parser, 2)?;
    let parser = &mut ops.operand(3);
    let rm = frm_mnemonic(parser)?;
    ops.finish(parser, 3)?;

    Ok((rd, rs1, rs2, rm))
}
fn parse_args_rd_rs1_rs2_rs3_rm_6801910b(
    ops: &Operands,
) -> crate::Result<(fregidx, fregidx, fregidx, fregidx, rounding_mode)> {
    ops.expect_arity(5, 5)?;
    let parser = &mut ops.operand(0);
    let rd = freg_or_reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = freg_or_reg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rs2 = freg_or_reg_name(parser)?;
    ops.finish(parser, 2)?;
    let parser = &mut ops.operand(3);
    let rs3 = freg_or_reg_name(parser)?;
    ops.finish(parser, 3)?;
    let parser = &mut ops.operand(4);
    let rm = frm_mnemonic(parser)?;
    ops.finish(parser, 4)?;

    Ok((rd, rs1, rs2, rs3, rm))
}
fn parse_args_rd_rs1_shamt_5cdaab8a(
    ops: &Operands,
) -> crate::Result<(regidx, regidx, BitVector<6>)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let shamt = parser.expect_unsigned_immediate::<6>()?;
    ops.finish(parser, 2)?;

    Ok((rd, rs1, shamt))
}
fn parse_args_rd_rs1_shamt_d8dbb5ae(
    ops: &Operands,
) -> crate::Result<(regidx, regidx, BitVector<5>)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let shamt = parser.expect_unsigned_immediate::<5>()?;
    ops.finish(parser, 2)?;

    Ok((rd, rs1, shamt))
}
fn parse_args_rd_rs2_4bd0bc26(ops: &Operands) -> crate::Result<(regidx, regidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs2 = reg_name(parser)?;
    ops.finish(parser, 1)?;

    Ok((rd, rs2))
}
fn parse_args_rd_rs2_rs1_18608b5d(ops: &Operands) -> crate::Result<(regidx, regidx, regidx)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    parser.expect("(")?;
    let rs2 = reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 2)?;

    Ok((rd, rs2, rs1))
}
fn parse_args_rd_rs2_rs1_550c2a97(ops: &Operands) -> crate::Result<(regidx, regidx, regidx)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs2 = reg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    parser.expect("(")?;
    parser.skip_ws();
    let rs1 = reg_name(parser)?;
    parser.skip_ws();
    parser.expect(")")?;
    ops.finish(parser, 2)?;

    Ok((rd, rs2, rs1))
}
fn parse_args_rd_rs2_rs1_80e21641(ops: &Operands) -> crate::Result<(regidx, regidx, regidx)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs2 = reg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 2)?;

    Ok((rd, rs2, rs1))
}
fn parse_args_rd_rs_28f85f54(ops: &Operands) -> crate::Result<(fregidx, fregidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = freg_or_reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs = freg_or_reg_name(parser)?;
    ops.finish(parser, 1)?;

    Ok((rd, rs))
}
fn parse_args_rd_rs_454bf386(ops: &Operands) -> crate::Result<(regidx, regidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs = reg_name(parser)?;
    ops.finish(parser, 1)?;

    Ok((rd, rs))
}
fn parse_args_rd_uimm_159841dc(
    ops: &Operands,
) -> crate::Result<(regidx, BitVector<8>, BitVector<6>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let tmp = parser.expect_unsigned_immediate::<8>()?;
    let actual = BitVector::<2>::from_subword(tmp.val);
    let expected = BitVector::<2>::new(0b00);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 4 (bits [1:0] have to be 0b00, got 0b{:02b})",
            actual.val
        );
    }
    let uimm = BitVector::<6>::from_subword(tmp.val >> 2);
    parser.expect("(")?;
    sp_reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rd, tmp, uimm))
}
fn parse_args_rd_uimm_6d61b3d5(
    ops: &Operands,
) -> crate::Result<(fregidx, BitVector<9>, BitVector<6>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = freg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let tmp = parser.expect_unsigned_immediate::<9>()?;
    let actual = BitVector::<3>::from_subword(tmp.val);
    let expected = BitVector::<3>::new(0b000);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 8 (bits [2:0] have to be 0b000, got 0b{:03b})",
            actual.val
        );
    }
    let uimm = BitVector::<6>::from_subword(tmp.val >> 3);
    parser.expect("(")?;
    sp_reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rd, tmp, uimm))
}
fn parse_args_rd_uimm_ea350e95(
    ops: &Operands,
) -> crate::Result<(regidx, BitVector<9>, BitVector<6>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let tmp = parser.expect_unsigned_immediate::<9>()?;
    let actual = BitVector::<3>::from_subword(tmp.val);
    let expected = BitVector::<3>::new(0b000);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 8 (bits [2:0] have to be 0b000, got 0b{:03b})",
            actual.val
        );
    }
    let uimm = BitVector::<6>::from_subword(tmp.val >> 3);
    parser.expect("(")?;
    sp_reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rd, tmp, uimm))
}
fn parse_args_rd_uimm_lmul_sew_ta_ma_vtr_2608e565(
    ops: &Operands,
) -> crate::Result<(
    regidx,
    BitVector<5>,
    BitVector<3>,
    BitVector<3>,
    BitVector<1>,
    BitVector<1>,
    BitVector<3>,
)> {
    ops.expect_arity(3, 6)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let uimm = parser.expect_unsigned_immediate::<5>()?;
    ops.finish(parser, 1)?;
    let tmp = vtype_assembly(ops, 2)?;
    let val = (tmp >> 0) & ((1 << 3) - 1);
    let lmul = BitVector::<3>::new(val);
    let val = (tmp >> 3) & ((1 << 3) - 1);
    let sew = BitVector::<3>::new(val);
    let val = (tmp >> 6) & ((1 << 1) - 1);
    let ta = BitVector::<1>::new(val);
    let val = (tmp >> 7) & ((1 << 1) - 1);
    let ma = BitVector::<1>::new(val);
    let val = (tmp >> 8) & ((1 << 3) - 1);
    let vtr = BitVector::<3>::new(val);

    Ok((rd, uimm, lmul, sew, ta, ma, vtr))
}
fn parse_args_rd_vs2_167fe28a(ops: &Operands) -> crate::Result<(regidx, vregidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;

    Ok((rd, vs2))
}
fn parse_args_rd_vs2_edc89752(ops: &Operands) -> crate::Result<(fregidx, vregidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rd = freg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;

    Ok((rd, vs2))
}
fn parse_args_rd_vs2_vm_ad162a6e(ops: &Operands) -> crate::Result<(regidx, vregidx, BitVector<1>)> {
    ops.expect_arity(2, 3)?;
    let parser = &mut ops.operand(0);
    let rd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 2)?;

    Ok((rd, vs2, vm))
}
fn parse_args_rdc_nzimm_270d7832(
    ops: &Operands,
) -> crate::Result<(cregidx, BitVector<10>, BitVector<8>)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rdc = creg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    sp_reg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let tmp = parser.expect_unsigned_immediate::<10>()?;
    let actual = BitVector::<2>::from_subword(tmp.val);
    let expected = BitVector::<2>::new(0b00);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 4 (bits [1:0] have to be 0b00, got 0b{:02b})",
            actual.val
        );
    }
    let nzimm = BitVector::<8>::from_subword(tmp.val >> 2);
    ops.finish(parser, 2)?;

    Ok((rdc, tmp, nzimm))
}
fn parse_args_rdc_uimm_rsc1_8a0effe7(
    ops: &Operands,
) -> crate::Result<(cregidx, BitVector<2>, cregidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rdc = creg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let uimm = parser.expect_unsigned_immediate::<2>()?;
    parser.skip_ws();
    parser.expect("(")?;
    parser.skip_ws();
    let rsc1 = creg_name(parser)?;
    parser.skip_ws();
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rdc, uimm, rsc1))
}
fn parse_args_rdc_uimm_rsc_6de86051(
    ops: &Operands,
) -> crate::Result<(cfregidx, BitVector<7>, BitVector<5>, cregidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rdc = cfreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let tmp = parser.expect_unsigned_immediate::<7>()?;
    let actual = BitVector::<2>::from_subword(tmp.val);
    let expected = BitVector::<2>::new(0b00);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 4 (bits [1:0] have to be 0b00, got 0b{:02b})",
            actual.val
        );
    }
    let uimm = BitVector::<5>::from_subword(tmp.val >> 2);
    parser.expect("(")?;
    let rsc = creg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rdc, tmp, uimm, rsc))
}
fn parse_args_rdc_uimm_rsc_c5e5614c(
    ops: &Operands,
) -> crate::Result<(cfregidx, BitVector<8>, BitVector<5>, cregidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rdc = cfreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let tmp = parser.expect_unsigned_immediate::<8>()?;
    let actual = BitVector::<3>::from_subword(tmp.val);
    let expected = BitVector::<3>::new(0b000);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 8 (bits [2:0] have to be 0b000, got 0b{:03b})",
            actual.val
        );
    }
    let uimm = BitVector::<5>::from_subword(tmp.val >> 3);
    parser.expect("(")?;
    let rsc = creg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rdc, tmp, uimm, rsc))
}
fn parse_args_rdc_uimm_rsc_d892ac00(
    ops: &Operands,
) -> crate::Result<(cregidx, BitVector<8>, BitVector<5>, cregidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rdc = creg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let tmp = parser.expect_unsigned_immediate::<8>()?;
    let actual = BitVector::<3>::from_subword(tmp.val);
    let expected = BitVector::<3>::new(0b000);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 8 (bits [2:0] have to be 0b000, got 0b{:03b})",
            actual.val
        );
    }
    let uimm = BitVector::<5>::from_subword(tmp.val >> 3);
    parser.expect("(")?;
    let rsc = creg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rdc, tmp, uimm, rsc))
}
fn parse_args_rdc_uimm_rsc_e917449b(
    ops: &Operands,
) -> crate::Result<(cregidx, BitVector<7>, BitVector<5>, cregidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rdc = creg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let tmp = parser.expect_unsigned_immediate::<7>()?;
    let actual = BitVector::<2>::from_subword(tmp.val);
    let expected = BitVector::<2>::new(0b00);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 4 (bits [1:0] have to be 0b00, got 0b{:02b})",
            actual.val
        );
    }
    let uimm = BitVector::<5>::from_subword(tmp.val >> 2);
    parser.expect("(")?;
    let rsc = creg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rdc, tmp, uimm, rsc))
}
fn parse_args_rs1_7d01eaad(ops: &Operands) -> crate::Result<regidx> {
    ops.expect_arity(1, 1)?;
    let parser = &mut ops.operand(0);
    parser.expect("(")?;
    parser.skip_ws();
    let rs1 = reg_name(parser)?;
    parser.skip_ws();
    parser.expect(")")?;
    ops.finish(parser, 0)?;

    Ok(rs1)
}
fn parse_args_rs1_b947023a(ops: &Operands) -> crate::Result<regidx> {
    ops.expect_arity(1, 1)?;
    let parser = &mut ops.operand(0);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 0)?;

    Ok(rs1)
}
fn parse_args_rs1_cimm_imm_22290eaf(
    ops: &Operands,
) -> crate::Result<(regidx, BitVector<5>, BitVector<13>)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let cimm = parser.expect_unsigned_immediate::<5>()?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let imm = parser.expect_signed_immediate::<13>()?;
    ops.finish(parser, 2)?;

    Ok((rs1, cimm, imm))
}
fn parse_args_rs1_imm_7983b417(
    ops: &Operands,
    l: &mut dyn LabelResolverTrait,
) -> crate::Result<(regidx, BitVector<13>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let imm = resolve_label::<13>(parser, l)?;
    ops.finish(parser, 1)?;

    Ok((rs1, imm))
}
fn parse_args_rs1_imm_ac969f51(ops: &Operands) -> crate::Result<(regidx, BitVector<13>)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    parser.expect("-1")?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let imm = parser.expect_signed_immediate::<13>()?;
    ops.finish(parser, 2)?;

    Ok((rs1, imm))
}
fn parse_args_rs1_rs2_809d123e(ops: &Operands) -> crate::Result<(regidx, regidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs2 = reg_name(parser)?;
    ops.finish(parser, 1)?;

    Ok((rs1, rs2))
}
fn parse_args_rs1_rs2_imm_58e72b8f(
    ops: &Operands,
    l: &mut dyn LabelResolverTrait,
) -> crate::Result<(regidx, regidx, BitVector<13>)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs2 = reg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let imm = resolve_label::<13>(parser, l)?;
    ops.finish(parser, 2)?;

    Ok((rs1, rs2, imm))
}
fn parse_args_rs1_rs2_imm_8a2a3257(
    ops: &Operands,
) -> crate::Result<(regidx, regidx, BitVector<13>)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs2 = reg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let imm = parser.expect_signed_immediate::<13>()?;
    ops.finish(parser, 2)?;

    Ok((rs1, rs2, imm))
}
fn parse_args_rs2_6c57874a(ops: &Operands) -> crate::Result<regidx> {
    ops.expect_arity(1, 1)?;
    let parser = &mut ops.operand(0);
    let rs2 = reg_name(parser)?;
    ops.finish(parser, 0)?;

    Ok(rs2)
}
fn parse_args_rs2_imm_rs1_a59f9d04(
    ops: &Operands,
) -> crate::Result<(fregidx, BitVector<12>, regidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rs2 = freg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let imm = parser.expect_signed_immediate::<12>()?;
    parser.skip_ws();
    parser.expect("(")?;
    parser.skip_ws();
    let rs1 = reg_name(parser)?;
    parser.skip_ws();
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rs2, imm, rs1))
}
fn parse_args_rs2_imm_rs1_d4ff4e0c(
    ops: &Operands,
) -> crate::Result<(regidx, BitVector<12>, regidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rs2 = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let imm = parser.expect_signed_immediate::<12>()?;
    parser.skip_ws();
    parser.expect("(")?;
    parser.skip_ws();
    let rs1 = reg_name(parser)?;
    parser.skip_ws();
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rs2, imm, rs1))
}
fn parse_args_rs2_rs1_bd142751(ops: &Operands) -> crate::Result<(regidx, regidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rs2 = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rs2, rs1))
}
fn parse_args_rs2_uimm_148948d9(
    ops: &Operands,
) -> crate::Result<(regidx, BitVector<9>, BitVector<6>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rs2 = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let tmp = parser.expect_unsigned_immediate::<9>()?;
    let actual = BitVector::<3>::from_subword(tmp.val);
    let expected = BitVector::<3>::new(0b000);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 8 (bits [2:0] have to be 0b000, got 0b{:03b})",
            actual.val
        );
    }
    let uimm = BitVector::<6>::from_subword(tmp.val >> 3);
    parser.expect("(")?;
    sp_reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rs2, tmp, uimm))
}
fn parse_args_rs2_uimm_18a07c6b(
    ops: &Operands,
) -> crate::Result<(fregidx, BitVector<9>, BitVector<6>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rs2 = freg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let tmp = parser.expect_unsigned_immediate::<9>()?;
    let actual = BitVector::<3>::from_subword(tmp.val);
    let expected = BitVector::<3>::new(0b000);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 8 (bits [2:0] have to be 0b000, got 0b{:03b})",
            actual.val
        );
    }
    let uimm = BitVector::<6>::from_subword(tmp.val >> 3);
    parser.expect("(")?;
    sp_reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rs2, tmp, uimm))
}
fn parse_args_rs2_uimm_3f50f7cc(
    ops: &Operands,
) -> crate::Result<(regidx, BitVector<8>, BitVector<6>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rs2 = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let tmp = parser.expect_unsigned_immediate::<8>()?;
    let actual = BitVector::<2>::from_subword(tmp.val);
    let expected = BitVector::<2>::new(0b00);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 4 (bits [1:0] have to be 0b00, got 0b{:02b})",
            actual.val
        );
    }
    let uimm = BitVector::<6>::from_subword(tmp.val >> 2);
    parser.expect("(")?;
    sp_reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rs2, tmp, uimm))
}
fn parse_args_rs2_uimm_d780b104(
    ops: &Operands,
) -> crate::Result<(fregidx, BitVector<8>, BitVector<6>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rs2 = freg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let tmp = parser.expect_unsigned_immediate::<8>()?;
    let actual = BitVector::<2>::from_subword(tmp.val);
    let expected = BitVector::<2>::new(0b00);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 4 (bits [1:0] have to be 0b00, got 0b{:02b})",
            actual.val
        );
    }
    let uimm = BitVector::<6>::from_subword(tmp.val >> 2);
    parser.expect("(")?;
    sp_reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rs2, tmp, uimm))
}
fn parse_args_rs_003b9e24(ops: &Operands) -> crate::Result<regidx> {
    ops.expect_arity(1, 1)?;
    let parser = &mut ops.operand(0);
    let rs = reg_name(parser)?;
    ops.finish(parser, 0)?;

    Ok(rs)
}
fn parse_args_rs_imm_514af215(
    ops: &Operands,
) -> crate::Result<(cregidx, BitVector<9>, BitVector<8>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rs = creg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let tmp = parser.expect_signed_immediate::<9>()?;
    let actual = BitVector::<1>::from_subword(tmp.val);
    let expected = BitVector::<1>::new(0b0);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 2 (bit #0 has to be 0b0, got 0b{:01b})",
            actual.val
        );
    }
    let imm = BitVector::<8>::from_subword(tmp.val >> 1);
    ops.finish(parser, 1)?;

    Ok((rs, tmp, imm))
}
fn parse_args_rsc2_uimm_rsc1_0dcb2789(
    ops: &Operands,
) -> crate::Result<(cfregidx, BitVector<7>, BitVector<5>, cregidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rsc2 = cfreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let tmp = parser.expect_unsigned_immediate::<7>()?;
    let actual = BitVector::<2>::from_subword(tmp.val);
    let expected = BitVector::<2>::new(0b00);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 4 (bits [1:0] have to be 0b00, got 0b{:02b})",
            actual.val
        );
    }
    let uimm = BitVector::<5>::from_subword(tmp.val >> 2);
    parser.expect("(")?;
    let rsc1 = creg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rsc2, tmp, uimm, rsc1))
}
fn parse_args_rsc2_uimm_rsc1_472b8c3d(
    ops: &Operands,
) -> crate::Result<(cregidx, BitVector<2>, cregidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rsc2 = creg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let uimm = parser.expect_unsigned_immediate::<2>()?;
    parser.skip_ws();
    parser.expect("(")?;
    parser.skip_ws();
    let rsc1 = creg_name(parser)?;
    parser.skip_ws();
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rsc2, uimm, rsc1))
}
fn parse_args_rsc2_uimm_rsc1_4f2b4805(
    ops: &Operands,
) -> crate::Result<(cregidx, BitVector<7>, BitVector<5>, cregidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rsc2 = creg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let tmp = parser.expect_unsigned_immediate::<7>()?;
    let actual = BitVector::<2>::from_subword(tmp.val);
    let expected = BitVector::<2>::new(0b00);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 4 (bits [1:0] have to be 0b00, got 0b{:02b})",
            actual.val
        );
    }
    let uimm = BitVector::<5>::from_subword(tmp.val >> 2);
    parser.expect("(")?;
    let rsc1 = creg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rsc2, tmp, uimm, rsc1))
}
fn parse_args_rsc2_uimm_rsc1_5375274a(
    ops: &Operands,
) -> crate::Result<(cregidx, BitVector<8>, BitVector<5>, cregidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rsc2 = creg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let tmp = parser.expect_unsigned_immediate::<8>()?;
    let actual = BitVector::<3>::from_subword(tmp.val);
    let expected = BitVector::<3>::new(0b000);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 8 (bits [2:0] have to be 0b000, got 0b{:03b})",
            actual.val
        );
    }
    let uimm = BitVector::<5>::from_subword(tmp.val >> 3);
    parser.expect("(")?;
    let rsc1 = creg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rsc2, tmp, uimm, rsc1))
}
fn parse_args_rsc2_uimm_rsc1_e23012ac(
    ops: &Operands,
) -> crate::Result<(cfregidx, BitVector<8>, BitVector<5>, cregidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rsc2 = cfreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let tmp = parser.expect_unsigned_immediate::<8>()?;
    let actual = BitVector::<3>::from_subword(tmp.val);
    let expected = BitVector::<3>::new(0b000);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 8 (bits [2:0] have to be 0b000, got 0b{:03b})",
            actual.val
        );
    }
    let uimm = BitVector::<5>::from_subword(tmp.val >> 3);
    parser.expect("(")?;
    let rsc1 = creg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((rsc2, tmp, uimm, rsc1))
}
fn parse_args_rsd_imm_4b36452d(ops: &Operands) -> crate::Result<(cregidx, BitVector<6>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rsd = creg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let imm = parser.expect_signed_immediate::<6>()?;
    ops.finish(parser, 1)?;

    Ok((rsd, imm))
}
fn parse_args_rsd_imm_627e2bb3(ops: &Operands) -> crate::Result<(regidx, BitVector<6>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rsd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let imm = parser.expect_signed_immediate::<6>()?;
    ops.finish(parser, 1)?;

    Ok((rsd, imm))
}
fn parse_args_rsd_rs2_a1d201bc(ops: &Operands) -> crate::Result<(cregidx, cregidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rsd = creg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs2 = creg_name(parser)?;
    ops.finish(parser, 1)?;

    Ok((rsd, rs2))
}
fn parse_args_rsd_rs2_df264c16(ops: &Operands) -> crate::Result<(regidx, regidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rsd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs2 = reg_name(parser)?;
    ops.finish(parser, 1)?;

    Ok((rsd, rs2))
}
fn parse_args_rsd_shamt_7c81b612(ops: &Operands) -> crate::Result<(regidx, BitVector<6>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rsd = reg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let shamt = parser.expect_unsigned_immediate::<6>()?;
    ops.finish(parser, 1)?;

    Ok((rsd, shamt))
}
fn parse_args_rsd_shamt_ad7847e8(ops: &Operands) -> crate::Result<(cregidx, BitVector<6>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rsd = creg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let shamt = parser.expect_unsigned_immediate::<6>()?;
    ops.finish(parser, 1)?;

    Ok((rsd, shamt))
}
fn parse_args_rsdc_68ca3880(ops: &Operands) -> crate::Result<cregidx> {
    ops.expect_arity(1, 1)?;
    let parser = &mut ops.operand(0);
    let rsdc = creg_name(parser)?;
    ops.finish(parser, 0)?;

    Ok(rsdc)
}
fn parse_args_rsdc_rsc2_16bd8b2c(ops: &Operands) -> crate::Result<(cregidx, cregidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let rsdc = creg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rsc2 = creg_name(parser)?;
    ops.finish(parser, 1)?;

    Ok((rsdc, rsc2))
}
fn parse_args_s_3e42dba2(ops: &Operands) -> crate::Result<BitVector<16>> {
    ops.expect_arity(1, 1)?;
    let parser = &mut ops.operand(0);
    let s = parser.expect_unsigned_immediate::<16>()?;
    ops.finish(parser, 0)?;

    Ok(s)
}
fn parse_args_s_d84847c2(ops: &Operands) -> crate::Result<BitVector<32>> {
    ops.expect_arity(1, 1)?;
    let parser = &mut ops.operand(0);
    let s = parser.expect_unsigned_immediate::<32>()?;
    ops.finish(parser, 0)?;

    Ok(s)
}
fn parse_args_vd_56359f42(ops: &Operands) -> crate::Result<vregidx> {
    ops.expect_arity(1, 1)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;

    Ok(vd)
}
fn parse_args_vd_or_vs3_rs1_93fb9abf(ops: &Operands) -> crate::Result<(vregidx, regidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let vd_or_vs3 = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((vd_or_vs3, rs1))
}
fn parse_args_vd_rs1_1a5b72a0(ops: &Operands) -> crate::Result<(vregidx, regidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 1)?;

    Ok((vd, rs1))
}
fn parse_args_vd_rs1_c602540d(ops: &Operands) -> crate::Result<(vregidx, regidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((vd, rs1))
}
fn parse_args_vd_rs1_f67a9932(ops: &Operands) -> crate::Result<(vregidx, fregidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = freg_name(parser)?;
    ops.finish(parser, 1)?;

    Ok((vd, rs1))
}
fn parse_args_vd_rs1_rs2_vm_f0955b17(
    ops: &Operands,
) -> crate::Result<(vregidx, regidx, regidx, BitVector<1>)> {
    ops.expect_arity(3, 4)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rs2 = reg_name(parser)?;
    ops.finish(parser, 2)?;
    let parser = &mut ops.operand(3);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 3)?;

    Ok((vd, rs1, rs2, vm))
}
fn parse_args_vd_rs1_vm_02edbbbd(ops: &Operands) -> crate::Result<(vregidx, regidx, BitVector<1>)> {
    ops.expect_arity(2, 3)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 2)?;

    Ok((vd, rs1, vm))
}
fn parse_args_vd_rs1_vs2_vm_0556a0fc(
    ops: &Operands,
) -> crate::Result<(vregidx, regidx, vregidx, BitVector<1>)> {
    ops.expect_arity(3, 4)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 2)?;
    let parser = &mut ops.operand(3);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 3)?;

    Ok((vd, rs1, vs2, vm))
}
fn parse_args_vd_rs1_vs2_vm_06827ae0(
    ops: &Operands,
) -> crate::Result<(vregidx, fregidx, vregidx, BitVector<1>)> {
    ops.expect_arity(3, 4)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let rs1 = freg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 2)?;
    let parser = &mut ops.operand(3);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 3)?;

    Ok((vd, rs1, vs2, vm))
}
fn parse_args_vd_rs1_vs2_vm_e0d29b31(
    ops: &Operands,
) -> crate::Result<(vregidx, regidx, vregidx, BitVector<1>)> {
    ops.expect_arity(3, 4)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 2)?;
    let parser = &mut ops.operand(3);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 3)?;

    Ok((vd, rs1, vs2, vm))
}
fn parse_args_vd_simm_aab95d63(ops: &Operands) -> crate::Result<(vregidx, BitVector<5>)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let simm = parser.expect_signed_immediate::<5>()?;
    ops.finish(parser, 1)?;

    Ok((vd, simm))
}
fn parse_args_vd_vm_a3439c10(ops: &Operands) -> crate::Result<(vregidx, BitVector<1>)> {
    ops.expect_arity(1, 2)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 1)?;

    Ok((vd, vm))
}
fn parse_args_vd_vs1_ffcc8baa(ops: &Operands) -> crate::Result<(vregidx, vregidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs1 = vreg_name(parser)?;
    ops.finish(parser, 1)?;

    Ok((vd, vs1))
}
fn parse_args_vd_vs1_vs2_vm_443799a4(
    ops: &Operands,
) -> crate::Result<(vregidx, fregidx, vregidx, BitVector<1>)> {
    ops.expect_arity(2, 3)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs1 = freg_name(parser)?;
    parser.skip_ws();
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 2)?;

    Ok((vd, vs1, vs2, vm))
}
fn parse_args_vd_vs1_vs2_vm_44f2c958(
    ops: &Operands,
) -> crate::Result<(vregidx, vregidx, vregidx, BitVector<1>)> {
    ops.expect_arity(3, 4)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs1 = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 2)?;
    let parser = &mut ops.operand(3);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 3)?;

    Ok((vd, vs1, vs2, vm))
}
fn parse_args_vd_vs1_vs2_vm_aa420144(
    ops: &Operands,
) -> crate::Result<(vregidx, vregidx, vregidx, BitVector<1>)> {
    ops.expect_arity(2, 3)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs1 = vreg_name(parser)?;
    parser.skip_ws();
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 2)?;

    Ok((vd, vs1, vs2, vm))
}
fn parse_args_vd_vs2_1134c07a(ops: &Operands) -> crate::Result<(vregidx, vregidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;

    Ok((vd, vs2))
}
fn parse_args_vd_vs2_rnd_bc252946(
    ops: &Operands,
) -> crate::Result<(vregidx, vregidx, BitVector<5>)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rnd = parser.expect_unsigned_immediate::<5>()?;
    ops.finish(parser, 2)?;

    Ok((vd, vs2, rnd))
}
fn parse_args_vd_vs2_rs1_511beae2(ops: &Operands) -> crate::Result<(vregidx, vregidx, regidx)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 2)?;

    Ok((vd, vs2, rs1))
}
fn parse_args_vd_vs2_rs1_81f42c2e(ops: &Operands) -> crate::Result<(vregidx, vregidx, regidx)> {
    ops.expect_arity(4, 4)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 2)?;
    let parser = &mut ops.operand(3);
    parser.expect("v0")?;
    ops.finish(parser, 3)?;

    Ok((vd, vs2, rs1))
}
fn parse_args_vd_vs2_rs1_bebf651e(ops: &Operands) -> crate::Result<(vregidx, vregidx, fregidx)> {
    ops.expect_arity(4, 4)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rs1 = freg_name(parser)?;
    ops.finish(parser, 2)?;
    let parser = &mut ops.operand(3);
    parser.expect("v0")?;
    ops.finish(parser, 3)?;

    Ok((vd, vs2, rs1))
}
fn parse_args_vd_vs2_rs1_vm_581d5f92(
    ops: &Operands,
) -> crate::Result<(vregidx, vregidx, fregidx, BitVector<1>)> {
    ops.expect_arity(3, 4)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rs1 = freg_name(parser)?;
    ops.finish(parser, 2)?;
    let parser = &mut ops.operand(3);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 3)?;

    Ok((vd, vs2, rs1, vm))
}
fn parse_args_vd_vs2_rs1_vm_eaf14cea(
    ops: &Operands,
) -> crate::Result<(vregidx, vregidx, regidx, BitVector<1>)> {
    ops.expect_arity(3, 4)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rs1 = reg_name(parser)?;
    ops.finish(parser, 2)?;
    let parser = &mut ops.operand(3);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 3)?;

    Ok((vd, vs2, rs1, vm))
}
fn parse_args_vd_vs2_simm_b3ae7323(
    ops: &Operands,
) -> crate::Result<(vregidx, vregidx, BitVector<5>)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let simm = parser.expect_signed_immediate::<5>()?;
    ops.finish(parser, 2)?;

    Ok((vd, vs2, simm))
}
fn parse_args_vd_vs2_simm_e52cb8ab(
    ops: &Operands,
) -> crate::Result<(vregidx, vregidx, BitVector<5>)> {
    ops.expect_arity(4, 4)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let simm = parser.expect_signed_immediate::<5>()?;
    ops.finish(parser, 2)?;
    let parser = &mut ops.operand(3);
    parser.expect("v0")?;
    ops.finish(parser, 3)?;

    Ok((vd, vs2, simm))
}
fn parse_args_vd_vs2_simm_vm_1a46dc62(
    ops: &Operands,
) -> crate::Result<(vregidx, vregidx, BitVector<5>, BitVector<1>)> {
    ops.expect_arity(3, 4)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let simm = parser.simm5_plus_1()?;
    ops.finish(parser, 2)?;
    let parser = &mut ops.operand(3);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 3)?;

    Ok((vd, vs2, simm, vm))
}
fn parse_args_vd_vs2_simm_vm_bd369ddf(
    ops: &Operands,
) -> crate::Result<(vregidx, vregidx, BitVector<5>, BitVector<1>)> {
    ops.expect_arity(3, 4)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let simm = parser.expect_signed_immediate::<5>()?;
    ops.finish(parser, 2)?;
    let parser = &mut ops.operand(3);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 3)?;

    Ok((vd, vs2, simm, vm))
}
fn parse_args_vd_vs2_uimm_a8276868(
    ops: &Operands,
) -> crate::Result<(vregidx, vregidx, BitVector<5>)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let uimm = parser.expect_unsigned_immediate::<5>()?;
    ops.finish(parser, 2)?;

    Ok((vd, vs2, uimm))
}
fn parse_args_vd_vs2_uimm_vm_69c0d2b6(
    ops: &Operands,
) -> crate::Result<(vregidx, vregidx, BitVector<5>, BitVector<1>)> {
    ops.expect_arity(3, 4)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let uimm = parser.expect_unsigned_immediate::<5>()?;
    ops.finish(parser, 2)?;
    let parser = &mut ops.operand(3);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 3)?;

    Ok((vd, vs2, uimm, vm))
}
fn parse_args_vd_vs2_uimm_vm_bc4347c0(
    ops: &Operands,
) -> crate::Result<(vregidx, vregidx, BitVector<6>, BitVector<1>)> {
    ops.expect_arity(3, 4)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let uimm = parser.expect_unsigned_immediate::<6>()?;
    ops.finish(parser, 2)?;
    let parser = &mut ops.operand(3);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 3)?;

    Ok((vd, vs2, uimm, vm))
}
fn parse_args_vd_vs2_vm_b09a4246(
    ops: &Operands,
) -> crate::Result<(vregidx, vregidx, BitVector<1>)> {
    ops.expect_arity(2, 3)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 2)?;

    Ok((vd, vs2, vm))
}
fn parse_args_vd_vs2_vs1_2bd32ef2(ops: &Operands) -> crate::Result<(vregidx, vregidx, vregidx)> {
    ops.expect_arity(3, 3)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let vs1 = vreg_name(parser)?;
    ops.finish(parser, 2)?;

    Ok((vd, vs2, vs1))
}
fn parse_args_vd_vs2_vs1_c01ea81e(ops: &Operands) -> crate::Result<(vregidx, vregidx, vregidx)> {
    ops.expect_arity(4, 4)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let vs1 = vreg_name(parser)?;
    ops.finish(parser, 2)?;
    let parser = &mut ops.operand(3);
    parser.expect("v0")?;
    ops.finish(parser, 3)?;

    Ok((vd, vs2, vs1))
}
fn parse_args_vd_vs2_vs1_vm_59009bb2(
    ops: &Operands,
) -> crate::Result<(vregidx, vregidx, vregidx, BitVector<1>)> {
    ops.expect_arity(3, 4)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let vs1 = vreg_name(parser)?;
    ops.finish(parser, 2)?;
    let parser = &mut ops.operand(3);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 3)?;

    Ok((vd, vs2, vs1, vm))
}
fn parse_args_vd_vs_fbc5963a(ops: &Operands) -> crate::Result<(vregidx, vregidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs = vreg_name(parser)?;
    ops.finish(parser, 1)?;

    Ok((vd, vs))
}
fn parse_args_vd_vs_vm_6742ae50(ops: &Operands) -> crate::Result<(vregidx, vregidx, BitVector<1>)> {
    ops.expect_arity(2, 3)?;
    let parser = &mut ops.operand(0);
    let vd = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    let vs = vreg_name(parser)?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 2)?;

    Ok((vd, vs, vm))
}
fn parse_args_vs3_rs1_c3f64909(ops: &Operands) -> crate::Result<(vregidx, regidx)> {
    ops.expect_arity(2, 2)?;
    let parser = &mut ops.operand(0);
    let vs3 = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;

    Ok((vs3, rs1))
}
fn parse_args_vs3_rs1_rs2_vm_22bcca0d(
    ops: &Operands,
) -> crate::Result<(vregidx, regidx, regidx, BitVector<1>)> {
    ops.expect_arity(3, 4)?;
    let parser = &mut ops.operand(0);
    let vs3 = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let rs2 = reg_name(parser)?;
    ops.finish(parser, 2)?;
    let parser = &mut ops.operand(3);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 3)?;

    Ok((vs3, rs1, rs2, vm))
}
fn parse_args_vs3_rs1_vm_8b95a3d7(
    ops: &Operands,
) -> crate::Result<(vregidx, regidx, BitVector<1>)> {
    ops.expect_arity(2, 3)?;
    let parser = &mut ops.operand(0);
    let vs3 = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 2)?;

    Ok((vs3, rs1, vm))
}
fn parse_args_vs3_rs1_vs2_vm_1063f35b(
    ops: &Operands,
) -> crate::Result<(vregidx, regidx, vregidx, BitVector<1>)> {
    ops.expect_arity(3, 4)?;
    let parser = &mut ops.operand(0);
    let vs3 = vreg_name(parser)?;
    ops.finish(parser, 0)?;
    let parser = &mut ops.operand(1);
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;
    ops.finish(parser, 1)?;
    let parser = &mut ops.operand(2);
    let vs2 = vreg_name(parser)?;
    ops.finish(parser, 2)?;
    let parser = &mut ops.operand(3);
    let vm = maybe_vmask(parser)?;
    ops.finish(parser, 3)?;

    Ok((vs3, rs1, vs2, vm))
}
fn parse_add(ops: &Operands) -> crate::Result<u32> {
    let op = rop::ADD;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_rtype(rs2, rs1, rd, op)
}
fn parse_add_uw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let shamt = BitVector::<2>::new(0b00);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zba_rtypeuw(rs2, rs1, rd, shamt, ctx)
}
fn parse_addi(ops: &Operands) -> crate::Result<u32> {
    let op = iop::ADDI;
    let (rd, rs1, imm) = parse_args_rd_rs1_imm_b82337d1(ops)?;
    encode_itype(imm, rs1, rd, op)
}
fn parse_addiw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, imm) = parse_args_rd_rs1_imm_b82337d1(ops)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_addiw(imm, rs1, rd, ctx)
}
fn parse_addw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = ropw::ADDW;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_rtypew(rs2, rs1, rd, op, ctx)
}
fn parse_aes32dsi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2, bs) = parse_args_rd_rs1_rs2_bs_393be7a4(ops)?;
    encode_aes32dsi(bs, rs2, rs1, rd, ctx)
}
fn parse_aes32dsmi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2, bs) = parse_args_rd_rs1_rs2_bs_393be7a4(ops)?;
    encode_aes32dsmi(bs, rs2, rs1, rd, ctx)
}
fn parse_aes32esi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2, bs) = parse_args_rd_rs1_rs2_bs_393be7a4(ops)?;
    encode_aes32esi(bs, rs2, rs1, rd, ctx)
}
fn parse_aes32esmi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2, bs) = parse_args_rd_rs1_rs2_bs_393be7a4(ops)?;
    encode_aes32esmi(bs, rs2, rs1, rd, ctx)
}
fn parse_aes64ds(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_aes64ds(rs2, rs1, rd, ctx)
}
fn parse_aes64dsm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_aes64dsm(rs2, rs1, rd, ctx)
}
fn parse_aes64es(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_aes64es(rs2, rs1, rd, ctx)
}
fn parse_aes64esm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_aes64esm(rs2, rs1, rd, ctx)
}
fn parse_aes64im(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_aes64im(rs1, rd, ctx)
}
fn parse_aes64ks1i(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rnum) = parse_args_rd_rs1_rnum_167fe012(ops)?;
    encode_aes64ks1i(rnum, rs1, rd, ctx)
}
fn parse_aes64ks2(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_aes64ks2(rs2, rs1, rd, ctx)
}
fn parse_amoadd_b(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOADD;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoadd_b_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOADD;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoadd_b_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOADD;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoadd_b_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOADD;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoadd_d(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOADD;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoadd_d_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOADD;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoadd_d_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOADD;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoadd_d_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOADD;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoadd_h(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOADD;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoadd_h_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOADD;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoadd_h_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOADD;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoadd_h_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOADD;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoadd_q(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOADD;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoadd_q_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOADD;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoadd_q_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOADD;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoadd_q_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOADD;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoadd_w(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOADD;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoadd_w_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOADD;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoadd_w_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOADD;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoadd_w_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOADD;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoand_b(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOAND;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoand_b_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOAND;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoand_b_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOAND;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoand_b_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOAND;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoand_d(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOAND;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoand_d_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOAND;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoand_d_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOAND;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoand_d_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOAND;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoand_h(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOAND;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoand_h_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOAND;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoand_h_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOAND;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoand_h_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOAND;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoand_q(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOAND;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoand_q_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOAND;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoand_q_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOAND;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoand_q_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOAND;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoand_w(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOAND;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoand_w_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOAND;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoand_w_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOAND;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoand_w_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOAND;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amocas_b(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOCAS;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amocas_b_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOCAS;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amocas_b_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOCAS;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amocas_b_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOCAS;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amocas_d(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOCAS;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amocas_d_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOCAS;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amocas_d_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOCAS;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amocas_d_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOCAS;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amocas_h(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOCAS;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amocas_h_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOCAS;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amocas_h_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOCAS;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amocas_h_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOCAS;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amocas_q(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOCAS;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amocas_q_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOCAS;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amocas_q_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOCAS;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amocas_q_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOCAS;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amocas_w(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOCAS;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amocas_w_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOCAS;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amocas_w_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOCAS;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amocas_w_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOCAS;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomax_b(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAX;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomax_b_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAX;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomax_b_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAX;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomax_b_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAX;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomax_d(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAX;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomax_d_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAX;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomax_d_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAX;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomax_d_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAX;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomax_h(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAX;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomax_h_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAX;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomax_h_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAX;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomax_h_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAX;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomax_q(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAX;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomax_q_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAX;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomax_q_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAX;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomax_q_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAX;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomax_w(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAX;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomax_w_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAX;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomax_w_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAX;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomax_w_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAX;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomaxu_b(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAXU;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomaxu_b_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAXU;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomaxu_b_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAXU;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomaxu_b_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAXU;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomaxu_d(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAXU;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomaxu_d_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAXU;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomaxu_d_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAXU;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomaxu_d_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAXU;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomaxu_h(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAXU;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomaxu_h_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAXU;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomaxu_h_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAXU;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomaxu_h_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAXU;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomaxu_q(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAXU;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomaxu_q_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAXU;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomaxu_q_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAXU;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomaxu_q_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAXU;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomaxu_w(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAXU;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomaxu_w_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAXU;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomaxu_w_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAXU;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomaxu_w_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAXU;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomin_b(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMIN;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomin_b_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMIN;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomin_b_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMIN;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomin_b_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMIN;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomin_d(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMIN;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomin_d_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMIN;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomin_d_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMIN;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomin_d_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMIN;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomin_h(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMIN;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomin_h_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMIN;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomin_h_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMIN;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomin_h_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMIN;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomin_q(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMIN;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomin_q_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMIN;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomin_q_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMIN;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomin_q_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMIN;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomin_w(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMIN;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomin_w_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMIN;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomin_w_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMIN;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amomin_w_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMIN;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amominu_b(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMINU;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amominu_b_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMINU;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amominu_b_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMINU;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amominu_b_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMINU;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amominu_d(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMINU;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amominu_d_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMINU;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amominu_d_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMINU;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amominu_d_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMINU;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amominu_h(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMINU;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amominu_h_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMINU;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amominu_h_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMINU;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amominu_h_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMINU;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amominu_q(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMINU;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amominu_q_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMINU;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amominu_q_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMINU;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amominu_q_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMINU;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amominu_w(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMINU;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amominu_w_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMINU;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amominu_w_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMINU;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amominu_w_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMINU;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoor_b(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOOR;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoor_b_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOOR;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoor_b_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOOR;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoor_b_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOOR;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoor_d(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOOR;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoor_d_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOOR;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoor_d_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOOR;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoor_d_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOOR;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoor_h(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOOR;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoor_h_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOOR;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoor_h_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOOR;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoor_h_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOOR;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoor_q(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOOR;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoor_q_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOOR;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoor_q_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOOR;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoor_q_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOOR;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoor_w(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOOR;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoor_w_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOOR;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoor_w_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOOR;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoor_w_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOOR;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoswap_b(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOSWAP;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoswap_b_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOSWAP;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoswap_b_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOSWAP;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoswap_b_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOSWAP;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoswap_d(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOSWAP;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoswap_d_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOSWAP;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoswap_d_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOSWAP;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoswap_d_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOSWAP;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoswap_h(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOSWAP;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoswap_h_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOSWAP;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoswap_h_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOSWAP;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoswap_h_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOSWAP;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoswap_q(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOSWAP;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoswap_q_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOSWAP;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoswap_q_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOSWAP;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoswap_q_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOSWAP;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoswap_w(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOSWAP;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoswap_w_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOSWAP;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoswap_w_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOSWAP;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoswap_w_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOSWAP;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoxor_b(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOXOR;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoxor_b_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOXOR;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoxor_b_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOXOR;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoxor_b_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOXOR;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoxor_d(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOXOR;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoxor_d_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOXOR;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoxor_d_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOXOR;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoxor_d_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOXOR;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoxor_h(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOXOR;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoxor_h_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOXOR;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoxor_h_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOXOR;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoxor_h_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOXOR;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoxor_q(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOXOR;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoxor_q_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOXOR;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoxor_q_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOXOR;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoxor_q_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOXOR;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoxor_w(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOXOR;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoxor_w_aq(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOXOR;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoxor_w_aqrl(ops: &Operands) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOXOR;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_amoxor_w_rl(ops: &Operands) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOXOR;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd)
}
fn parse_and(ops: &Operands) -> crate::Result<u32> {
    let op = rop::AND;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_rtype(rs2, rs1, rd, op)
}
fn parse_andi(ops: &Operands) -> crate::Result<u32> {
    let op = iop::ANDI;
    let (rd, rs1, imm) = parse_args_rd_rs1_imm_b82337d1(ops)?;
    encode_itype(imm, rs1, rd, op)
}
fn parse_andn(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbb::ANDN;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zbb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_auipc(ops: &Operands) -> crate::Result<u32> {
    let op = uop::AUIPC;
    let (rd, imm) = parse_args_rd_imm_f1865add(ops)?;
    encode_utype(imm, rd, op)
}
fn parse_bclr(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbs::BCLR;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zbs_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_bclri(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = biop_zbs::BCLRI;
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_5cdaab8a(ops)?;
    encode_zbs_iop(shamt, rs1, rd, op, ctx)
}
fn parse_beq(ops: &Operands) -> crate::Result<u32> {
    let op = bop::BEQ;
    let (rs1, rs2, imm) = parse_args_rs1_rs2_imm_8a2a3257(ops)?;
    encode_btype(imm, rs2, rs1, op)
}
fn parse_beqi_case0(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = biop::BEQI;
    let (rs1, imm) = parse_args_rs1_imm_ac969f51(ops)?;
    encode_bitype(imm, BitVector::<5>::new(0b00000), rs1, op, ctx)
}
fn parse_beqi_case1(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = biop::BEQI;
    let (rs1, cimm, imm) = parse_args_rs1_cimm_imm_22290eaf(ops)?;
    if !(cimm != BitVector::<5>::new(0b00000)) {
        return err!("argument `cimm` must not be zero");
    }

    encode_bitype(imm, cimm, rs1, op, ctx)
}
fn parse_beqi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mut alternatives = Alternatives::new(ops);
    if let Some(code) = alternatives.attempt(3, 3, || parse_beqi_case0(ops, ctx)) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(3, 3, || parse_beqi_case1(ops, ctx)) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_beqz(ops: &Operands, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let (rs1, imm) = parse_args_rs1_imm_7983b417(ops, l)?;
    encode_btype(imm, x0, rs1, bop::BEQ)
}
fn parse_bext(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbs::BEXT;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zbs_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_bexti(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = biop_zbs::BEXTI;
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_5cdaab8a(ops)?;
    encode_zbs_iop(shamt, rs1, rd, op, ctx)
}
fn parse_bge(ops: &Operands) -> crate::Result<u32> {
    let op = bop::BGE;
    let (rs1, rs2, imm) = parse_args_rs1_rs2_imm_8a2a3257(ops)?;
    encode_btype(imm, rs2, rs1, op)
}
fn parse_bgeu(ops: &Operands) -> crate::Result<u32> {
    let op = bop::BGEU;
    let (rs1, rs2, imm) = parse_args_rs1_rs2_imm_8a2a3257(ops)?;
    encode_btype(imm, rs2, rs1, op)
}
fn parse_bgez(ops: &Operands, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let (rs1, imm) = parse_args_rs1_imm_7983b417(ops, l)?;
    encode_btype(imm, x0, rs1, bop::BGE)
}
fn parse_bgt(ops: &Operands, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let (rs1, rs2, imm) = parse_args_rs1_rs2_imm_58e72b8f(ops, l)?;
    encode_btype(imm, rs1, rs2, bop::BLT)
}
fn parse_bgtu(ops: &Operands, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let (rs1, rs2, imm) = parse_args_rs1_rs2_imm_58e72b8f(ops, l)?;
    encode_btype(imm, rs1, rs2, bop::BLTU)
}
fn parse_bgtz(ops: &Operands, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let (rs1, imm) = parse_args_rs1_imm_7983b417(ops, l)?;
    encode_btype(imm, rs1, x0, bop::BLT)
}
fn parse_binv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbs::BINV;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zbs_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_binvi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = biop_zbs::BINVI;
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_5cdaab8a(ops)?;
    encode_zbs_iop(shamt, rs1, rd, op, ctx)
}
fn parse_ble(ops: &Operands, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let (rs1, rs2, imm) = parse_args_rs1_rs2_imm_58e72b8f(ops, l)?;
    encode_btype(imm, rs1, rs2, bop::BGE)
}
fn parse_bleu(ops: &Operands, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let (rs1, rs2, imm) = parse_args_rs1_rs2_imm_58e72b8f(ops, l)?;
    encode_btype(imm, rs1, rs2, bop::BGEU)
}
fn parse_blez(ops: &Operands, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let (rs1, imm) = parse_args_rs1_imm_7983b417(ops, l)?;
    encode_btype(imm, rs1, x0, bop::BGE)
}
fn parse_blt(ops: &Operands) -> crate::Result<u32> {
    let op = bop::BLT;
    let (rs1, rs2, imm) = parse_args_rs1_rs2_imm_8a2a3257(ops)?;
    encode_btype(imm, rs2, rs1, op)
}
fn parse_bltu(ops: &Operands) -> crate::Result<u32> {
    let op = bop::BLTU;
    let (rs1, rs2, imm) = parse_args_rs1_rs2_imm_8a2a3257(ops)?;
    encode_btype(imm, rs2, rs1, op)
}
fn parse_bltz(ops: &Operands, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let (rs1, imm) = parse_args_rs1_imm_7983b417(ops, l)?;
    encode_btype(imm, x0, rs1, bop::BLT)
}
fn parse_bne(ops: &Operands) -> crate::Result<u32> {
    let op = bop::BNE;
    let (rs1, rs2, imm) = parse_args_rs1_rs2_imm_8a2a3257(ops)?;
    encode_btype(imm, rs2, rs1, op)
}
fn parse_bnei_case0(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = biop::BNEI;
    let (rs1, imm) = parse_args_rs1_imm_ac969f51(ops)?;
    encode_bitype(imm, BitVector::<5>::new(0b00000), rs1, op, ctx)
}
fn parse_bnei_case1(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = biop::BNEI;
    let (rs1, cimm, imm) = parse_args_rs1_cimm_imm_22290eaf(ops)?;
    if !(cimm != BitVector::<5>::new(0b00000)) {
        return err!("argument `cimm` must not be zero");
    }

    encode_bitype(imm, cimm, rs1, op, ctx)
}
fn parse_bnei(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mut alternatives = Alternatives::new(ops);
    if let Some(code) = alternatives.attempt(3, 3, || parse_bnei_case0(ops, ctx)) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(3, 3, || parse_bnei_case1(ops, ctx)) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_bnez(ops: &Operands, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let (rs1, imm) = parse_args_rs1_imm_7983b417(ops, l)?;
    encode_btype(imm, x0, rs1, bop::BNE)
}
fn parse_brev8(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_brev8(rs1, rd, ctx)
}
fn parse_bset(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbs::BSET;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zbs_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_bseti(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = biop_zbs::BSETI;
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_5cdaab8a(ops)?;
    encode_zbs_iop(shamt, rs1, rd, op, ctx)
}
fn parse_c_add(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rsd, rs2) = parse_args_rsd_rs2_df264c16(ops)?;
    if !(rs2 != zreg) {
        return err!("argument `rs2` must not be x0");
    }

    encode_c_add(rsd, rs2, ctx)
}
fn parse_c_addi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rsd, imm) = parse_args_rsd_imm_627e2bb3(ops)?;
    if !(rsd != zreg) {
        return err!("argument `rsd` must not be x0");
    }

    encode_c_addi(imm, rsd, ctx)
}
fn parse_c_addi16sp(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (_, imm) = parse_args_imm_d2e75afa(ops)?;
    if !(imm != BitVector::<6>::new(0b000000)) {
        return err!("argument `imm` must not be zero");
    }

    encode_c_addi16sp(imm, ctx)
}
fn parse_c_addi4spn(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rdc, _, nzimm) = parse_args_rdc_nzimm_270d7832(ops)?;
    if !(nzimm != BitVector::<8>::new(0b00000000)) {
        return err!("argument `nzimm` must not be zero");
    }

    encode_c_addi4spn(rdc, nzimm, ctx)
}
fn parse_c_addiw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rsd, imm) = parse_args_rsd_imm_627e2bb3(ops)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_c_addiw(imm, rsd, ctx)
}
fn parse_c_addw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rsd, rs2) = parse_args_rsd_rs2_a1d201bc(ops)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_c_addw(rsd, rs2, ctx)
}
fn parse_c_and(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rsd, rs2) = parse_args_rsd_rs2_a1d201bc(ops)?;
    encode_c_and(rsd, rs2, ctx)
}
fn parse_c_andi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rsd, imm) = parse_args_rsd_imm_4b36452d(ops)?;
    encode_c_andi(imm, rsd, ctx)
}
fn parse_c_beqz(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rs, _, imm) = parse_args_rs_imm_514af215(ops)?;
    encode_c_beqz(imm, rs, ctx)
}
fn parse_c_bnez(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rs, _, imm) = parse_args_rs_imm_514af215(ops)?;
    encode_c_bnez(imm, rs, ctx)
}
fn parse_c_ebreak(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    ops.expect_arity(0, 0)?;
    encode_c_ebreak(ctx)
}
fn parse_c_fld(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rdc, _, uimm, rsc) = parse_args_rdc_uimm_rsc_c5e5614c(ops)?;
    encode_c_fld(uimm, rsc, rdc, ctx)
}
fn parse_c_fldsp(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, _, uimm) = parse_args_rd_uimm_6d61b3d5(ops)?;
    encode_c_fldsp(uimm, rd, ctx)
}
fn parse_c_flw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rdc, _, uimm, rsc) = parse_args_rdc_uimm_rsc_6de86051(ops)?;
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }

    encode_c_flw(uimm, rsc, rdc, ctx)
}
fn parse_c_flwsp(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, _, imm) = parse_args_rd_imm_94ed18b8(ops)?;
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }

    encode_c_flwsp(imm, rd, ctx)
}
fn parse_c_fsd(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rsc2, _, uimm, rsc1) = parse_args_rsc2_uimm_rsc1_e23012ac(ops)?;
    encode_c_fsd(uimm, rsc1, rsc2, ctx)
}
fn parse_c_fsdsp(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rs2, _, uimm) = parse_args_rs2_uimm_18a07c6b(ops)?;
    encode_c_fsdsp(uimm, rs2, ctx)
}
fn parse_c_fsw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rsc2, _, uimm, rsc1) = parse_args_rsc2_uimm_rsc1_0dcb2789(ops)?;
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }

    encode_c_fsw(uimm, rsc1, rsc2, ctx)
}
fn parse_c_fswsp(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rs2, _, uimm) = parse_args_rs2_uimm_d780b104(ops)?;
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }

    encode_c_fswsp(uimm, rs2, ctx)
}
fn parse_c_illegal(ops: &Operands) -> crate::Result<u32> {
    let s = parse_args_s_3e42dba2(ops)?;
    encode_c_illegal(s)
}
fn parse_c_j(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (_, imm) = parse_args_imm_59e95439(ops)?;
    encode_c_j(imm, ctx)
}
fn parse_c_jal(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (_, imm) = parse_args_imm_59e95439(ops)?;
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }

    encode_c_jal(imm, ctx)
}
fn parse_c_jalr(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let rs1 = parse_args_rs1_b947023a(ops)?;
    if !(rs1 != zreg) {
        return err!("argument `rs1` must not be x0");
    }

    encode_c_jalr(rs1, ctx)
}
fn parse_c_jr(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let rs1 = parse_args_rs1_b947023a(ops)?;
    if !(rs1 != zreg) {
        return err!("argument `rs1` must not be x0");
    }

    encode_c_jr(rs1, ctx)
}
fn parse_c_lbu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rdc, uimm, rsc1) = parse_args_rdc_uimm_rsc1_8a0effe7(ops)?;
    encode_c_lbu(uimm, rdc, rsc1, ctx)
}
fn parse_c_ld(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rdc, _, uimm, rsc) = parse_args_rdc_uimm_rsc_d892ac00(ops)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_c_ld(uimm, rsc, rdc, ctx)
}
fn parse_c_ldsp(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, _, uimm) = parse_args_rd_uimm_ea350e95(ops)?;
    if !(rd != zreg) {
        return err!("argument `rd` must not be x0");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_c_ldsp(uimm, rd, ctx)
}
fn parse_c_lh(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rdc, uimm, rsc1) = parse_args_rdc_uimm_rsc1_8a0effe7(ops)?;
    encode_c_lh(uimm, rdc, rsc1, ctx)
}
fn parse_c_lhu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rdc, uimm, rsc1) = parse_args_rdc_uimm_rsc1_8a0effe7(ops)?;
    encode_c_lhu(uimm, rdc, rsc1, ctx)
}
fn parse_c_li(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, imm) = parse_args_rd_imm_4041c621(ops)?;
    encode_c_li(imm, rd, ctx)
}
fn parse_c_lui(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, imm) = parse_args_rd_imm_4041c621(ops)?;
    if !(rd != sp) {
        return err!("argument `rd` must not be sp");
    }
    if !(imm != BitVector::<6>::new(0b000000)) {
        return err!("argument `imm` must not be zero");
    }

    encode_c_lui(imm, rd, ctx)
}
fn parse_c_lw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rdc, _, uimm, rsc) = parse_args_rdc_uimm_rsc_e917449b(ops)?;
    encode_c_lw(uimm, rsc, rdc, ctx)
}
fn parse_c_lwsp(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, _, uimm) = parse_args_rd_uimm_159841dc(ops)?;
    if !(rd != zreg) {
        return err!("argument `rd` must not be x0");
    }

    encode_c_lwsp(uimm, rd, ctx)
}
fn parse_c_mop_1(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b000);
    ops.expect_arity(0, 0)?;
    encode_zcmop(mop, ctx)
}
fn parse_c_mop_11(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b101);
    ops.expect_arity(0, 0)?;
    encode_zcmop(mop, ctx)
}
fn parse_c_mop_13(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b110);
    ops.expect_arity(0, 0)?;
    encode_zcmop(mop, ctx)
}
fn parse_c_mop_15(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b111);
    ops.expect_arity(0, 0)?;
    encode_zcmop(mop, ctx)
}
fn parse_c_mop_3(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b001);
    ops.expect_arity(0, 0)?;
    encode_zcmop(mop, ctx)
}
fn parse_c_mop_5(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b010);
    ops.expect_arity(0, 0)?;
    encode_zcmop(mop, ctx)
}
fn parse_c_mop_7(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b011);
    ops.expect_arity(0, 0)?;
    encode_zcmop(mop, ctx)
}
fn parse_c_mop_9(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b100);
    ops.expect_arity(0, 0)?;
    encode_zcmop(mop, ctx)
}
fn parse_c_mul(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rsdc, rsc2) = parse_args_rsdc_rsc2_16bd8b2c(ops)?;
    encode_c_mul(rsdc, rsc2, ctx)
}
fn parse_c_mv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs2) = parse_args_rd_rs2_4bd0bc26(ops)?;
    if !(rs2 != zreg) {
        return err!("argument `rs2` must not be x0");
    }

    encode_c_mv(rd, rs2, ctx)
}
fn parse_c_nop(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let imm = parse_args_imm_6441cd0a(ops)?;
    encode_c_nop(imm, ctx)
}
fn parse_c_not(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let rsdc = parse_args_rsdc_68ca3880(ops)?;
    encode_c_not(rsdc, ctx)
}
fn parse_c_ntl_all(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = ntl_type::NTL_ALL;
    ops.expect_arity(0, 0)?;
    encode_c_ntl(op, ctx)
}
fn parse_c_ntl_p1(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = ntl_type::NTL_P1;
    ops.expect_arity(0, 0)?;
    encode_c_ntl(op, ctx)
}
fn parse_c_ntl_pall(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = ntl_type::NTL_PALL;
    ops.expect_arity(0, 0)?;
    encode_c_ntl(op, ctx)
}
fn parse_c_ntl_s1(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = ntl_type::NTL_S1;
    ops.expect_arity(0, 0)?;
    encode_c_ntl(op, ctx)
}
fn parse_c_or(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rsd, rs2) = parse_args_rsd_rs2_a1d201bc(ops)?;
    encode_c_or(rsd, rs2, ctx)
}
fn parse_c_sb(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rsc2, uimm, rsc1) = parse_args_rsc2_uimm_rsc1_472b8c3d(ops)?;
    encode_c_sb(uimm, rsc1, rsc2, ctx)
}
fn parse_c_sd(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rsc2, _, uimm, rsc1) = parse_args_rsc2_uimm_rsc1_5375274a(ops)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_c_sd(uimm, rsc1, rsc2, ctx)
}
fn parse_c_sdsp(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rs2, _, uimm) = parse_args_rs2_uimm_148948d9(ops)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_c_sdsp(uimm, rs2, ctx)
}
fn parse_c_sext_b(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let rsdc = parse_args_rsdc_68ca3880(ops)?;
    encode_c_sext_b(rsdc, ctx)
}
fn parse_c_sext_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let rsdc = parse_args_rsdc_68ca3880(ops)?;
    encode_c_sext_h(rsdc, ctx)
}
fn parse_c_sh(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rsc2, uimm, rsc1) = parse_args_rsc2_uimm_rsc1_472b8c3d(ops)?;
    encode_c_sh(uimm, rsc1, rsc2, ctx)
}
fn parse_c_slli(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rsd, shamt) = parse_args_rsd_shamt_7c81b612(ops)?;
    encode_c_slli(shamt, rsd, ctx)
}
fn parse_c_srai(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rsd, shamt) = parse_args_rsd_shamt_ad7847e8(ops)?;
    encode_c_srai(shamt, rsd, ctx)
}
fn parse_c_srli(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rsd, shamt) = parse_args_rsd_shamt_ad7847e8(ops)?;
    encode_c_srli(shamt, rsd, ctx)
}
fn parse_c_sspopchk(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let () = parse_args_b4e0fcec(ops)?;
    encode_c_sspopchk(ctx)
}
fn parse_c_sspush(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let () = parse_args_9ccd51c5(ops)?;
    encode_c_sspush(ctx)
}
fn parse_c_sub(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rsd, rs2) = parse_args_rsd_rs2_a1d201bc(ops)?;
    encode_c_sub(rsd, rs2, ctx)
}
fn parse_c_subw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rsd, rs2) = parse_args_rsd_rs2_a1d201bc(ops)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_c_subw(rsd, rs2, ctx)
}
fn parse_c_sw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rsc2, _, uimm, rsc1) = parse_args_rsc2_uimm_rsc1_4f2b4805(ops)?;
    encode_c_sw(uimm, rsc1, rsc2, ctx)
}
fn parse_c_swsp(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rs2, _, uimm) = parse_args_rs2_uimm_3f50f7cc(ops)?;
    encode_c_swsp(uimm, rs2, ctx)
}
fn parse_c_xor(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rsd, rs2) = parse_args_rsd_rs2_a1d201bc(ops)?;
    encode_c_xor(rsd, rs2, ctx)
}
fn parse_c_zext_b(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let rsdc = parse_args_rsdc_68ca3880(ops)?;
    encode_c_zext_b(rsdc, ctx)
}
fn parse_c_zext_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let rsdc = parse_args_rsdc_68ca3880(ops)?;
    encode_c_zext_h(rsdc, ctx)
}
fn parse_c_zext_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let rsdc = parse_args_rsdc_68ca3880(ops)?;
    encode_c_zext_w(rsdc, ctx)
}
fn parse_cbo_clean(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let cbop = cbop_zicbom::CBO_CLEAN;
    let rs1 = parse_args_rs1_7d01eaad(ops)?;
    encode_zicbom(cbop, rs1, ctx)
}
fn parse_cbo_flush(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let cbop = cbop_zicbom::CBO_FLUSH;
    let rs1 = parse_args_rs1_7d01eaad(ops)?;
    encode_zicbom(cbop, rs1, ctx)
}
fn parse_cbo_inval(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let cbop = cbop_zicbom::CBO_INVAL;
    let rs1 = parse_args_rs1_7d01eaad(ops)?;
    encode_zicbom(cbop, rs1, ctx)
}
fn parse_cbo_zero(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let rs1 = parse_args_rs1_7d01eaad(ops)?;
    encode_zicboz(rs1, ctx)
}
fn parse_clmul(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_clmul(rs2, rs1, rd, ctx)
}
fn parse_clmulh(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_clmulh(rs2, rs1, rd, ctx)
}
fn parse_clmulr(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_clmulr(rs2, rs1, rd, ctx)
}
fn parse_clz(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_clz(rs1, rd, ctx)
}
fn parse_clzw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_clzw(rs1, rd, ctx)
}
fn parse_cpop(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_cpop(rs1, rd, ctx)
}
fn parse_cpopw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_cpopw(rs1, rd, ctx)
}
fn parse_csrc(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (csr, rs) = parse_args_csr_rs_ca4705cb(ops)?;
    encode_csrreg(csr, x0, rs, csrop::CSRRC, ctx)
}
fn parse_csrci(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (csr, imm) = parse_args_csr_imm_2a3cbd4b(ops)?;
    encode_csrimm(csr, imm, x0, csrop::CSRRC, ctx)
}
fn parse_csrr(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, csr) = parse_args_rd_csr_647ebe23(ops)?;
    encode_csrreg(csr, x0, rd, csrop::CSRRS, ctx)
}
fn parse_csrrc(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = csrop::CSRRC;
    let (rd, csr, rs1) = parse_args_rd_csr_rs1_7ee88749(ops)?;
    encode_csrreg(csr, rs1, rd, op, ctx)
}
fn parse_csrrci(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = csrop::CSRRC;
    let (rd, csr, imm) = parse_args_rd_csr_imm_c1bb6f53(ops)?;
    encode_csrimm(csr, imm, rd, op, ctx)
}
fn parse_csrrs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = csrop::CSRRS;
    let (rd, csr, rs1) = parse_args_rd_csr_rs1_7ee88749(ops)?;
    encode_csrreg(csr, rs1, rd, op, ctx)
}
fn parse_csrrsi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = csrop::CSRRS;
    let (rd, csr, imm) = parse_args_rd_csr_imm_c1bb6f53(ops)?;
    encode_csrimm(csr, imm, rd, op, ctx)
}
fn parse_csrrw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = csrop::CSRRW;
    let (rd, csr, rs1) = parse_args_rd_csr_rs1_7ee88749(ops)?;
    encode_csrreg(csr, rs1, rd, op, ctx)
}
fn parse_csrrwi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = csrop::CSRRW;
    let (rd, csr, imm) = parse_args_rd_csr_imm_c1bb6f53(ops)?;
    encode_csrimm(csr, imm, rd, op, ctx)
}
fn parse_csrs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (csr, rs) = parse_args_csr_rs_ca4705cb(ops)?;
    encode_csrreg(csr, x0, rs, csrop::CSRRS, ctx)
}
fn parse_csrsi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (csr, imm) = parse_args_csr_imm_2a3cbd4b(ops)?;
    encode_csrimm(csr, imm, x0, csrop::CSRRS, ctx)
}
fn parse_csrw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (csr, rs) = parse_args_csr_rs_ca4705cb(ops)?;
    encode_csrreg(csr, rs, x0, csrop::CSRRW, ctx)
}
fn parse_csrwi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (csr, imm) = parse_args_csr_imm_2a3cbd4b(ops)?;
    encode_csrimm(csr, imm, x0, csrop::CSRRW, ctx)
}
fn parse_ctz(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_ctz(rs1, rd, ctx)
}
fn parse_ctzw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_ctzw(rs1, rd, ctx)
}
fn parse_czero_eqz(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = zicondop::CZERO_EQZ;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zicond_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_czero_nez(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = zicondop::CZERO_NEZ;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zicond_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_div(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_div(rs2, rs1, rd, is_unsigned, ctx)
}
fn parse_divu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_div(rs2, rs1, rd, is_unsigned, ctx)
}
fn parse_divuw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_divw(rs2, rs1, rd, is_unsigned, ctx)
}
fn parse_divw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_divw(rs2, rs1, rd, is_unsigned, ctx)
}
fn parse_ebreak(ops: &Operands) -> crate::Result<u32> {
    ops.expect_arity(0, 0)?;
    encode_ebreak()
}
fn parse_ecall(ops: &Operands) -> crate::Result<u32> {
    ops.expect_arity(0, 0)?;
    encode_ecall()
}
fn parse_fabs_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_28f85f54(ops)?;
    encode_f_bin_f_type_d(rs, rs, rd, f_bin_f_op_D::FSGNJX_D, ctx)
}
fn parse_fabs_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_28f85f54(ops)?;
    encode_f_bin_f_type_h(rs, rs, rd, f_bin_f_op_H::FSGNJX_H, ctx)
}
fn parse_fabs_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_28f85f54(ops)?;
    encode_f_bin_type_f_s(rs, rs, rd, f_bin_op_f_S::FSGNJX_S, ctx)
}
fn parse_fadd_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_D::FADD_D;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_fd978100(ops)?;
    encode_f_bin_rm_type_d(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fadd_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_H::FADD_H;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_fd978100(ops)?;
    encode_f_bin_rm_type_h(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fadd_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_S::FADD_S;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_fd978100(ops)?;
    encode_f_bin_rm_type_s(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fclass_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_x_op_D::FCLASS_D;
    let (rd, rs1) = parse_args_rd_rs1_f6601e89(ops)?;
    encode_f_un_x_type_d(rs1, rd, op, ctx)
}
fn parse_fclass_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_x_op_H::FCLASS_H;
    let (rd, rs1) = parse_args_rd_rs1_f6601e89(ops)?;
    encode_f_un_x_type_h(rs1, rd, op, ctx)
}
fn parse_fclass_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_op_x_S::FCLASS_S;
    let (rd, rs1) = parse_args_rd_rs1_f6601e89(ops)?;
    encode_f_un_type_x_s(rs1, rd, op, ctx)
}
fn parse_fcvt_bf16_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_04351705(ops)?;
    encode_fcvt_bf16_s(rs1, rm, rd, ctx)
}
fn parse_fcvt_d_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_ff_op_H::FCVT_D_H;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_873dbf7f(ops)?;
    encode_f_un_rm_ff_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_d_l(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_D::FCVT_D_L;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_ab5797c2(ops)?;
    encode_f_un_rm_xf_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_d_lu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_D::FCVT_D_LU;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_ab5797c2(ops)?;
    encode_f_un_rm_xf_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_d_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_ff_op_D::FCVT_D_S;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_873dbf7f(ops)?;
    encode_f_un_rm_ff_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_d_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_D::FCVT_D_W;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_ab5797c2(ops)?;
    encode_f_un_rm_xf_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_d_wu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_D::FCVT_D_WU;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_ab5797c2(ops)?;
    encode_f_un_rm_xf_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_h_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_ff_op_H::FCVT_H_D;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_873dbf7f(ops)?;
    encode_f_un_rm_ff_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_h_l(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_H::FCVT_H_L;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_ab5797c2(ops)?;
    encode_f_un_rm_xf_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_h_lu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_H::FCVT_H_LU;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_ab5797c2(ops)?;
    encode_f_un_rm_xf_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_h_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_ff_op_H::FCVT_H_S;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_873dbf7f(ops)?;
    encode_f_un_rm_ff_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_h_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_H::FCVT_H_W;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_ab5797c2(ops)?;
    encode_f_un_rm_xf_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_h_wu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_H::FCVT_H_WU;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_ab5797c2(ops)?;
    encode_f_un_rm_xf_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_l_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_D::FCVT_L_D;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_460a05c2(ops)?;
    encode_f_un_rm_fx_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_l_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_H::FCVT_L_H;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_460a05c2(ops)?;
    encode_f_un_rm_fx_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_l_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_S::FCVT_L_S;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_460a05c2(ops)?;
    encode_f_un_rm_fx_type_s(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_lu_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_D::FCVT_LU_D;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_460a05c2(ops)?;
    encode_f_un_rm_fx_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_lu_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_H::FCVT_LU_H;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_460a05c2(ops)?;
    encode_f_un_rm_fx_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_lu_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_S::FCVT_LU_S;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_460a05c2(ops)?;
    encode_f_un_rm_fx_type_s(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_s_bf16(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_04351705(ops)?;
    encode_fcvt_s_bf16(rs1, rm, rd, ctx)
}
fn parse_fcvt_s_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_ff_op_D::FCVT_S_D;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_873dbf7f(ops)?;
    encode_f_un_rm_ff_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_s_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_ff_op_H::FCVT_S_H;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_873dbf7f(ops)?;
    encode_f_un_rm_ff_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_s_l(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_S::FCVT_S_L;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_ab5797c2(ops)?;
    encode_f_un_rm_xf_type_s(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_s_lu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_S::FCVT_S_LU;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_ab5797c2(ops)?;
    encode_f_un_rm_xf_type_s(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_s_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_S::FCVT_S_W;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_ab5797c2(ops)?;
    encode_f_un_rm_xf_type_s(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_s_wu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_S::FCVT_S_WU;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_ab5797c2(ops)?;
    encode_f_un_rm_xf_type_s(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_w_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_D::FCVT_W_D;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_460a05c2(ops)?;
    encode_f_un_rm_fx_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_w_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_H::FCVT_W_H;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_460a05c2(ops)?;
    encode_f_un_rm_fx_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_w_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_S::FCVT_W_S;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_460a05c2(ops)?;
    encode_f_un_rm_fx_type_s(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_wu_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_D::FCVT_WU_D;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_460a05c2(ops)?;
    encode_f_un_rm_fx_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_wu_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_H::FCVT_WU_H;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_460a05c2(ops)?;
    encode_f_un_rm_fx_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_wu_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_S::FCVT_WU_S;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_460a05c2(ops)?;
    encode_f_un_rm_fx_type_s(rs1, rm, rd, op, ctx)
}
fn parse_fcvtmod_w_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_9b94ed10(ops)?;
    encode_fcvtmod_w_d(rs1, rd, ctx)
}
fn parse_fdiv_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_D::FDIV_D;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_fd978100(ops)?;
    encode_f_bin_rm_type_d(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fdiv_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_H::FDIV_H;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_fd978100(ops)?;
    encode_f_bin_rm_type_h(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fdiv_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_S::FDIV_S;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_fd978100(ops)?;
    encode_f_bin_rm_type_s(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fence(ops: &Operands) -> crate::Result<u32> {
    ops.expect_arity(0, 0)?;
    encode_fence(
        BitVector::<4>::new_safe(0b0000),
        BitVector::<4>::new_safe(0b1111),
        BitVector::<4>::new_safe(0b1111),
        x0,
        x0,
    )
}
fn parse_fence_tso(ops: &Operands) -> crate::Result<u32> {
    ops.expect_arity(0, 0)?;
    encode_fence_tso()
}
fn parse_feq_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_x_op_D::FEQ_D;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_31ec5b6a(ops)?;
    encode_f_bin_x_type_d(rs2, rs1, rd, op, ctx)
}
fn parse_feq_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_x_op_H::FEQ_H;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_31ec5b6a(ops)?;
    encode_f_bin_x_type_h(rs2, rs1, rd, op, ctx)
}
fn parse_feq_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_op_x_S::FEQ_S;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_31ec5b6a(ops)?;
    encode_f_bin_type_x_s(rs2, rs1, rd, op, ctx)
}
fn parse_fge_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_31ec5b6a(ops)?;
    encode_f_bin_x_type_d(rs1, rs2, rd, f_bin_x_op_D::FLE_D, ctx)
}
fn parse_fge_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_31ec5b6a(ops)?;
    encode_f_bin_x_type_h(rs1, rs2, rd, f_bin_x_op_H::FLE_H, ctx)
}
fn parse_fge_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_31ec5b6a(ops)?;
    encode_f_bin_type_x_s(rs1, rs2, rd, f_bin_op_x_S::FLE_S, ctx)
}
fn parse_fgt_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_31ec5b6a(ops)?;
    encode_f_bin_x_type_d(rs1, rs2, rd, f_bin_x_op_D::FLT_D, ctx)
}
fn parse_fgt_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_31ec5b6a(ops)?;
    encode_f_bin_x_type_h(rs1, rs2, rd, f_bin_x_op_H::FLT_H, ctx)
}
fn parse_fgt_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_31ec5b6a(ops)?;
    encode_f_bin_type_x_s(rs1, rs2, rd, f_bin_op_x_S::FLT_S, ctx)
}
fn parse_flb(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let width = 1;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_62c7c026(ops)?;
    encode_load_fp(imm, rs1, rd, width, ctx)
}
fn parse_fld(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let width = 8;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_62c7c026(ops)?;
    encode_load_fp(imm, rs1, rd, width, ctx)
}
fn parse_fle_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_x_op_D::FLE_D;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_31ec5b6a(ops)?;
    encode_f_bin_x_type_d(rs2, rs1, rd, op, ctx)
}
fn parse_fle_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_x_op_H::FLE_H;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_31ec5b6a(ops)?;
    encode_f_bin_x_type_h(rs2, rs1, rd, op, ctx)
}
fn parse_fle_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_op_x_S::FLE_S;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_31ec5b6a(ops)?;
    encode_f_bin_type_x_s(rs2, rs1, rd, op, ctx)
}
fn parse_fleq_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_1b897ed2(ops)?;
    encode_fleq_d(rs2, rs1, rd, ctx)
}
fn parse_fleq_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_1b897ed2(ops)?;
    encode_fleq_h(rs2, rs1, rd, ctx)
}
fn parse_fleq_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_1b897ed2(ops)?;
    encode_fleq_s(rs2, rs1, rd, ctx)
}
fn parse_flh(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let width = 2;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_62c7c026(ops)?;
    encode_load_fp(imm, rs1, rd, width, ctx)
}
fn parse_fli_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, constantidx) = parse_args_rd_constantidx_76354cec(ops)?;
    encode_fli_d(constantidx, rd, ctx)
}
fn parse_fli_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, constantidx) = parse_args_rd_constantidx_76354cec(ops)?;
    encode_fli_h(constantidx, rd, ctx)
}
fn parse_fli_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, constantidx) = parse_args_rd_constantidx_76354cec(ops)?;
    encode_fli_s(constantidx, rd, ctx)
}
fn parse_flt_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_x_op_D::FLT_D;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_31ec5b6a(ops)?;
    encode_f_bin_x_type_d(rs2, rs1, rd, op, ctx)
}
fn parse_flt_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_x_op_H::FLT_H;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_31ec5b6a(ops)?;
    encode_f_bin_x_type_h(rs2, rs1, rd, op, ctx)
}
fn parse_flt_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_op_x_S::FLT_S;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_31ec5b6a(ops)?;
    encode_f_bin_type_x_s(rs2, rs1, rd, op, ctx)
}
fn parse_fltq_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_1b897ed2(ops)?;
    encode_fltq_d(rs2, rs1, rd, ctx)
}
fn parse_fltq_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_1b897ed2(ops)?;
    encode_fltq_h(rs2, rs1, rd, ctx)
}
fn parse_fltq_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_1b897ed2(ops)?;
    encode_fltq_s(rs2, rs1, rd, ctx)
}
fn parse_flw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let width = 4;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_62c7c026(ops)?;
    encode_load_fp(imm, rs1, rd, width, ctx)
}
fn parse_fmadd_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_D::FMADD_D;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_6801910b(ops)?;
    encode_f_madd_type_d(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fmadd_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_H::FMADD_H;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_6801910b(ops)?;
    encode_f_madd_type_h(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fmadd_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_S::FMADD_S;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_6801910b(ops)?;
    encode_f_madd_type_s(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fmax_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_f_op_D::FMAX_D;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_3dca2593(ops)?;
    encode_f_bin_f_type_d(rs2, rs1, rd, op, ctx)
}
fn parse_fmax_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_f_op_H::FMAX_H;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_3dca2593(ops)?;
    encode_f_bin_f_type_h(rs2, rs1, rd, op, ctx)
}
fn parse_fmax_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_op_f_S::FMAX_S;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_3dca2593(ops)?;
    encode_f_bin_type_f_s(rs2, rs1, rd, op, ctx)
}
fn parse_fmaxm_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_7f7b6684(ops)?;
    encode_fmaxm_d(rs2, rs1, rd, ctx)
}
fn parse_fmaxm_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_7f7b6684(ops)?;
    encode_fmaxm_h(rs2, rs1, rd, ctx)
}
fn parse_fmaxm_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_7f7b6684(ops)?;
    encode_fmaxm_s(rs2, rs1, rd, ctx)
}
fn parse_fmin_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_f_op_D::FMIN_D;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_3dca2593(ops)?;
    encode_f_bin_f_type_d(rs2, rs1, rd, op, ctx)
}
fn parse_fmin_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_f_op_H::FMIN_H;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_3dca2593(ops)?;
    encode_f_bin_f_type_h(rs2, rs1, rd, op, ctx)
}
fn parse_fmin_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_op_f_S::FMIN_S;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_3dca2593(ops)?;
    encode_f_bin_type_f_s(rs2, rs1, rd, op, ctx)
}
fn parse_fminm_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_7f7b6684(ops)?;
    encode_fminm_d(rs2, rs1, rd, ctx)
}
fn parse_fminm_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_7f7b6684(ops)?;
    encode_fminm_h(rs2, rs1, rd, ctx)
}
fn parse_fminm_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_7f7b6684(ops)?;
    encode_fminm_s(rs2, rs1, rd, ctx)
}
fn parse_fmsub_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_D::FMSUB_D;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_6801910b(ops)?;
    encode_f_madd_type_d(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fmsub_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_H::FMSUB_H;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_6801910b(ops)?;
    encode_f_madd_type_h(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fmsub_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_S::FMSUB_S;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_6801910b(ops)?;
    encode_f_madd_type_s(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fmul_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_D::FMUL_D;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_fd978100(ops)?;
    encode_f_bin_rm_type_d(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fmul_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_H::FMUL_H;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_fd978100(ops)?;
    encode_f_bin_rm_type_h(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fmul_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_S::FMUL_S;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_fd978100(ops)?;
    encode_f_bin_rm_type_s(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fmv_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_28f85f54(ops)?;
    encode_f_bin_f_type_d(rs, rs, rd, f_bin_f_op_D::FSGNJ_D, ctx)
}
fn parse_fmv_d_x(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_f_op_D::FMV_D_X;
    let (rd, rs1) = parse_args_rd_rs1_62820170(ops)?;
    encode_f_un_f_type_d(rs1, rd, op, ctx)
}
fn parse_fmv_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_28f85f54(ops)?;
    encode_f_bin_f_type_h(rs, rs, rd, f_bin_f_op_H::FSGNJ_H, ctx)
}
fn parse_fmv_h_x(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_f_op_H::FMV_H_X;
    let (rd, rs1) = parse_args_rd_rs1_62820170(ops)?;
    encode_f_un_f_type_h(rs1, rd, op, ctx)
}
fn parse_fmv_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_28f85f54(ops)?;
    encode_f_bin_type_f_s(rs, rs, rd, f_bin_op_f_S::FSGNJ_S, ctx)
}
fn parse_fmv_w_x(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_op_f_S::FMV_W_X;
    let (rd, rs1) = parse_args_rd_rs1_62820170(ops)?;
    encode_f_un_type_f_s(rs1, rd, op, ctx)
}
fn parse_fmv_x_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_x_op_D::FMV_X_D;
    let (rd, rs1) = parse_args_rd_rs1_f6601e89(ops)?;
    encode_f_un_x_type_d(rs1, rd, op, ctx)
}
fn parse_fmv_x_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_x_op_H::FMV_X_H;
    let (rd, rs1) = parse_args_rd_rs1_f6601e89(ops)?;
    encode_f_un_x_type_h(rs1, rd, op, ctx)
}
fn parse_fmv_x_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_op_x_S::FMV_X_W;
    let (rd, rs1) = parse_args_rd_rs1_f6601e89(ops)?;
    encode_f_un_type_x_s(rs1, rd, op, ctx)
}
fn parse_fmvh_x_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_8dddc3aa(ops)?;
    encode_fmvh_x_d(rs1, rd, ctx)
}
fn parse_fmvp_d_x(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_13fdb4bc(ops)?;
    encode_fmvp_d_x(rs2, rs1, rd, ctx)
}
fn parse_fneg_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_28f85f54(ops)?;
    encode_f_bin_f_type_d(rs, rs, rd, f_bin_f_op_D::FSGNJN_D, ctx)
}
fn parse_fneg_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_28f85f54(ops)?;
    encode_f_bin_f_type_h(rs, rs, rd, f_bin_f_op_H::FSGNJN_H, ctx)
}
fn parse_fneg_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_28f85f54(ops)?;
    encode_f_bin_type_f_s(rs, rs, rd, f_bin_op_f_S::FSGNJN_S, ctx)
}
fn parse_fnmadd_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_D::FNMADD_D;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_6801910b(ops)?;
    encode_f_madd_type_d(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fnmadd_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_H::FNMADD_H;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_6801910b(ops)?;
    encode_f_madd_type_h(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fnmadd_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_S::FNMADD_S;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_6801910b(ops)?;
    encode_f_madd_type_s(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fnmsub_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_D::FNMSUB_D;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_6801910b(ops)?;
    encode_f_madd_type_d(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fnmsub_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_H::FNMSUB_H;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_6801910b(ops)?;
    encode_f_madd_type_h(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fnmsub_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_S::FNMSUB_S;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_6801910b(ops)?;
    encode_f_madd_type_s(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_frcsr(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let rd = parse_args_rd_9fb2f24a(ops)?;
    encode_csrreg(fcsr, x0, rd, csrop::CSRRS, ctx)
}
fn parse_frflags(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let rd = parse_args_rd_9fb2f24a(ops)?;
    encode_csrreg(fflags, x0, rd, csrop::CSRRS, ctx)
}
fn parse_fround_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_04351705(ops)?;
    encode_fround_d(rs1, rm, rd, ctx)
}
fn parse_fround_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_04351705(ops)?;
    encode_fround_h(rs1, rm, rd, ctx)
}
fn parse_fround_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_04351705(ops)?;
    encode_fround_s(rs1, rm, rd, ctx)
}
fn parse_froundnx_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_04351705(ops)?;
    encode_froundnx_d(rs1, rm, rd, ctx)
}
fn parse_froundnx_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_04351705(ops)?;
    encode_froundnx_h(rs1, rm, rd, ctx)
}
fn parse_froundnx_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_04351705(ops)?;
    encode_froundnx_s(rs1, rm, rd, ctx)
}
fn parse_frrm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let rd = parse_args_rd_9fb2f24a(ops)?;
    encode_csrreg(frm, x0, rd, csrop::CSRRS, ctx)
}
fn parse_fsb(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let width = 1;
    let (rs2, imm, rs1) = parse_args_rs2_imm_rs1_a59f9d04(ops)?;
    encode_store_fp(imm, rs2, rs1, width, ctx)
}
fn parse_fscsr_case0(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_454bf386(ops)?;
    encode_csrreg(fcsr, rs, rd, csrop::CSRRW, ctx)
}
fn parse_fscsr_case1(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let rs = parse_args_rs_003b9e24(ops)?;
    encode_csrreg(fcsr, rs, x0, csrop::CSRRW, ctx)
}
fn parse_fscsr(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mut alternatives = Alternatives::new(ops);
    if let Some(code) = alternatives.attempt(2, 2, || parse_fscsr_case0(ops, ctx)) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(1, 1, || parse_fscsr_case1(ops, ctx)) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_fsd(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let width = 8;
    let (rs2, imm, rs1) = parse_args_rs2_imm_rs1_a59f9d04(ops)?;
    encode_store_fp(imm, rs2, rs1, width, ctx)
}
fn parse_fsflags_case0(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_454bf386(ops)?;
    encode_csrreg(fflags, rs, rd, csrop::CSRRW, ctx)
}
fn parse_fsflags_case1(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let rs = parse_args_rs_003b9e24(ops)?;
    encode_csrreg(fflags, rs, x0, csrop::CSRRW, ctx)
}
fn parse_fsflags(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mut alternatives = Alternatives::new(ops);
    if let Some(code) = alternatives.attempt(2, 2, || parse_fsflags_case0(ops, ctx)) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(1, 1, || parse_fsflags_case1(ops, ctx)) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_fsflagsi_case0(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, imm) = parse_args_rd_imm_feb34270(ops)?;
    encode_csrimm(fflags, imm, rd, csrop::CSRRW, ctx)
}
fn parse_fsflagsi_case1(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let imm = parse_args_imm_5e2f2948(ops)?;
    encode_csrimm(fflags, imm, x0, csrop::CSRRW, ctx)
}
fn parse_fsflagsi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mut alternatives = Alternatives::new(ops);
    if let Some(code) = alternatives.attempt(2, 2, || parse_fsflagsi_case0(ops, ctx)) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(1, 1, || parse_fsflagsi_case1(ops, ctx)) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_fsgnj_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_f_op_D::FSGNJ_D;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_3dca2593(ops)?;
    encode_f_bin_f_type_d(rs2, rs1, rd, op, ctx)
}
fn parse_fsgnj_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_f_op_H::FSGNJ_H;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_3dca2593(ops)?;
    encode_f_bin_f_type_h(rs2, rs1, rd, op, ctx)
}
fn parse_fsgnj_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_op_f_S::FSGNJ_S;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_3dca2593(ops)?;
    encode_f_bin_type_f_s(rs2, rs1, rd, op, ctx)
}
fn parse_fsgnjn_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_f_op_D::FSGNJN_D;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_3dca2593(ops)?;
    encode_f_bin_f_type_d(rs2, rs1, rd, op, ctx)
}
fn parse_fsgnjn_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_f_op_H::FSGNJN_H;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_3dca2593(ops)?;
    encode_f_bin_f_type_h(rs2, rs1, rd, op, ctx)
}
fn parse_fsgnjn_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_op_f_S::FSGNJN_S;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_3dca2593(ops)?;
    encode_f_bin_type_f_s(rs2, rs1, rd, op, ctx)
}
fn parse_fsgnjx_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_f_op_D::FSGNJX_D;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_3dca2593(ops)?;
    encode_f_bin_f_type_d(rs2, rs1, rd, op, ctx)
}
fn parse_fsgnjx_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_f_op_H::FSGNJX_H;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_3dca2593(ops)?;
    encode_f_bin_f_type_h(rs2, rs1, rd, op, ctx)
}
fn parse_fsgnjx_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_op_f_S::FSGNJX_S;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_3dca2593(ops)?;
    encode_f_bin_type_f_s(rs2, rs1, rd, op, ctx)
}
fn parse_fsh(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let width = 2;
    let (rs2, imm, rs1) = parse_args_rs2_imm_rs1_a59f9d04(ops)?;
    encode_store_fp(imm, rs2, rs1, width, ctx)
}
fn parse_fsqrt_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_ff_op_D::FSQRT_D;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_873dbf7f(ops)?;
    encode_f_un_rm_ff_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fsqrt_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_ff_op_H::FSQRT_H;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_873dbf7f(ops)?;
    encode_f_un_rm_ff_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fsqrt_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_873dbf7f(ops)?;
    encode_f_un_rm_ff_type_s(rs1, rm, rd, f_un_rm_ff_op_S::FSQRT_S, ctx)
}
fn parse_fsrm_case0(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_454bf386(ops)?;
    encode_csrreg(frm, rs, rd, csrop::CSRRW, ctx)
}
fn parse_fsrm_case1(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let rs = parse_args_rs_003b9e24(ops)?;
    encode_csrreg(frm, rs, x0, csrop::CSRRW, ctx)
}
fn parse_fsrm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mut alternatives = Alternatives::new(ops);
    if let Some(code) = alternatives.attempt(2, 2, || parse_fsrm_case0(ops, ctx)) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(1, 1, || parse_fsrm_case1(ops, ctx)) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_fsrmi_case0(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, imm) = parse_args_rd_imm_feb34270(ops)?;
    encode_csrimm(frm, imm, rd, csrop::CSRRW, ctx)
}
fn parse_fsrmi_case1(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let imm = parse_args_imm_5e2f2948(ops)?;
    encode_csrimm(frm, imm, x0, csrop::CSRRW, ctx)
}
fn parse_fsrmi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mut alternatives = Alternatives::new(ops);
    if let Some(code) = alternatives.attempt(2, 2, || parse_fsrmi_case0(ops, ctx)) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(1, 1, || parse_fsrmi_case1(ops, ctx)) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_fsub_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_D::FSUB_D;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_fd978100(ops)?;
    encode_f_bin_rm_type_d(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fsub_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_H::FSUB_H;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_fd978100(ops)?;
    encode_f_bin_rm_type_h(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fsub_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_S::FSUB_S;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_fd978100(ops)?;
    encode_f_bin_rm_type_s(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fsw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let width = 4;
    let (rs2, imm, rs1) = parse_args_rs2_imm_rs1_a59f9d04(ops)?;
    encode_store_fp(imm, rs2, rs1, width, ctx)
}
fn parse_hfence_gvma(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rs1, rs2) = parse_args_rs1_rs2_809d123e(ops)?;
    encode_hfence_gvma(rs1, rs2, ctx)
}
fn parse_hfence_vvma(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rs1, rs2) = parse_args_rs1_rs2_809d123e(ops)?;
    encode_hfence_vvma(rs1, rs2, ctx)
}
fn parse_hinval_gvma(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rs1, rs2) = parse_args_rs1_rs2_809d123e(ops)?;
    encode_hinval_gvma(rs1, rs2, ctx)
}
fn parse_hinval_vvma(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rs1, rs2) = parse_args_rs1_rs2_809d123e(ops)?;
    encode_hinval_vvma(rs1, rs2, ctx)
}
fn parse_hlv_b(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let op = hlvop::HLV;
    let width = 1;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlv_bu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let op = hlvop::HLV;
    let width = 1;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlv_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let op = hlvop::HLV;
    let width = 8;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlv_du(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let op = hlvop::HLV;
    let width = 8;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlv_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let op = hlvop::HLV;
    let width = 2;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlv_hu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let op = hlvop::HLV;
    let width = 2;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlv_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let op = hlvop::HLV;
    let width = 4;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlv_wu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let op = hlvop::HLV;
    let width = 4;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlvx_b(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let op = hlvop::HLVX;
    let width = 1;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlvx_bu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let op = hlvop::HLVX;
    let width = 1;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlvx_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let op = hlvop::HLVX;
    let width = 8;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlvx_du(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let op = hlvop::HLVX;
    let width = 8;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlvx_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let op = hlvop::HLVX;
    let width = 2;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlvx_hu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let op = hlvop::HLVX;
    let width = 2;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlvx_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let op = hlvop::HLVX;
    let width = 4;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlvx_wu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let op = hlvop::HLVX;
    let width = 4;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hsv_b(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let width = 1;
    let (rs2, rs1) = parse_args_rs2_rs1_bd142751(ops)?;
    encode_hsv(width, rs1, rs2, ctx)
}
fn parse_hsv_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let width = 8;
    let (rs2, rs1) = parse_args_rs2_rs1_bd142751(ops)?;
    encode_hsv(width, rs1, rs2, ctx)
}
fn parse_hsv_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let width = 2;
    let (rs2, rs1) = parse_args_rs2_rs1_bd142751(ops)?;
    encode_hsv(width, rs1, rs2, ctx)
}
fn parse_hsv_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let width = 4;
    let (rs2, rs1) = parse_args_rs2_rs1_bd142751(ops)?;
    encode_hsv(width, rs1, rs2, ctx)
}
fn parse_illegal(ops: &Operands) -> crate::Result<u32> {
    let s = parse_args_s_d84847c2(ops)?;
    encode_illegal(s)
}
fn parse_j(ops: &Operands, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let imm = parse_args_imm_179c5911(ops, l)?;
    encode_jal(imm, x0)
}
fn parse_jal(ops: &Operands) -> crate::Result<u32> {
    let (rd, imm) = parse_args_rd_imm_f5736ba9(ops)?;
    encode_jal(imm, rd)
}
fn parse_jalr(ops: &Operands) -> crate::Result<u32> {
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_1a92ae4b(ops)?;
    encode_jalr(imm, rs1, rd)
}
fn parse_jr(ops: &Operands) -> crate::Result<u32> {
    let (imm, rs1) = parse_args_imm_rs1_2a0df1db(ops)?;
    encode_jalr(imm, rs1, x0)
}
fn parse_lb(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let width = 1;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_2fa497ac(ops)?;
    encode_load(imm, rs1, rd, is_unsigned, width, ctx)
}
fn parse_lbu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let width = 1;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_2fa497ac(ops)?;
    encode_load(imm, rs1, rd, is_unsigned, width, ctx)
}
fn parse_ld(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let width = 8;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_2fa497ac(ops)?;
    encode_load(imm, rs1, rd, is_unsigned, width, ctx)
}
fn parse_ldu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let width = 8;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_2fa497ac(ops)?;
    encode_load(imm, rs1, rd, is_unsigned, width, ctx)
}
fn parse_lh(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let width = 2;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_2fa497ac(ops)?;
    encode_load(imm, rs1, rd, is_unsigned, width, ctx)
}
fn parse_lhu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let width = 2;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_2fa497ac(ops)?;
    encode_load(imm, rs1, rd, is_unsigned, width, ctx)
}
fn parse_lpad(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let lpl = parse_args_lpl_39aa76e8(ops)?;
    encode_lpad(lpl, ctx)
}
fn parse_lr_b(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 1;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_b_aq(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 1;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_b_aqrl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 1;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_b_rl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 1;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 8;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_d_aq(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 8;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_d_aqrl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 8;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_d_rl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 8;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 2;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_h_aq(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 2;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_h_aqrl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 2;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_h_rl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 2;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 4;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_w_aq(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 4;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_w_aqrl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 4;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_w_rl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 4;
    let (rd, rs1) = parse_args_rd_rs1_fddb14ad(ops)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lui(ops: &Operands) -> crate::Result<u32> {
    let op = uop::LUI;
    let (rd, imm) = parse_args_rd_imm_f1865add(ops)?;
    encode_utype(imm, rd, op)
}
fn parse_lw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let width = 4;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_2fa497ac(ops)?;
    encode_load(imm, rs1, rd, is_unsigned, width, ctx)
}
fn parse_lwu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let width = 4;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_2fa497ac(ops)?;
    encode_load(imm, rs1, rd, is_unsigned, width, ctx)
}
fn parse_lxb(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_UNSCALED;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxbu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_UNSCALED;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxd(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_UNSCALED;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxdu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_UNSCALED;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxh(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_UNSCALED;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxhu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_UNSCALED;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxsb(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_SCALED;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxsbu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_SCALED;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxsd(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_SCALED;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxsdu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_SCALED;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxsh(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_SCALED;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxshu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_SCALED;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxsuwb(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_SCALED_UW;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxsuwbu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_SCALED_UW;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxsuwd(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_SCALED_UW;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxsuwdu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_SCALED_UW;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxsuwh(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_SCALED_UW;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxsuwhu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_SCALED_UW;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxsuww(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_SCALED_UW;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxsuwwu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_SCALED_UW;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxsw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_SCALED;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxswu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_SCALED;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_UNSCALED;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_lxwu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_UNSCALED;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_18608b5d(ops)?;
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }

    encode_zilx_load(mode, rs2, rs1, is_unsigned, width, rd, ctx)
}
fn parse_max(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbb::MAX;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zbb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_maxu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbb::MAXU;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zbb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_min(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbb::MIN;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zbb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_minu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbb::MINU;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zbb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_mop_r_0(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b00000);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_1(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b00001);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_10(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b01010);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_11(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b01011);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_12(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b01100);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_13(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b01101);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_14(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b01110);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_15(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b01111);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_16(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b10000);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_17(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b10001);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_18(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b10010);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_19(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b10011);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_2(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b00010);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_20(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b10100);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_21(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b10101);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_22(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b10110);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_23(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b10111);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_24(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b11000);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_25(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b11001);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_26(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b11010);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_27(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b11011);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_28(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b11100);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_29(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b11101);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_3(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b00011);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_30(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b11110);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_31(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b11111);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_4(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b00100);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_5(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b00101);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_6(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b00110);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_7(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b00111);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_8(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b01000);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_9(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b01001);
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_rr_0(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b000);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zimop_mop_rr(mop, rs2, rs1, rd, ctx)
}
fn parse_mop_rr_1(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b001);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zimop_mop_rr(mop, rs2, rs1, rd, ctx)
}
fn parse_mop_rr_2(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b010);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zimop_mop_rr(mop, rs2, rs1, rd, ctx)
}
fn parse_mop_rr_3(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b011);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zimop_mop_rr(mop, rs2, rs1, rd, ctx)
}
fn parse_mop_rr_4(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b100);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zimop_mop_rr(mop, rs2, rs1, rd, ctx)
}
fn parse_mop_rr_5(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b101);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zimop_mop_rr(mop, rs2, rs1, rd, ctx)
}
fn parse_mop_rr_6(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b110);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zimop_mop_rr(mop, rs2, rs1, rd, ctx)
}
fn parse_mop_rr_7(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b111);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zimop_mop_rr(mop, rs2, rs1, rd, ctx)
}
fn parse_mret(ops: &Operands) -> crate::Result<u32> {
    ops.expect_arity(0, 0)?;
    encode_mret()
}
fn parse_mul(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mul_op = mul_op {
        result_part: VectorHalf::Low,
        signed_rs1: Signedness::Signed,
        signed_rs2: Signedness::Signed,
    };
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_mul(rs2, rs1, rd, mul_op, ctx)
}
fn parse_mulh(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mul_op = mul_op {
        result_part: VectorHalf::High,
        signed_rs1: Signedness::Signed,
        signed_rs2: Signedness::Signed,
    };
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_mul(rs2, rs1, rd, mul_op, ctx)
}
fn parse_mulhsu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mul_op = mul_op {
        result_part: VectorHalf::High,
        signed_rs1: Signedness::Signed,
        signed_rs2: Signedness::Unsigned,
    };
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_mul(rs2, rs1, rd, mul_op, ctx)
}
fn parse_mulhu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mul_op = mul_op {
        result_part: VectorHalf::High,
        signed_rs1: Signedness::Unsigned,
        signed_rs2: Signedness::Unsigned,
    };
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_mul(rs2, rs1, rd, mul_op, ctx)
}
fn parse_mulw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_mulw(rs2, rs1, rd, ctx)
}
fn parse_mv(ops: &Operands) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_454bf386(ops)?;
    encode_itype(BitVector::<12>::new_safe(0b000000000000), rs, rd, iop::ADDI)
}
fn parse_neg(ops: &Operands) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_454bf386(ops)?;
    encode_rtype(rs, x0, rd, rop::SUB)
}
fn parse_negw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_454bf386(ops)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_rtypew(x0, rs, rd, ropw::SUBW, ctx)
}
fn parse_nop(ops: &Operands) -> crate::Result<u32> {
    ops.expect_arity(0, 0)?;
    encode_itype(BitVector::<12>::new_safe(0b000000000000), x0, x0, iop::ADDI)
}
fn parse_not(ops: &Operands) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_454bf386(ops)?;
    encode_itype(BitVector::<12>::new_safe(0b111111111111), rs, rd, iop::XORI)
}
fn parse_ntl_all(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = ntl_type::NTL_ALL;
    ops.expect_arity(0, 0)?;
    encode_ntl(op, ctx)
}
fn parse_ntl_p1(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = ntl_type::NTL_P1;
    ops.expect_arity(0, 0)?;
    encode_ntl(op, ctx)
}
fn parse_ntl_pall(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = ntl_type::NTL_PALL;
    ops.expect_arity(0, 0)?;
    encode_ntl(op, ctx)
}
fn parse_ntl_s1(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = ntl_type::NTL_S1;
    ops.expect_arity(0, 0)?;
    encode_ntl(op, ctx)
}
fn parse_or(ops: &Operands) -> crate::Result<u32> {
    let op = rop::OR;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_rtype(rs2, rs1, rd, op)
}
fn parse_orc_b(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_orcb(rs1, rd, ctx)
}
fn parse_ori(ops: &Operands) -> crate::Result<u32> {
    let op = iop::ORI;
    let (rd, rs1, imm) = parse_args_rd_rs1_imm_b82337d1(ops)?;
    encode_itype(imm, rs1, rd, op)
}
fn parse_orn(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbb::ORN;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zbb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_pack(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbkb::PACK;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zbkb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_packh(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbkb::PACKH;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zbkb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_packw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zbkb_packw(rs2, rs1, rd, ctx)
}
fn parse_pause(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    ops.expect_arity(0, 0)?;
    encode_pause(ctx)
}
fn parse_prefetch_i(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let cbop = cbop_zicbop::PREFETCH_I;
    let (offset, rs1) = parse_args_offset_rs1_9dac983c(ops)?;
    encode_zicbop(cbop, rs1, offset, ctx)
}
fn parse_prefetch_r(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let cbop = cbop_zicbop::PREFETCH_R;
    let (offset, rs1) = parse_args_offset_rs1_9dac983c(ops)?;
    encode_zicbop(cbop, rs1, offset, ctx)
}
fn parse_prefetch_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let cbop = cbop_zicbop::PREFETCH_W;
    let (offset, rs1) = parse_args_offset_rs1_9dac983c(ops)?;
    encode_zicbop(cbop, rs1, offset, ctx)
}
fn parse_rem(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_rem(rs2, rs1, rd, is_unsigned, ctx)
}
fn parse_remu(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_rem(rs2, rs1, rd, is_unsigned, ctx)
}
fn parse_remuw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_remw(rs2, rs1, rd, is_unsigned, ctx)
}
fn parse_remw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_remw(rs2, rs1, rd, is_unsigned, ctx)
}
fn parse_ret(ops: &Operands) -> crate::Result<u32> {
    ops.expect_arity(0, 0)?;
    encode_jalr(BitVector::<12>::new_safe(0b000000000000), x1, x0)
}
fn parse_rev8(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_rev8(rs1, rd, ctx)
}
fn parse_rol(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbb::ROL;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zbb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_rolw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = bropw_zbb::ROLW;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zbb_rtypew(rs2, rs1, rd, op, ctx)
}
fn parse_ror(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbb::ROR;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zbb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_rori(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_5cdaab8a(ops)?;
    encode_rori(shamt, rs1, rd, ctx)
}
fn parse_roriw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_d8dbb5ae(ops)?;
    encode_roriw(shamt, rs1, rd, ctx)
}
fn parse_rorw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = bropw_zbb::RORW;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zbb_rtypew(rs2, rs1, rd, op, ctx)
}
fn parse_sb(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let width = 1;
    let (rs2, imm, rs1) = parse_args_rs2_imm_rs1_d4ff4e0c(ops)?;
    encode_store(imm, rs2, rs1, width, ctx)
}
fn parse_sc_b(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_b_aq(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_b_aqrl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_b_rl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_d_aq(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_d_aqrl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_d_rl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_h_aq(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_h_aqrl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_h_rl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_w_aq(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_w_aqrl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_w_rl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_80e21641(ops)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sd(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let width = 8;
    let (rs2, imm, rs1) = parse_args_rs2_imm_rs1_d4ff4e0c(ops)?;
    encode_store(imm, rs2, rs1, width, ctx)
}
fn parse_seqz(ops: &Operands) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_454bf386(ops)?;
    encode_itype(
        BitVector::<12>::new_safe(0b000000000001),
        rs,
        rd,
        iop::SLTIU,
    )
}
fn parse_sext_b(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = extop_zbb::SEXTB;
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zbb_extop(rs1, rd, op, ctx)
}
fn parse_sext_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = extop_zbb::SEXTH;
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zbb_extop(rs1, rd, op, ctx)
}
fn parse_sext_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_addiw(BitVector::<12>::new_safe(0b000000000000), rs1, rd, ctx)
}
fn parse_sfence_inval_ir(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    ops.expect_arity(0, 0)?;
    encode_sfence_inval_ir(ctx)
}
fn parse_sfence_vma(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rs1, rs2) = parse_args_rs1_rs2_809d123e(ops)?;
    encode_sfence_vma(rs1, rs2, ctx)
}
fn parse_sfence_w_inval(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    ops.expect_arity(0, 0)?;
    encode_sfence_w_inval(ctx)
}
fn parse_sgtz(ops: &Operands) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_454bf386(ops)?;
    encode_rtype(rs, x0, rd, rop::SLT)
}
fn parse_sh(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let width = 2;
    let (rs2, imm, rs1) = parse_args_rs2_imm_rs1_d4ff4e0c(ops)?;
    encode_store(imm, rs2, rs1, width, ctx)
}
fn parse_sh1add(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let shamt = BitVector::<2>::new(0b01);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zba_rtype(rs2, rs1, rd, shamt, ctx)
}
fn parse_sh1add_uw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let shamt = BitVector::<2>::new(0b01);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zba_rtypeuw(rs2, rs1, rd, shamt, ctx)
}
fn parse_sh2add(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let shamt = BitVector::<2>::new(0b10);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zba_rtype(rs2, rs1, rd, shamt, ctx)
}
fn parse_sh2add_uw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let shamt = BitVector::<2>::new(0b10);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zba_rtypeuw(rs2, rs1, rd, shamt, ctx)
}
fn parse_sh3add(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let shamt = BitVector::<2>::new(0b11);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zba_rtype(rs2, rs1, rd, shamt, ctx)
}
fn parse_sh3add_uw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let shamt = BitVector::<2>::new(0b11);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zba_rtypeuw(rs2, rs1, rd, shamt, ctx)
}
fn parse_sha256sig0(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_sha256sig0(rs1, rd, ctx)
}
fn parse_sha256sig1(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_sha256sig1(rs1, rd, ctx)
}
fn parse_sha256sum0(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_sha256sum0(rs1, rd, ctx)
}
fn parse_sha256sum1(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_sha256sum1(rs1, rd, ctx)
}
fn parse_sha512sig0(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_sha512sig0(rs1, rd, ctx)
}
fn parse_sha512sig0h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_sha512sig0h(rs2, rs1, rd, ctx)
}
fn parse_sha512sig0l(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_sha512sig0l(rs2, rs1, rd, ctx)
}
fn parse_sha512sig1(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_sha512sig1(rs1, rd, ctx)
}
fn parse_sha512sig1h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_sha512sig1h(rs2, rs1, rd, ctx)
}
fn parse_sha512sig1l(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_sha512sig1l(rs2, rs1, rd, ctx)
}
fn parse_sha512sum0(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_sha512sum0(rs1, rd, ctx)
}
fn parse_sha512sum0r(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_sha512sum0r(rs2, rs1, rd, ctx)
}
fn parse_sha512sum1(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_sha512sum1(rs1, rd, ctx)
}
fn parse_sha512sum1r(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_sha512sum1r(rs2, rs1, rd, ctx)
}
fn parse_sinval_vma(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rs1, rs2) = parse_args_rs1_rs2_809d123e(ops)?;
    encode_sinval_vma(rs1, rs2, ctx)
}
fn parse_sll(ops: &Operands) -> crate::Result<u32> {
    let op = rop::SLL;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_rtype(rs2, rs1, rd, op)
}
fn parse_slli(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = sop::SLLI;
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_5cdaab8a(ops)?;
    encode_shiftiop(shamt, rs1, rd, op, ctx)
}
fn parse_slli_uw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_5cdaab8a(ops)?;
    encode_slliuw(shamt, rs1, rd, ctx)
}
fn parse_slliw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = sopw::SLLIW;
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_d8dbb5ae(ops)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_shiftiwop(shamt, rs1, rd, op, ctx)
}
fn parse_sllw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = ropw::SLLW;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_rtypew(rs2, rs1, rd, op, ctx)
}
fn parse_slt(ops: &Operands) -> crate::Result<u32> {
    let op = rop::SLT;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_rtype(rs2, rs1, rd, op)
}
fn parse_slti(ops: &Operands) -> crate::Result<u32> {
    let op = iop::SLTI;
    let (rd, rs1, imm) = parse_args_rd_rs1_imm_b82337d1(ops)?;
    encode_itype(imm, rs1, rd, op)
}
fn parse_sltiu(ops: &Operands) -> crate::Result<u32> {
    let op = iop::SLTIU;
    let (rd, rs1, imm) = parse_args_rd_rs1_imm_b82337d1(ops)?;
    encode_itype(imm, rs1, rd, op)
}
fn parse_sltu(ops: &Operands) -> crate::Result<u32> {
    let op = rop::SLTU;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_rtype(rs2, rs1, rd, op)
}
fn parse_sltz(ops: &Operands) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_454bf386(ops)?;
    encode_rtype(x0, rs, rd, rop::SLT)
}
fn parse_sm3p0(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_sm3p0(rs1, rd, ctx)
}
fn parse_sm3p1(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_sm3p1(rs1, rd, ctx)
}
fn parse_sm4ed(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2, bs) = parse_args_rd_rs1_rs2_bs_393be7a4(ops)?;
    encode_sm4ed(bs, rs2, rs1, rd, ctx)
}
fn parse_sm4ks(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2, bs) = parse_args_rd_rs1_rs2_bs_393be7a4(ops)?;
    encode_sm4ks(bs, rs2, rs1, rd, ctx)
}
fn parse_snez(ops: &Operands) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_454bf386(ops)?;
    encode_rtype(x0, rs, rd, rop::SLTU)
}
fn parse_sra(ops: &Operands) -> crate::Result<u32> {
    let op = rop::SRA;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_rtype(rs2, rs1, rd, op)
}
fn parse_srai(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = sop::SRAI;
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_5cdaab8a(ops)?;
    encode_shiftiop(shamt, rs1, rd, op, ctx)
}
fn parse_sraiw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = sopw::SRAIW;
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_d8dbb5ae(ops)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_shiftiwop(shamt, rs1, rd, op, ctx)
}
fn parse_sraw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = ropw::SRAW;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_rtypew(rs2, rs1, rd, op, ctx)
}
fn parse_sret(ops: &Operands) -> crate::Result<u32> {
    ops.expect_arity(0, 0)?;
    encode_sret()
}
fn parse_srl(ops: &Operands) -> crate::Result<u32> {
    let op = rop::SRL;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_rtype(rs2, rs1, rd, op)
}
fn parse_srli(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = sop::SRLI;
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_5cdaab8a(ops)?;
    encode_shiftiop(shamt, rs1, rd, op, ctx)
}
fn parse_srliw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = sopw::SRLIW;
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_d8dbb5ae(ops)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_shiftiwop(shamt, rs1, rd, op, ctx)
}
fn parse_srlw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = ropw::SRLW;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_rtypew(rs2, rs1, rd, op, ctx)
}
fn parse_ssamoswap_b(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_550c2a97(ops)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_b_aq(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_550c2a97(ops)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_b_aqrl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_550c2a97(ops)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_b_rl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_550c2a97(ops)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_d(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_550c2a97(ops)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_d_aq(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_550c2a97(ops)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_d_aqrl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_550c2a97(ops)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_d_rl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_550c2a97(ops)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_550c2a97(ops)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_h_aq(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_550c2a97(ops)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_h_aqrl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_550c2a97(ops)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_h_rl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_550c2a97(ops)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_550c2a97(ops)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_w_aq(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_550c2a97(ops)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_w_aqrl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_550c2a97(ops)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_w_rl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_550c2a97(ops)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sspopchk(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let rs1 = parse_args_rs1_b947023a(ops)?;
    encode_sspopchk(rs1, ctx)
}
fn parse_sspush(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let rs2 = parse_args_rs2_6c57874a(ops)?;
    encode_sspush(rs2, ctx)
}
fn parse_ssrdp(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let rd = parse_args_rd_9fb2f24a(ops)?;
    encode_ssrdp(rd, ctx)
}
fn parse_sub(ops: &Operands) -> crate::Result<u32> {
    let op = rop::SUB;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_rtype(rs2, rs1, rd, op)
}
fn parse_subw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = ropw::SUBW;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_rtypew(rs2, rs1, rd, op, ctx)
}
fn parse_sw(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let width = 4;
    let (rs2, imm, rs1) = parse_args_rs2_imm_rs1_d4ff4e0c(ops)?;
    encode_store(imm, rs2, rs1, width, ctx)
}
fn parse_unzip(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_unzip(rs1, rd, ctx)
}
fn parse_vaadd_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VAADD;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vaadd_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VAADD;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vaaddu_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VAADDU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vaaddu_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VAADDU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vabd_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvabd_vabd_func6::VABD;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_zvabd_vv(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vabd_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvabd_vabd_func6::VABD;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_zvabd_vx(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vabdu_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvabd_vabd_func6::VABDU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_zvabd_vv(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vabdu_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvabd_vabd_func6::VABDU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_zvabd_vx(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vadc_vim(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vimsfunct6::VIMS_VADC;
    let (vd, vs2, simm) = parse_args_vd_vs2_simm_e52cb8ab(ops)?;
    encode_vimstype(funct6, vs2, simm, vd, ctx)
}
fn parse_vadc_vvm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvmsfunct6::VVMS_VADC;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_c01ea81e(ops)?;
    encode_vvmstype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vadc_vxm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxmsfunct6::VXMS_VADC;
    let (vd, vs2, rs1) = parse_args_vd_vs2_rs1_81f42c2e(ops)?;
    encode_vxmstype(funct6, vs2, rs1, vd, ctx)
}
fn parse_vadd_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VADD;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_bd369ddf(ops)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vadd_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VADD;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vadd_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VADD;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vaesdf_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vaesdf_funct6::ZVK_VAESDF_VS;
    let (vd, vs2) = parse_args_vd_vs2_1134c07a(ops)?;
    encode_vaesdf(funct6, vs2, vd, ctx)
}
fn parse_vaesdf_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vaesdf_funct6::ZVK_VAESDF_VV;
    let (vd, vs2) = parse_args_vd_vs2_1134c07a(ops)?;
    encode_vaesdf(funct6, vs2, vd, ctx)
}
fn parse_vaesdm_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vaesdm_funct6::ZVK_VAESDM_VS;
    let (vd, vs2) = parse_args_vd_vs2_1134c07a(ops)?;
    encode_vaesdm(funct6, vs2, vd, ctx)
}
fn parse_vaesdm_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vaesdm_funct6::ZVK_VAESDM_VV;
    let (vd, vs2) = parse_args_vd_vs2_1134c07a(ops)?;
    encode_vaesdm(funct6, vs2, vd, ctx)
}
fn parse_vaesef_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vaesef_funct6::ZVK_VAESEF_VS;
    let (vd, vs2) = parse_args_vd_vs2_1134c07a(ops)?;
    encode_vaesef(funct6, vs2, vd, ctx)
}
fn parse_vaesef_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vaesef_funct6::ZVK_VAESEF_VV;
    let (vd, vs2) = parse_args_vd_vs2_1134c07a(ops)?;
    encode_vaesef(funct6, vs2, vd, ctx)
}
fn parse_vaesem_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vaesem_funct6::ZVK_VAESEM_VS;
    let (vd, vs2) = parse_args_vd_vs2_1134c07a(ops)?;
    encode_vaesem(funct6, vs2, vd, ctx)
}
fn parse_vaesem_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vaesem_funct6::ZVK_VAESEM_VV;
    let (vd, vs2) = parse_args_vd_vs2_1134c07a(ops)?;
    encode_vaesem(funct6, vs2, vd, ctx)
}
fn parse_vaeskf1_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, rnd) = parse_args_vd_vs2_rnd_bc252946(ops)?;
    encode_vaeskf1_vi(vs2, rnd, vd, ctx)
}
fn parse_vaeskf2_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, rnd) = parse_args_vd_vs2_rnd_bc252946(ops)?;
    encode_vaeskf2_vi(vs2, rnd, vd, ctx)
}
fn parse_vaesz_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2) = parse_args_vd_vs2_1134c07a(ops)?;
    encode_vaesz_vs(vs2, vd, ctx)
}
fn parse_vand_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VAND;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_bd369ddf(ops)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vand_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VAND;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vand_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VAND;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vandn_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vandn_vv(vm, vs1, vs2, vd, ctx)
}
fn parse_vandn_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vandn_vx(vm, vs2, rs1, vd, ctx)
}
fn parse_vasub_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VASUB;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vasub_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VASUB;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vasubu_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VASUBU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vasubu_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VASUBU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vbrev_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vbrev_v(vm, vs2, vd, ctx)
}
fn parse_vbrev8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vbrev8_v(vm, vs2, vd, ctx)
}
fn parse_vclmul_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vclmul_vv(vm, vs2, vs1, vd, ctx)
}
fn parse_vclmul_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vclmul_vx(vm, vs2, rs1, vd, ctx)
}
fn parse_vclmulh_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vclmulh_vv(vm, vs2, vs1, vd, ctx)
}
fn parse_vclmulh_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vclmulh_vx(vm, vs2, rs1, vd, ctx)
}
fn parse_vclz_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vclz_v(vm, vs2, vd, ctx)
}
fn parse_vcompress_vm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2bd32ef2(ops)?;
    encode_mvvcompress(vs2, vs1, vd, ctx)
}
fn parse_vcpop_m(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, vs2, vm) = parse_args_rd_vs2_vm_ad162a6e(ops)?;
    encode_vcpop_m(vm, vs2, rd, ctx)
}
fn parse_vcpop_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vcpop_v(vm, vs2, vd, ctx)
}
fn parse_vctz_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vctz_v(vm, vs2, vd, ctx)
}
fn parse_vdiv_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VDIV;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vdiv_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VDIV;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vdivu_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VDIVU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vdivu_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VDIVU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfabs_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs, vm) = parse_args_vd_vs_vm_6742ae50(ops)?;
    encode_fvvtype(fvvfunct6::FVV_VSGNJX, vm, vs, vs, vd, ctx)
}
fn parse_vfadd_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VADD;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfadd_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvfunct6::FVV_VADD;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_fvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfclass_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfunary1 = vfunary1::FVV_VCLASS;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfunary1(vm, vs2, vfunary1, vd, ctx)
}
fn parse_vfcvt_f_x_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfunary0 = vfunary0::FV_CVT_F_X;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfunary0(vm, vs2, vfunary0, vd, ctx)
}
fn parse_vfcvt_f_xu_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfunary0 = vfunary0::FV_CVT_F_XU;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfunary0(vm, vs2, vfunary0, vd, ctx)
}
fn parse_vfcvt_rtz_x_f_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfunary0 = vfunary0::FV_CVT_RTZ_X_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfunary0(vm, vs2, vfunary0, vd, ctx)
}
fn parse_vfcvt_rtz_xu_f_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfunary0 = vfunary0::FV_CVT_RTZ_XU_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfunary0(vm, vs2, vfunary0, vd, ctx)
}
fn parse_vfcvt_x_f_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfunary0 = vfunary0::FV_CVT_X_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfunary0(vm, vs2, vfunary0, vd, ctx)
}
fn parse_vfcvt_xu_f_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfunary0 = vfunary0::FV_CVT_XU_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfunary0(vm, vs2, vfunary0, vd, ctx)
}
fn parse_vfdiv_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VDIV;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfdiv_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvfunct6::FVV_VDIV;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_fvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfirst_m(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, vs2, vm) = parse_args_rd_vs2_vm_ad162a6e(ops)?;
    encode_vfirst_m(vm, vs2, rd, ctx)
}
fn parse_vfmacc_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmafunct6::VF_VMACC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_06827ae0(ops)?;
    encode_fvfmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfmacc_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmafunct6::FVV_VMACC;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_44f2c958(ops)?;
    encode_fvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfmadd_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmafunct6::VF_VMADD;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_06827ae0(ops)?;
    encode_fvfmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfmadd_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmafunct6::FVV_VMADD;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_44f2c958(ops)?;
    encode_fvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfmax_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VMAX;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfmax_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvfunct6::FVV_VMAX;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_fvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfmerge_vfm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, rs1) = parse_args_vd_vs2_rs1_bebf651e(ops)?;
    encode_vfmerge(vs2, rs1, vd, ctx)
}
fn parse_vfmin_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VMIN;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfmin_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvfunct6::FVV_VMIN;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_fvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfmsac_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmafunct6::VF_VMSAC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_06827ae0(ops)?;
    encode_fvfmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfmsac_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmafunct6::FVV_VMSAC;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_44f2c958(ops)?;
    encode_fvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfmsub_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmafunct6::VF_VMSUB;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_06827ae0(ops)?;
    encode_fvfmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfmsub_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmafunct6::FVV_VMSUB;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_44f2c958(ops)?;
    encode_fvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfmul_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VMUL;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfmul_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvfunct6::FVV_VMUL;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_fvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfmv_f_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, vs2) = parse_args_rd_vs2_edc89752(ops)?;
    encode_vfmvfs(vs2, rd, ctx)
}
fn parse_vfmv_s_f(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, rs1) = parse_args_vd_rs1_f67a9932(ops)?;
    encode_vfmvsf(rs1, vd, ctx)
}
fn parse_vfmv_v_f(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, rs1) = parse_args_vd_rs1_f67a9932(ops)?;
    encode_vfmv(rs1, vd, ctx)
}
fn parse_vfncvt_f_f_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfnunary0 = vfnunary0::FNV_CVT_F_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfnunary0(vm, vs2, vfnunary0, vd, ctx)
}
fn parse_vfncvt_f_x_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfnunary0 = vfnunary0::FNV_CVT_F_X;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfnunary0(vm, vs2, vfnunary0, vd, ctx)
}
fn parse_vfncvt_f_xu_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfnunary0 = vfnunary0::FNV_CVT_F_XU;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfnunary0(vm, vs2, vfnunary0, vd, ctx)
}
fn parse_vfncvt_rod_f_f_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfnunary0 = vfnunary0::FNV_CVT_ROD_F_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfnunary0(vm, vs2, vfnunary0, vd, ctx)
}
fn parse_vfncvt_rtz_x_f_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfnunary0 = vfnunary0::FNV_CVT_RTZ_X_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfnunary0(vm, vs2, vfnunary0, vd, ctx)
}
fn parse_vfncvt_rtz_xu_f_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfnunary0 = vfnunary0::FNV_CVT_RTZ_XU_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfnunary0(vm, vs2, vfnunary0, vd, ctx)
}
fn parse_vfncvt_x_f_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfnunary0 = vfnunary0::FNV_CVT_X_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfnunary0(vm, vs2, vfnunary0, vd, ctx)
}
fn parse_vfncvt_xu_f_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfnunary0 = vfnunary0::FNV_CVT_XU_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfnunary0(vm, vs2, vfnunary0, vd, ctx)
}
fn parse_vfncvtbf16_f_f_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfncvtbf16_f_f_w(vm, vs2, vd, ctx)
}
fn parse_vfneg_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs, vm) = parse_args_vd_vs_vm_6742ae50(ops)?;
    encode_fvvtype(fvvfunct6::FVV_VSGNJN, vm, vs, vs, vd, ctx)
}
fn parse_vfnmacc_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmafunct6::VF_VNMACC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_06827ae0(ops)?;
    encode_fvfmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfnmacc_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmafunct6::FVV_VNMACC;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_44f2c958(ops)?;
    encode_fvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfnmadd_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmafunct6::VF_VNMADD;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_06827ae0(ops)?;
    encode_fvfmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfnmadd_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmafunct6::FVV_VNMADD;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_44f2c958(ops)?;
    encode_fvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfnmsac_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmafunct6::VF_VNMSAC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_06827ae0(ops)?;
    encode_fvfmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfnmsac_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmafunct6::FVV_VNMSAC;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_44f2c958(ops)?;
    encode_fvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfnmsub_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmafunct6::VF_VNMSUB;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_06827ae0(ops)?;
    encode_fvfmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfnmsub_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmafunct6::FVV_VNMSUB;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_44f2c958(ops)?;
    encode_fvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfrdiv_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VRDIV;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfrec7_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfunary1 = vfunary1::FVV_VREC7;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfunary1(vm, vs2, vfunary1, vd, ctx)
}
fn parse_vfredmax_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rfvvfunct6::FVV_VFREDMAX;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_rfvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfredmin_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rfvvfunct6::FVV_VFREDMIN;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_rfvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfredosum_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rfvvfunct6::FVV_VFREDOSUM;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_rfvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfredusum_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rfvvfunct6::FVV_VFREDUSUM;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_rfvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfrsqrt7_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfunary1 = vfunary1::FVV_VRSQRT7;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfunary1(vm, vs2, vfunary1, vd, ctx)
}
fn parse_vfrsub_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VRSUB;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfsgnj_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VSGNJ;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfsgnj_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvfunct6::FVV_VSGNJ;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_fvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfsgnjn_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VSGNJN;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfsgnjn_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvfunct6::FVV_VSGNJN;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_fvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfsgnjx_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VSGNJX;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfsgnjx_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvfunct6::FVV_VSGNJX;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_fvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfslide1down_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VSLIDE1DOWN;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfslide1up_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VSLIDE1UP;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfsqrt_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfunary1 = vfunary1::FVV_VSQRT;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfunary1(vm, vs2, vfunary1, vd, ctx)
}
fn parse_vfsub_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VSUB;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfsub_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvfunct6::FVV_VSUB;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_fvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfwadd_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvffunct6::FWVF_VADD;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fwvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfwadd_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvvfunct6::FWVV_VADD;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_fwvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfwadd_wf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwffunct6::FWF_VADD;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fwftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfwadd_wv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvfunct6::FWV_VADD;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_fwvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfwcvt_f_f_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfwunary0 = vfwunary0::FWV_CVT_F_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfwunary0(vm, vs2, vfwunary0, vd, ctx)
}
fn parse_vfwcvt_f_x_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfwunary0 = vfwunary0::FWV_CVT_F_X;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfwunary0(vm, vs2, vfwunary0, vd, ctx)
}
fn parse_vfwcvt_f_xu_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfwunary0 = vfwunary0::FWV_CVT_F_XU;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfwunary0(vm, vs2, vfwunary0, vd, ctx)
}
fn parse_vfwcvt_rtz_x_f_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfwunary0 = vfwunary0::FWV_CVT_RTZ_X_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfwunary0(vm, vs2, vfwunary0, vd, ctx)
}
fn parse_vfwcvt_rtz_xu_f_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfwunary0 = vfwunary0::FWV_CVT_RTZ_XU_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfwunary0(vm, vs2, vfwunary0, vd, ctx)
}
fn parse_vfwcvt_x_f_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfwunary0 = vfwunary0::FWV_CVT_X_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfwunary0(vm, vs2, vfwunary0, vd, ctx)
}
fn parse_vfwcvt_xu_f_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vfwunary0 = vfwunary0::FWV_CVT_XU_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfwunary0(vm, vs2, vfwunary0, vd, ctx)
}
fn parse_vfwcvtbf16_f_f_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vfwcvtbf16_f_f_v(vm, vs2, vd, ctx)
}
fn parse_vfwmacc_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvfmafunct6::FWVF_VMACC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_06827ae0(ops)?;
    encode_fwvfmatype(funct6, vm, rs1, vs2, vd, ctx)
}
fn parse_vfwmacc_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvvmafunct6::FWVV_VMACC;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_44f2c958(ops)?;
    encode_fwvvmatype(funct6, vm, vs1, vs2, vd, ctx)
}
fn parse_vfwmaccbf16_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_443799a4(ops)?;
    encode_vfwmaccbf16_vf(vm, vs2, vs1, vd, ctx)
}
fn parse_vfwmaccbf16_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_aa420144(ops)?;
    encode_vfwmaccbf16_vv(vm, vs2, vs1, vd, ctx)
}
fn parse_vfwmsac_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvfmafunct6::FWVF_VMSAC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_06827ae0(ops)?;
    encode_fwvfmatype(funct6, vm, rs1, vs2, vd, ctx)
}
fn parse_vfwmsac_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvvmafunct6::FWVV_VMSAC;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_44f2c958(ops)?;
    encode_fwvvmatype(funct6, vm, vs1, vs2, vd, ctx)
}
fn parse_vfwmul_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvffunct6::FWVF_VMUL;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fwvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfwmul_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvvfunct6::FWVV_VMUL;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_fwvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfwnmacc_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvfmafunct6::FWVF_VNMACC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_06827ae0(ops)?;
    encode_fwvfmatype(funct6, vm, rs1, vs2, vd, ctx)
}
fn parse_vfwnmacc_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvvmafunct6::FWVV_VNMACC;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_44f2c958(ops)?;
    encode_fwvvmatype(funct6, vm, vs1, vs2, vd, ctx)
}
fn parse_vfwnmsac_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvfmafunct6::FWVF_VNMSAC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_06827ae0(ops)?;
    encode_fwvfmatype(funct6, vm, rs1, vs2, vd, ctx)
}
fn parse_vfwnmsac_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvvmafunct6::FWVV_VNMSAC;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_44f2c958(ops)?;
    encode_fwvvmatype(funct6, vm, vs1, vs2, vd, ctx)
}
fn parse_vfwredosum_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rfwvvfunct6::FVV_VFWREDOSUM;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_rfwvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfwredusum_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rfwvvfunct6::FVV_VFWREDUSUM;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_rfwvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfwsub_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvffunct6::FWVF_VSUB;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fwvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfwsub_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvvfunct6::FWVV_VSUB;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_fwvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfwsub_wf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwffunct6::FWF_VSUB;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fwftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfwsub_wv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvfunct6::FWV_VSUB;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_fwvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vghsh_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2bd32ef2(ops)?;
    encode_vghsh_vv(vs2, vs1, vd, ctx)
}
fn parse_vgmul_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2) = parse_args_vd_vs2_1134c07a(ops)?;
    encode_vgmul_vv(vs2, vd, ctx)
}
fn parse_vid_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vm) = parse_args_vd_vm_a3439c10(ops)?;
    encode_vid_v(vm, vd, ctx)
}
fn parse_viota_m(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_viota_m(vm, vs2, vd, ctx)
}
fn parse_vl1r_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let (vd, rs1) = parse_args_vd_rs1_c602540d(ops)?;
    encode_vlretype(nf, rs1, vlewidth::VLE8, vd, ctx)
}
fn parse_vl1re16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE16;
    let (vd, rs1) = parse_args_vd_rs1_c602540d(ops)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl1re32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE32;
    let (vd, rs1) = parse_args_vd_rs1_c602540d(ops)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl1re64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE64;
    let (vd, rs1) = parse_args_vd_rs1_c602540d(ops)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl1re8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE8;
    let (vd, rs1) = parse_args_vd_rs1_c602540d(ops)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl2r_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let (vd, rs1) = parse_args_vd_rs1_c602540d(ops)?;
    encode_vlretype(nf, rs1, vlewidth::VLE8, vd, ctx)
}
fn parse_vl2re16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE16;
    let (vd, rs1) = parse_args_vd_rs1_c602540d(ops)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl2re32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE32;
    let (vd, rs1) = parse_args_vd_rs1_c602540d(ops)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl2re64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE64;
    let (vd, rs1) = parse_args_vd_rs1_c602540d(ops)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl2re8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE8;
    let (vd, rs1) = parse_args_vd_rs1_c602540d(ops)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl4r_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let (vd, rs1) = parse_args_vd_rs1_c602540d(ops)?;
    encode_vlretype(nf, rs1, vlewidth::VLE8, vd, ctx)
}
fn parse_vl4re16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE16;
    let (vd, rs1) = parse_args_vd_rs1_c602540d(ops)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl4re32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE32;
    let (vd, rs1) = parse_args_vd_rs1_c602540d(ops)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl4re64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE64;
    let (vd, rs1) = parse_args_vd_rs1_c602540d(ops)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl4re8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE8;
    let (vd, rs1) = parse_args_vd_rs1_c602540d(ops)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl8r_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let (vd, rs1) = parse_args_vd_rs1_c602540d(ops)?;
    encode_vlretype(nf, rs1, vlewidth::VLE8, vd, ctx)
}
fn parse_vl8re16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE16;
    let (vd, rs1) = parse_args_vd_rs1_c602540d(ops)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl8re32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE32;
    let (vd, rs1) = parse_args_vd_rs1_c602540d(ops)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl8re64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE64;
    let (vd, rs1) = parse_args_vd_rs1_c602540d(ops)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl8re8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE8;
    let (vd, rs1) = parse_args_vd_rs1_c602540d(ops)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vle16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vle16ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vle32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vle32ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vle64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vle64ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vle8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vle8ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlm_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = vmlsop::VLM;
    let (vd_or_vs3, rs1) = parse_args_vd_or_vs3_rs1_93fb9abf(ops)?;
    encode_vmtype(rs1, vd_or_vs3, op, ctx)
}
fn parse_vloxei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 1;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 1;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 1;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 1;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg2ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 2;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg2ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 2;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg2ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 2;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg2ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 2;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg3ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 3;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg3ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 3;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg3ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 3;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg3ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 3;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg4ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 4;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg4ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 4;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg4ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 4;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg4ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 4;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg5ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 5;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg5ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 5;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg5ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 5;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg5ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 5;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg6ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 6;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg6ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 6;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg6ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 6;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg6ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 6;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg7ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 7;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg7ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 7;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg7ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 7;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg7ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 7;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg8ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 8;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg8ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 8;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg8ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 8;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg8ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 8;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vlse16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE16;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlse32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE32;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlse64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE64;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlse8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE8;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlseg2e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg2e16ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg2e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg2e32ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg2e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg2e64ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg2e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg2e8ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg3e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg3e16ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg3e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg3e32ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg3e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg3e64ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg3e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg3e8ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg4e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg4e16ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg4e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg4e32ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg4e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg4e64ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg4e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg4e8ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg5e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg5e16ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg5e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg5e32ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg5e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg5e64ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg5e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg5e8ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg6e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg6e16ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg6e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg6e32ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg6e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg6e64ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg6e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg6e8ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg7e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg7e16ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg7e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg7e32ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg7e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg7e64ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg7e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg7e8ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg8e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg8e16ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg8e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg8e32ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg8e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg8e64ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg8e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg8e8ff_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_02edbbbd(ops)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlsseg2e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE16;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg2e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE32;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg2e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE64;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg2e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE8;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg3e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE16;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg3e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE32;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg3e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE64;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg3e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE8;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg4e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE16;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg4e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE32;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg4e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE64;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg4e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE8;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg5e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE16;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg5e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE32;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg5e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE64;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg5e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE8;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg6e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE16;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg6e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE32;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg6e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE64;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg6e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE8;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg7e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE16;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg7e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE32;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg7e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE64;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg7e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE8;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg8e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE16;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg8e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE32;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg8e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE64;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg8e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE8;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f0955b17(ops)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vluxei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 1;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 1;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 1;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 1;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg2ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 2;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg2ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 2;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg2ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 2;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg2ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 2;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg3ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 3;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg3ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 3;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg3ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 3;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg3ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 3;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg4ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 4;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg4ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 4;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg4ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 4;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg4ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 4;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg5ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 5;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg5ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 5;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg5ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 5;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg5ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 5;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg6ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 6;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg6ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 6;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg6ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 6;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg6ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 6;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg7ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 7;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg7ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 7;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg7ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 7;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg7ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 7;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg8ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 8;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg8ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 8;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg8ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 8;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg8ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 8;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_e0d29b31(ops)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vmacc_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvmafunct6::MVV_VMACC;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_44f2c958(ops)?;
    encode_mvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmacc_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxmafunct6::MVX_VMACC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_0556a0fc(ops)?;
    encode_mvxmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmadc_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vimcfunct6::VIMC_VMADC;
    let (vd, vs2, simm) = parse_args_vd_vs2_simm_b3ae7323(ops)?;
    encode_vimctype(funct6, vs2, simm, vd, ctx)
}
fn parse_vmadc_vim(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vimfunct6::VIM_VMADC;
    let (vd, vs2, simm) = parse_args_vd_vs2_simm_e52cb8ab(ops)?;
    encode_vimtype(funct6, vs2, simm, vd, ctx)
}
fn parse_vmadc_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvmcfunct6::VVMC_VMADC;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2bd32ef2(ops)?;
    encode_vvmctype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmadc_vvm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvmfunct6::VVM_VMADC;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_c01ea81e(ops)?;
    encode_vvmtype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmadc_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxmcfunct6::VXMC_VMADC;
    let (vd, vs2, rs1) = parse_args_vd_vs2_rs1_511beae2(ops)?;
    encode_vxmctype(funct6, vs2, rs1, vd, ctx)
}
fn parse_vmadc_vxm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxmfunct6::VXM_VMADC;
    let (vd, vs2, rs1) = parse_args_vd_vs2_rs1_81f42c2e(ops)?;
    encode_vxmtype(funct6, vs2, rs1, vd, ctx)
}
fn parse_vmadd_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvmafunct6::MVV_VMADD;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_44f2c958(ops)?;
    encode_mvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmadd_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxmafunct6::MVX_VMADD;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_0556a0fc(ops)?;
    encode_mvxmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmand_mm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mmfunct6::MM_VMAND;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2bd32ef2(ops)?;
    encode_mmtype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmandn_mm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mmfunct6::MM_VMANDN;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2bd32ef2(ops)?;
    encode_mmtype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmax_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VMAX;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmax_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VMAX;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmaxu_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VMAXU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmaxu_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VMAXU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmclr_m(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let vd = parse_args_vd_56359f42(ops)?;
    encode_mmtype(mmfunct6::MM_VMXOR, vd, vd, vd, ctx)
}
fn parse_vmerge_vim(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, simm) = parse_args_vd_vs2_simm_e52cb8ab(ops)?;
    encode_masktypei(vs2, simm, vd, ctx)
}
fn parse_vmerge_vvm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_c01ea81e(ops)?;
    encode_masktypev(vs2, vs1, vd, ctx)
}
fn parse_vmerge_vxm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, rs1) = parse_args_vd_vs2_rs1_81f42c2e(ops)?;
    encode_masktypex(vs2, rs1, vd, ctx)
}
fn parse_vmfeq_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmfunct6::VFM_VMFEQ;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fvfmtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmfeq_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmfunct6::FVVM_VMFEQ;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_fvvmtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmfge_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmfunct6::VFM_VMFGE;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fvfmtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmfge_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_fvvmtype(fvvmfunct6::FVVM_VMFLE, vm, vs1, vs2, vd, ctx)
}
fn parse_vmfgt_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmfunct6::VFM_VMFGT;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fvfmtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmfgt_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_fvvmtype(fvvmfunct6::FVVM_VMFLT, vm, vs1, vs2, vd, ctx)
}
fn parse_vmfle_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmfunct6::VFM_VMFLE;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fvfmtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmfle_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmfunct6::FVVM_VMFLE;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_fvvmtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmflt_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmfunct6::VFM_VMFLT;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fvfmtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmflt_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmfunct6::FVVM_VMFLT;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_fvvmtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmfne_vf(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmfunct6::VFM_VMFNE;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_581d5f92(ops)?;
    encode_fvfmtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmfne_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmfunct6::FVVM_VMFNE;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_fvvmtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmin_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VMIN;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmin_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VMIN;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vminu_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VMINU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vminu_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VMINU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmmv_m(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs) = parse_args_vd_vs_fbc5963a(ops)?;
    encode_mmtype(mmfunct6::MM_VMAND, vs, vs, vd, ctx)
}
fn parse_vmnand_mm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mmfunct6::MM_VMNAND;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2bd32ef2(ops)?;
    encode_mmtype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmnor_mm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mmfunct6::MM_VMNOR;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2bd32ef2(ops)?;
    encode_mmtype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmnot_m(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2bd32ef2(ops)?;
    encode_mmtype(mmfunct6::MM_VMNAND, vs2, vs1, vd, ctx)
}
fn parse_vmor_mm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mmfunct6::MM_VMOR;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2bd32ef2(ops)?;
    encode_mmtype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmorn_mm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mmfunct6::MM_VMORN;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2bd32ef2(ops)?;
    encode_mmtype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmsbc_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvmcfunct6::VVMC_VMSBC;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2bd32ef2(ops)?;
    encode_vvmctype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmsbc_vvm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvmfunct6::VVM_VMSBC;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_c01ea81e(ops)?;
    encode_vvmtype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmsbc_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxmcfunct6::VXMC_VMSBC;
    let (vd, vs2, rs1) = parse_args_vd_vs2_rs1_511beae2(ops)?;
    encode_vxmctype(funct6, vs2, rs1, vd, ctx)
}
fn parse_vmsbc_vxm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxmfunct6::VXM_VMSBC;
    let (vd, vs2, rs1) = parse_args_vd_vs2_rs1_81f42c2e(ops)?;
    encode_vxmtype(funct6, vs2, rs1, vd, ctx)
}
fn parse_vmsbf_m(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vmsbf_m(vm, vs2, vd, ctx)
}
fn parse_vmseq_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vicmpfunct6::VICMP_VMSEQ;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_bd369ddf(ops)?;
    encode_vicmptype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vmseq_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvcmpfunct6::VVCMP_VMSEQ;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvcmptype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmseq_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxcmpfunct6::VXCMP_VMSEQ;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxcmptype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmset_m(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2bd32ef2(ops)?;
    encode_mmtype(mmfunct6::MM_VMXNOR, vs2, vs1, vd, ctx)
}
fn parse_vmsge_vi_case0(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_1a46dc62(ops)?;
    encode_vicmptype(vicmpfunct6::VICMP_VMSGT, vm, vs2, simm, vd, ctx)
}
fn parse_vmsge_vi_case1(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_1a46dc62(ops)?;
    encode_vicmptype(vicmpfunct6::VICMP_VMSGTU, vm, vs2, simm, vd, ctx)
}
fn parse_vmsge_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mut alternatives = Alternatives::new(ops);
    if let Some(code) = alternatives.attempt(3, 4, || parse_vmsge_vi_case0(ops, ctx)) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(3, 4, || parse_vmsge_vi_case1(ops, ctx)) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_vmsge_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvcmptype(vvcmpfunct6::VVCMP_VMSLE, vm, vs2, vs1, vd, ctx)
}
fn parse_vmsgeu_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvcmptype(vvcmpfunct6::VVCMP_VMSLEU, vm, vs2, vs1, vd, ctx)
}
fn parse_vmsgt_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vicmpfunct6::VICMP_VMSGT;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_bd369ddf(ops)?;
    encode_vicmptype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vmsgt_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvcmptype(vvcmpfunct6::VVCMP_VMSLT, vm, vs2, vs1, vd, ctx)
}
fn parse_vmsgt_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxcmpfunct6::VXCMP_VMSGT;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxcmptype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmsgtu_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vicmpfunct6::VICMP_VMSGTU;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_bd369ddf(ops)?;
    encode_vicmptype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vmsgtu_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvcmptype(vvcmpfunct6::VVCMP_VMSLTU, vm, vs2, vs1, vd, ctx)
}
fn parse_vmsgtu_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxcmpfunct6::VXCMP_VMSGTU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxcmptype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmsif_m(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vmsif_m(vm, vs2, vd, ctx)
}
fn parse_vmsle_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vicmpfunct6::VICMP_VMSLE;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_bd369ddf(ops)?;
    encode_vicmptype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vmsle_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvcmpfunct6::VVCMP_VMSLE;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvcmptype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmsle_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxcmpfunct6::VXCMP_VMSLE;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxcmptype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmsleu_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vicmpfunct6::VICMP_VMSLEU;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_bd369ddf(ops)?;
    encode_vicmptype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vmsleu_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvcmpfunct6::VVCMP_VMSLEU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvcmptype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmsleu_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxcmpfunct6::VXCMP_VMSLEU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxcmptype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmslt_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_1a46dc62(ops)?;
    encode_vicmptype(vicmpfunct6::VICMP_VMSLE, vm, vs2, simm, vd, ctx)
}
fn parse_vmslt_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvcmpfunct6::VVCMP_VMSLT;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvcmptype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmslt_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxcmpfunct6::VXCMP_VMSLT;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxcmptype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmsltu_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_1a46dc62(ops)?;
    encode_vicmptype(vicmpfunct6::VICMP_VMSLEU, vm, vs2, simm, vd, ctx)
}
fn parse_vmsltu_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvcmpfunct6::VVCMP_VMSLTU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvcmptype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmsltu_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxcmpfunct6::VXCMP_VMSLTU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxcmptype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmsne_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vicmpfunct6::VICMP_VMSNE;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_bd369ddf(ops)?;
    encode_vicmptype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vmsne_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvcmpfunct6::VVCMP_VMSNE;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvcmptype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmsne_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxcmpfunct6::VXCMP_VMSNE;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxcmptype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmsof_m(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vmsof_m(vm, vs2, vd, ctx)
}
fn parse_vmul_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VMUL;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmul_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VMUL;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmulh_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VMULH;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmulh_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VMULH;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmulhsu_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VMULHSU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmulhsu_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VMULHSU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmulhu_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VMULHU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmulhu_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VMULHU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmv_s_x(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, rs1) = parse_args_vd_rs1_1a5b72a0(ops)?;
    encode_vmvsx(rs1, vd, ctx)
}
fn parse_vmv_v_i(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, simm) = parse_args_vd_simm_aab95d63(ops)?;
    encode_movetypei(vd, simm, ctx)
}
fn parse_vmv_v_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs1) = parse_args_vd_vs1_ffcc8baa(ops)?;
    encode_movetypev(vs1, vd, ctx)
}
fn parse_vmv_v_x(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, rs1) = parse_args_vd_rs1_1a5b72a0(ops)?;
    encode_movetypex(rs1, vd, ctx)
}
fn parse_vmv_x_s(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, vs2) = parse_args_rd_vs2_167fe28a(ops)?;
    encode_vmvxs(vs2, rd, ctx)
}
fn parse_vmv1r_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nreg = 1;
    let (vd, vs2) = parse_args_vd_vs2_1134c07a(ops)?;
    encode_vmvrtype(vs2, nreg, vd, ctx)
}
fn parse_vmv2r_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nreg = 2;
    let (vd, vs2) = parse_args_vd_vs2_1134c07a(ops)?;
    encode_vmvrtype(vs2, nreg, vd, ctx)
}
fn parse_vmv4r_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nreg = 4;
    let (vd, vs2) = parse_args_vd_vs2_1134c07a(ops)?;
    encode_vmvrtype(vs2, nreg, vd, ctx)
}
fn parse_vmv8r_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nreg = 8;
    let (vd, vs2) = parse_args_vd_vs2_1134c07a(ops)?;
    encode_vmvrtype(vs2, nreg, vd, ctx)
}
fn parse_vmxnor_mm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mmfunct6::MM_VMXNOR;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2bd32ef2(ops)?;
    encode_mmtype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmxor_mm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mmfunct6::MM_VMXOR;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2bd32ef2(ops)?;
    encode_mmtype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vnclip_wi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nifunct6::NI_VNCLIP;
    let (vd, vs2, uimm, vm) = parse_args_vd_vs2_uimm_vm_69c0d2b6(ops)?;
    encode_nitype(funct6, vm, vs2, uimm, vd, ctx)
}
fn parse_vnclip_wv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nvfunct6::NV_VNCLIP;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_nvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vnclip_wx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nxfunct6::NX_VNCLIP;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_nxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vnclipu_wi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nifunct6::NI_VNCLIPU;
    let (vd, vs2, uimm, vm) = parse_args_vd_vs2_uimm_vm_69c0d2b6(ops)?;
    encode_nitype(funct6, vm, vs2, uimm, vd, ctx)
}
fn parse_vnclipu_wv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nvfunct6::NV_VNCLIPU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_nvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vnclipu_wx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nxfunct6::NX_VNCLIPU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_nxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vncvt_x_x_w(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_nxstype(nxsfunct6::NXS_VNSRL, vm, vs2, x0, vd, ctx)
}
fn parse_vneg_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vxtype(vxfunct6::VX_VRSUB, vm, vs2, x0, vd, ctx)
}
fn parse_vnmsac_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvmafunct6::MVV_VNMSAC;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_44f2c958(ops)?;
    encode_mvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vnmsac_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxmafunct6::MVX_VNMSAC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_0556a0fc(ops)?;
    encode_mvxmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vnmsub_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvmafunct6::MVV_VNMSUB;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_44f2c958(ops)?;
    encode_mvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vnmsub_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxmafunct6::MVX_VNMSUB;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_0556a0fc(ops)?;
    encode_mvxmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vnot_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vitype(
        vifunct6::VI_VXOR,
        vm,
        vs2,
        BitVector::<5>::new_safe(0b11111),
        vd,
        ctx,
    )
}
fn parse_vnsra_wi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nisfunct6::NIS_VNSRA;
    let (vd, vs2, uimm, vm) = parse_args_vd_vs2_uimm_vm_69c0d2b6(ops)?;
    encode_nistype(funct6, vm, vs2, uimm, vd, ctx)
}
fn parse_vnsra_wv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nvsfunct6::NVS_VNSRA;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_nvstype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vnsra_wx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nxsfunct6::NXS_VNSRA;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_nxstype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vnsrl_wi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nisfunct6::NIS_VNSRL;
    let (vd, vs2, uimm, vm) = parse_args_vd_vs2_uimm_vm_69c0d2b6(ops)?;
    encode_nistype(funct6, vm, vs2, uimm, vd, ctx)
}
fn parse_vnsrl_wv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nvsfunct6::NVS_VNSRL;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_nvstype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vnsrl_wx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nxsfunct6::NXS_VNSRL;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_nxstype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vor_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VOR;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_bd369ddf(ops)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vor_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VOR;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vor_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VOR;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vredand_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rmvvfunct6::MVV_VREDAND;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_rmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vredmax_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rmvvfunct6::MVV_VREDMAX;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_rmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vredmaxu_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rmvvfunct6::MVV_VREDMAXU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_rmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vredmin_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rmvvfunct6::MVV_VREDMIN;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_rmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vredminu_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rmvvfunct6::MVV_VREDMINU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_rmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vredor_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rmvvfunct6::MVV_VREDOR;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_rmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vredsum_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rmvvfunct6::MVV_VREDSUM;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_rmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vredxor_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rmvvfunct6::MVV_VREDXOR;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_rmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vrem_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VREM;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vrem_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VREM;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vremu_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VREMU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vremu_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VREMU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vrev8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vrev8_v(vm, vs2, vd, ctx)
}
fn parse_vrgather_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = visgfunct6::VI_VRGATHER;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_bd369ddf(ops)?;
    encode_visg(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vrgather_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VRGATHER;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vrgather_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxsgfunct6::VX_VRGATHER;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxsg(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vrgatherei16_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VRGATHEREI16;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vrol_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vrol_vv(vm, vs1, vs2, vd, ctx)
}
fn parse_vrol_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vrol_vx(vm, vs2, rs1, vd, ctx)
}
fn parse_vror_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, uimm, vm) = parse_args_vd_vs2_uimm_vm_bc4347c0(ops)?;
    encode_vror_vi(vm, vs2, uimm, vd, ctx)
}
fn parse_vror_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vror_vv(vm, vs1, vs2, vd, ctx)
}
fn parse_vror_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vror_vx(vm, vs2, rs1, vd, ctx)
}
fn parse_vrsub_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VRSUB;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_bd369ddf(ops)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vrsub_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VRSUB;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vs1r_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let (vs3, rs1) = parse_args_vs3_rs1_c3f64909(ops)?;
    encode_vsretype(nf, rs1, vs3, ctx)
}
fn parse_vs2r_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let (vs3, rs1) = parse_args_vs3_rs1_c3f64909(ops)?;
    encode_vsretype(nf, rs1, vs3, ctx)
}
fn parse_vs4r_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let (vs3, rs1) = parse_args_vs3_rs1_c3f64909(ops)?;
    encode_vsretype(nf, rs1, vs3, ctx)
}
fn parse_vs8r_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let (vs3, rs1) = parse_args_vs3_rs1_c3f64909(ops)?;
    encode_vsretype(nf, rs1, vs3, ctx)
}
fn parse_vsadd_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VSADD;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_bd369ddf(ops)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vsadd_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSADD;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vsadd_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSADD;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vsaddu_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VSADDU;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_bd369ddf(ops)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vsaddu_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSADDU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vsaddu_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSADDU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vsbc_vvm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvmsfunct6::VVMS_VSBC;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_c01ea81e(ops)?;
    encode_vvmstype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vsbc_vxm(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxmsfunct6::VXMS_VSBC;
    let (vd, vs2, rs1) = parse_args_vd_vs2_rs1_81f42c2e(ops)?;
    encode_vxmstype(funct6, vs2, rs1, vd, ctx)
}
fn parse_vse16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vse32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vse64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vse8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsetivli(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, uimm, lmul, sew, ta, ma, vtr) = parse_args_rd_uimm_lmul_sew_ta_ma_vtr_2608e565(ops)?;
    encode_vsetivli(vtr, ma, ta, sew, lmul, uimm, rd, ctx)
}
fn parse_vsetvl(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_vsetvl(rs2, rs1, rd, ctx)
}
fn parse_vsetvli(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, lmul, sew, ta, ma, vtr) = parse_args_rd_rs1_lmul_sew_ta_ma_vtr_dd3a8765(ops)?;
    encode_vsetvli(vtr, ma, ta, sew, lmul, rs1, rd, ctx)
}
fn parse_vsext_vf2(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vextfunct6::VEXT2_SVF2;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vexttype(funct6, vm, vs2, vd, ctx)
}
fn parse_vsext_vf4(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vextfunct6::VEXT4_SVF4;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vexttype(funct6, vm, vs2, vd, ctx)
}
fn parse_vsext_vf8(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vextfunct6::VEXT8_SVF8;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vexttype(funct6, vm, vs2, vd, ctx)
}
fn parse_vsha2ch_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vsha2_funct6::ZVK_VSHA2CH_VV;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2bd32ef2(ops)?;
    encode_zvksha2type(funct6, vs2, vs1, vd, ctx)
}
fn parse_vsha2cl_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vsha2_funct6::ZVK_VSHA2CL_VV;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2bd32ef2(ops)?;
    encode_zvksha2type(funct6, vs2, vs1, vd, ctx)
}
fn parse_vsha2ms_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2bd32ef2(ops)?;
    encode_vsha2ms_vv(vs2, vs1, vd, ctx)
}
fn parse_vslide1down_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VSLIDE1DOWN;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vslide1up_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VSLIDE1UP;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vslidedown_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = visgfunct6::VI_VSLIDEDOWN;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_bd369ddf(ops)?;
    encode_visg(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vslidedown_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxsgfunct6::VX_VSLIDEDOWN;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxsg(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vslideup_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = visgfunct6::VI_VSLIDEUP;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_bd369ddf(ops)?;
    encode_visg(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vslideup_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxsgfunct6::VX_VSLIDEUP;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxsg(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vsll_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VSLL;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_bd369ddf(ops)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vsll_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSLL;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vsll_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSLL;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vsm_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = vmlsop::VSM;
    let (vd_or_vs3, rs1) = parse_args_vd_or_vs3_rs1_93fb9abf(ops)?;
    encode_vmtype(rs1, vd_or_vs3, op, ctx)
}
fn parse_vsm3c_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, uimm) = parse_args_vd_vs2_uimm_a8276868(ops)?;
    encode_vsm3c_vi(vs2, uimm, vd, ctx)
}
fn parse_vsm3me_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2bd32ef2(ops)?;
    encode_vsm3me_vv(vs2, vs1, vd, ctx)
}
fn parse_vsm4k_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, uimm) = parse_args_vd_vs2_uimm_a8276868(ops)?;
    encode_vsm4k_vi(vs2, uimm, vd, ctx)
}
fn parse_vsm4r_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vsm4r_funct6::ZVK_VSM4R_VS;
    let (vd, vs2) = parse_args_vd_vs2_1134c07a(ops)?;
    encode_zvksm4rtype(funct6, vs2, vd, ctx)
}
fn parse_vsm4r_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vsm4r_funct6::ZVK_VSM4R_VV;
    let (vd, vs2) = parse_args_vd_vs2_1134c07a(ops)?;
    encode_zvksm4rtype(funct6, vs2, vd, ctx)
}
fn parse_vsmul_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSMUL;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vsmul_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSMUL;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vsoxei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 1;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 1;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 1;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 1;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg2ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 2;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg2ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 2;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg2ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 2;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg2ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 2;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg3ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 3;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg3ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 3;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg3ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 3;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg3ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 3;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg4ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 4;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg4ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 4;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg4ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 4;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg4ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 4;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg5ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 5;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg5ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 5;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg5ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 5;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg5ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 5;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg6ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 6;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg6ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 6;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg6ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 6;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg6ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 6;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg7ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 7;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg7ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 7;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg7ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 7;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg7ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 7;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg8ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 8;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg8ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 8;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg8ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 8;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg8ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 8;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsra_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VSRA;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_bd369ddf(ops)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vsra_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSRA;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vsra_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSRA;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vsrl_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VSRL;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_bd369ddf(ops)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vsrl_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSRL;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vsrl_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSRL;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vsse16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE16;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vsse32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE32;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vsse64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE64;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vsse8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE8;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vsseg2e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg2e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg2e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg2e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg3e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg3e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg3e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg3e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg4e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg4e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg4e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg4e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg5e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg5e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg5e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg5e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg6e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg6e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg6e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg6e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg7e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg7e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg7e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg7e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg8e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg8e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg8e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg8e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_8b95a3d7(ops)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vssra_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VSSRA;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_bd369ddf(ops)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vssra_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSSRA;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vssra_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSSRA;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vssrl_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VSSRL;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_bd369ddf(ops)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vssrl_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSSRL;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vssrl_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSSRL;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vssseg2e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE16;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg2e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE32;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg2e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE64;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg2e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE8;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg3e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE16;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg3e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE32;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg3e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE64;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg3e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE8;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg4e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE16;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg4e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE32;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg4e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE64;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg4e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE8;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg5e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE16;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg5e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE32;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg5e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE64;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg5e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE8;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg6e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE16;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg6e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE32;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg6e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE64;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg6e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE8;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg7e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE16;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg7e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE32;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg7e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE64;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg7e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE8;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg8e16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE16;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg8e32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE32;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg8e64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE64;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg8e8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE8;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_22bcca0d(ops)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssub_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSSUB;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vssub_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSSUB;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vssubu_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSSUBU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vssubu_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSSUBU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vsub_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSUB;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vsub_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSUB;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vsuxei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 1;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 1;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 1;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 1;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg2ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 2;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg2ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 2;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg2ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 2;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg2ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 2;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg3ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 3;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg3ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 3;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg3ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 3;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg3ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 3;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg4ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 4;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg4ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 4;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg4ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 4;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg4ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 4;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg5ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 5;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg5ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 5;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg5ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 5;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg5ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 5;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg6ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 6;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg6ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 6;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg6ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 6;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg6ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 6;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg7ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 7;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg7ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 7;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg7ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 7;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg7ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 7;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg8ei16_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 8;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg8ei32_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 8;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg8ei64_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 8;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg8ei8_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 8;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_1063f35b(ops)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vwabda_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvabd_vwabda_func6::VWABDA;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_zvwabda_vv(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwabda_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvabd_vwabda_func6::VWABDA;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_zvwabda_vx(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwabdau_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvabd_vwabda_func6::VWABDAU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_zvwabda_vv(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwabdau_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvabd_vwabda_func6::VWABDAU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_zvwabda_vx(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwadd_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvvfunct6::WVV_VADD;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_wvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwadd_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvxfunct6::WVX_VADD;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_wvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwadd_wv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvfunct6::WV_VADD;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_wvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwadd_wx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wxfunct6::WX_VADD;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_wxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwaddu_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvvfunct6::WVV_VADDU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_wvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwaddu_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvxfunct6::WVX_VADDU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_wvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwaddu_wv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvfunct6::WV_VADDU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_wvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwaddu_wx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wxfunct6::WX_VADDU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_wxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwcvt_x_x_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_wvxtype(wvxfunct6::WVX_VADD, vm, vs2, x0, vd, ctx)
}
fn parse_vwcvtu_x_x_v(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_wvxtype(wvxfunct6::WVX_VADDU, vm, vs2, x0, vd, ctx)
}
fn parse_vwmacc_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wmvvfunct6::WMVV_VWMACC;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_44f2c958(ops)?;
    encode_wmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwmacc_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wmvxfunct6::WMVX_VWMACC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_0556a0fc(ops)?;
    encode_wmvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwmaccsu_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wmvvfunct6::WMVV_VWMACCSU;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_44f2c958(ops)?;
    encode_wmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwmaccsu_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wmvxfunct6::WMVX_VWMACCSU;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_0556a0fc(ops)?;
    encode_wmvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwmaccu_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wmvvfunct6::WMVV_VWMACCU;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_44f2c958(ops)?;
    encode_wmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwmaccu_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wmvxfunct6::WMVX_VWMACCU;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_0556a0fc(ops)?;
    encode_wmvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwmaccus_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wmvxfunct6::WMVX_VWMACCUS;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_0556a0fc(ops)?;
    encode_wmvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwmul_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvvfunct6::WVV_VWMUL;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_wvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwmul_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvxfunct6::WVX_VWMUL;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_wvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwmulsu_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvvfunct6::WVV_VWMULSU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_wvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwmulsu_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvxfunct6::WVX_VWMULSU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_wvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwmulu_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvvfunct6::WVV_VWMULU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_wvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwmulu_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvxfunct6::WVX_VWMULU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_wvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwredsum_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rivvfunct6::IVV_VWREDSUM;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_rivvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwredsumu_vs(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rivvfunct6::IVV_VWREDSUMU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_rivvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwsll_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, uimm, vm) = parse_args_vd_vs2_uimm_vm_69c0d2b6(ops)?;
    encode_vwsll_vi(vm, vs2, uimm, vd, ctx)
}
fn parse_vwsll_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vwsll_vv(vm, vs2, vs1, vd, ctx)
}
fn parse_vwsll_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vwsll_vx(vm, vs2, rs1, vd, ctx)
}
fn parse_vwsub_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvvfunct6::WVV_VSUB;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_wvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwsub_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvxfunct6::WVX_VSUB;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_wvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwsub_wv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvfunct6::WV_VSUB;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_wvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwsub_wx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wxfunct6::WX_VSUB;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_wxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwsubu_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvvfunct6::WVV_VSUBU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_wvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwsubu_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvxfunct6::WVX_VSUBU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_wvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwsubu_wv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvfunct6::WV_VSUBU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_wvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwsubu_wx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wxfunct6::WX_VSUBU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_wxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vxor_vi(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VXOR;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_bd369ddf(ops)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vxor_vv(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VXOR;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_59009bb2(ops)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vxor_vx(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VXOR;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_eaf14cea(ops)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vzext_vf2(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vextfunct6::VEXT2_ZVF2;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vexttype(funct6, vm, vs2, vd, ctx)
}
fn parse_vzext_vf4(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vextfunct6::VEXT4_ZVF4;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vexttype(funct6, vm, vs2, vd, ctx)
}
fn parse_vzext_vf8(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vextfunct6::VEXT8_ZVF8;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_b09a4246(ops)?;
    encode_vexttype(funct6, vm, vs2, vd, ctx)
}
fn parse_wfi(ops: &Operands) -> crate::Result<u32> {
    ops.expect_arity(0, 0)?;
    encode_wfi()
}
fn parse_wrs_nto(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    ops.expect_arity(0, 0)?;
    encode_wrs(wrsop::WRS_NTO, ctx)
}
fn parse_wrs_sto(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    ops.expect_arity(0, 0)?;
    encode_wrs(wrsop::WRS_STO, ctx)
}
fn parse_xnor(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbb::XNOR;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_zbb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_xor(ops: &Operands) -> crate::Result<u32> {
    let op = rop::XOR;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_rtype(rs2, rs1, rd, op)
}
fn parse_xori(ops: &Operands) -> crate::Result<u32> {
    let op = iop::XORI;
    let (rd, rs1, imm) = parse_args_rd_rs1_imm_b82337d1(ops)?;
    encode_itype(imm, rs1, rd, op)
}
fn parse_xperm4(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_xperm4(rs2, rs1, rd, ctx)
}
fn parse_xperm8(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_88c62652(ops)?;
    encode_xperm8(rs2, rs1, rd, ctx)
}
fn parse_zext_b(ops: &Operands) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_454bf386(ops)?;
    encode_itype(BitVector::<12>::new_safe(0b000011111111), rs, rd, iop::ANDI)
}
fn parse_zext_h(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let op = extop_zbb::ZEXTH;
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zbb_extop(rs1, rd, op, ctx)
}
fn parse_zip(ops: &Operands, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_ff9c5610(ops)?;
    encode_zip(rs1, rd, ctx)
}
fn encdec_amoop(v: amoop) -> BitVector<5> {
    match v {
        amoop::AMOSWAP => BitVector::<5>::new(0b00001),
        amoop::AMOAND => BitVector::<5>::new(0b01100),
        amoop::AMOOR => BitVector::<5>::new(0b01000),
        amoop::AMOXOR => BitVector::<5>::new(0b00100),
        amoop::AMOADD => BitVector::<5>::new(0b00000),
        amoop::AMOMIN => BitVector::<5>::new(0b10000),
        amoop::AMOMAX => BitVector::<5>::new(0b10100),
        amoop::AMOMINU => BitVector::<5>::new(0b11000),
        amoop::AMOMAXU => BitVector::<5>::new(0b11100),
        amoop::AMOCAS => BitVector::<5>::new(0b00101),
    }
}
fn encdec_biop(v: biop) -> BitVector<3> {
    match v {
        biop::BEQI => BitVector::<3>::new(0b010),
        biop::BNEI => BitVector::<3>::new(0b011),
    }
}
fn encdec_bop(v: bop) -> BitVector<3> {
    match v {
        bop::BEQ => BitVector::<3>::new(0b000),
        bop::BNE => BitVector::<3>::new(0b001),
        bop::BLT => BitVector::<3>::new(0b100),
        bop::BGE => BitVector::<3>::new(0b101),
        bop::BLTU => BitVector::<3>::new(0b110),
        bop::BGEU => BitVector::<3>::new(0b111),
    }
}
fn encdec_cbop(v: cbop_zicbom) -> BitVector<12> {
    match v {
        cbop_zicbom::CBO_CLEAN => BitVector::<12>::new(0b000000000001),
        cbop_zicbom::CBO_FLUSH => BitVector::<12>::new(0b000000000010),
        cbop_zicbom::CBO_INVAL => BitVector::<12>::new(0b000000000000),
    }
}
fn encdec_cbop_zicbop(v: cbop_zicbop) -> BitVector<5> {
    match v {
        cbop_zicbop::PREFETCH_I => BitVector::<5>::new(0b00000),
        cbop_zicbop::PREFETCH_R => BitVector::<5>::new(0b00001),
        cbop_zicbop::PREFETCH_W => BitVector::<5>::new(0b00011),
    }
}
fn encdec_csrop(v: csrop) -> BitVector<2> {
    match v {
        csrop::CSRRW => BitVector::<2>::new(0b01),
        csrop::CSRRS => BitVector::<2>::new(0b10),
        csrop::CSRRC => BitVector::<2>::new(0b11),
    }
}
fn encdec_fvffunct6(v: fvffunct6) -> BitVector<6> {
    match v {
        fvffunct6::VF_VADD => BitVector::<6>::new(0b000000),
        fvffunct6::VF_VSUB => BitVector::<6>::new(0b000010),
        fvffunct6::VF_VMIN => BitVector::<6>::new(0b000100),
        fvffunct6::VF_VMAX => BitVector::<6>::new(0b000110),
        fvffunct6::VF_VSGNJ => BitVector::<6>::new(0b001000),
        fvffunct6::VF_VSGNJN => BitVector::<6>::new(0b001001),
        fvffunct6::VF_VSGNJX => BitVector::<6>::new(0b001010),
        fvffunct6::VF_VDIV => BitVector::<6>::new(0b100000),
        fvffunct6::VF_VRDIV => BitVector::<6>::new(0b100001),
        fvffunct6::VF_VMUL => BitVector::<6>::new(0b100100),
        fvffunct6::VF_VRSUB => BitVector::<6>::new(0b100111),
        fvffunct6::VF_VSLIDE1UP => BitVector::<6>::new(0b001110),
        fvffunct6::VF_VSLIDE1DOWN => BitVector::<6>::new(0b001111),
    }
}
fn encdec_fvfmafunct6(v: fvfmafunct6) -> BitVector<6> {
    match v {
        fvfmafunct6::VF_VMADD => BitVector::<6>::new(0b101000),
        fvfmafunct6::VF_VNMADD => BitVector::<6>::new(0b101001),
        fvfmafunct6::VF_VMSUB => BitVector::<6>::new(0b101010),
        fvfmafunct6::VF_VNMSUB => BitVector::<6>::new(0b101011),
        fvfmafunct6::VF_VMACC => BitVector::<6>::new(0b101100),
        fvfmafunct6::VF_VNMACC => BitVector::<6>::new(0b101101),
        fvfmafunct6::VF_VMSAC => BitVector::<6>::new(0b101110),
        fvfmafunct6::VF_VNMSAC => BitVector::<6>::new(0b101111),
    }
}
fn encdec_fvfmfunct6(v: fvfmfunct6) -> BitVector<6> {
    match v {
        fvfmfunct6::VFM_VMFEQ => BitVector::<6>::new(0b011000),
        fvfmfunct6::VFM_VMFLE => BitVector::<6>::new(0b011001),
        fvfmfunct6::VFM_VMFLT => BitVector::<6>::new(0b011011),
        fvfmfunct6::VFM_VMFNE => BitVector::<6>::new(0b011100),
        fvfmfunct6::VFM_VMFGT => BitVector::<6>::new(0b011101),
        fvfmfunct6::VFM_VMFGE => BitVector::<6>::new(0b011111),
    }
}
fn encdec_fvvfunct6(v: fvvfunct6) -> BitVector<6> {
    match v {
        fvvfunct6::FVV_VADD => BitVector::<6>::new(0b000000),
        fvvfunct6::FVV_VSUB => BitVector::<6>::new(0b000010),
        fvvfunct6::FVV_VMIN => BitVector::<6>::new(0b000100),
        fvvfunct6::FVV_VMAX => BitVector::<6>::new(0b000110),
        fvvfunct6::FVV_VSGNJ => BitVector::<6>::new(0b001000),
        fvvfunct6::FVV_VSGNJN => BitVector::<6>::new(0b001001),
        fvvfunct6::FVV_VSGNJX => BitVector::<6>::new(0b001010),
        fvvfunct6::FVV_VDIV => BitVector::<6>::new(0b100000),
        fvvfunct6::FVV_VMUL => BitVector::<6>::new(0b100100),
    }
}
fn encdec_fvvmafunct6(v: fvvmafunct6) -> BitVector<6> {
    match v {
        fvvmafunct6::FVV_VMADD => BitVector::<6>::new(0b101000),
        fvvmafunct6::FVV_VNMADD => BitVector::<6>::new(0b101001),
        fvvmafunct6::FVV_VMSUB => BitVector::<6>::new(0b101010),
        fvvmafunct6::FVV_VNMSUB => BitVector::<6>::new(0b101011),
        fvvmafunct6::FVV_VMACC => BitVector::<6>::new(0b101100),
        fvvmafunct6::FVV_VNMACC => BitVector::<6>::new(0b101101),
        fvvmafunct6::FVV_VMSAC => BitVector::<6>::new(0b101110),
        fvvmafunct6::FVV_VNMSAC => BitVector::<6>::new(0b101111),
    }
}
fn encdec_fvvmfunct6(v: fvvmfunct6) -> BitVector<6> {
    match v {
        fvvmfunct6::FVVM_VMFEQ => BitVector::<6>::new(0b011000),
        fvvmfunct6::FVVM_VMFLE => BitVector::<6>::new(0b011001),
        fvvmfunct6::FVVM_VMFLT => BitVector::<6>::new(0b011011),
        fvvmfunct6::FVVM_VMFNE => BitVector::<6>::new(0b011100),
    }
}
fn encdec_fwffunct6(v: fwffunct6) -> BitVector<6> {
    match v {
        fwffunct6::FWF_VADD => BitVector::<6>::new(0b110100),
        fwffunct6::FWF_VSUB => BitVector::<6>::new(0b110110),
    }
}
fn encdec_fwvffunct6(v: fwvffunct6) -> BitVector<6> {
    match v {
        fwvffunct6::FWVF_VADD => BitVector::<6>::new(0b110000),
        fwvffunct6::FWVF_VSUB => BitVector::<6>::new(0b110010),
        fwvffunct6::FWVF_VMUL => BitVector::<6>::new(0b111000),
    }
}
fn encdec_fwvfmafunct6(v: fwvfmafunct6) -> BitVector<6> {
    match v {
        fwvfmafunct6::FWVF_VMACC => BitVector::<6>::new(0b111100),
        fwvfmafunct6::FWVF_VNMACC => BitVector::<6>::new(0b111101),
        fwvfmafunct6::FWVF_VMSAC => BitVector::<6>::new(0b111110),
        fwvfmafunct6::FWVF_VNMSAC => BitVector::<6>::new(0b111111),
    }
}
fn encdec_fwvfunct6(v: fwvfunct6) -> BitVector<6> {
    match v {
        fwvfunct6::FWV_VADD => BitVector::<6>::new(0b110100),
        fwvfunct6::FWV_VSUB => BitVector::<6>::new(0b110110),
    }
}
fn encdec_fwvvfunct6(v: fwvvfunct6) -> BitVector<6> {
    match v {
        fwvvfunct6::FWVV_VADD => BitVector::<6>::new(0b110000),
        fwvvfunct6::FWVV_VSUB => BitVector::<6>::new(0b110010),
        fwvvfunct6::FWVV_VMUL => BitVector::<6>::new(0b111000),
    }
}
fn encdec_fwvvmafunct6(v: fwvvmafunct6) -> BitVector<6> {
    match v {
        fwvvmafunct6::FWVV_VMACC => BitVector::<6>::new(0b111100),
        fwvvmafunct6::FWVV_VNMACC => BitVector::<6>::new(0b111101),
        fwvvmafunct6::FWVV_VMSAC => BitVector::<6>::new(0b111110),
        fwvvmafunct6::FWVV_VNMSAC => BitVector::<6>::new(0b111111),
    }
}
fn encdec_indexed_mop(v: indexed_mop) -> BitVector<2> {
    match v {
        indexed_mop::INDEXED_UNORDERED => BitVector::<2>::new(0b01),
        indexed_mop::INDEXED_ORDERED => BitVector::<2>::new(0b11),
    }
}
fn encdec_iop(v: iop) -> BitVector<3> {
    match v {
        iop::ADDI => BitVector::<3>::new(0b000),
        iop::SLTI => BitVector::<3>::new(0b010),
        iop::SLTIU => BitVector::<3>::new(0b011),
        iop::XORI => BitVector::<3>::new(0b100),
        iop::ORI => BitVector::<3>::new(0b110),
        iop::ANDI => BitVector::<3>::new(0b111),
    }
}
fn encdec_mmfunct6(v: mmfunct6) -> BitVector<6> {
    match v {
        mmfunct6::MM_VMAND => BitVector::<6>::new(0b011001),
        mmfunct6::MM_VMNAND => BitVector::<6>::new(0b011101),
        mmfunct6::MM_VMANDN => BitVector::<6>::new(0b011000),
        mmfunct6::MM_VMXOR => BitVector::<6>::new(0b011011),
        mmfunct6::MM_VMOR => BitVector::<6>::new(0b011010),
        mmfunct6::MM_VMNOR => BitVector::<6>::new(0b011110),
        mmfunct6::MM_VMORN => BitVector::<6>::new(0b011100),
        mmfunct6::MM_VMXNOR => BitVector::<6>::new(0b011111),
    }
}
fn encdec_mvvfunct6(v: mvvfunct6) -> BitVector<6> {
    match v {
        mvvfunct6::MVV_VAADDU => BitVector::<6>::new(0b001000),
        mvvfunct6::MVV_VAADD => BitVector::<6>::new(0b001001),
        mvvfunct6::MVV_VASUBU => BitVector::<6>::new(0b001010),
        mvvfunct6::MVV_VASUB => BitVector::<6>::new(0b001011),
        mvvfunct6::MVV_VMUL => BitVector::<6>::new(0b100101),
        mvvfunct6::MVV_VMULH => BitVector::<6>::new(0b100111),
        mvvfunct6::MVV_VMULHU => BitVector::<6>::new(0b100100),
        mvvfunct6::MVV_VMULHSU => BitVector::<6>::new(0b100110),
        mvvfunct6::MVV_VDIVU => BitVector::<6>::new(0b100000),
        mvvfunct6::MVV_VDIV => BitVector::<6>::new(0b100001),
        mvvfunct6::MVV_VREMU => BitVector::<6>::new(0b100010),
        mvvfunct6::MVV_VREM => BitVector::<6>::new(0b100011),
    }
}
fn encdec_mvvmafunct6(v: mvvmafunct6) -> BitVector<6> {
    match v {
        mvvmafunct6::MVV_VMACC => BitVector::<6>::new(0b101101),
        mvvmafunct6::MVV_VNMSAC => BitVector::<6>::new(0b101111),
        mvvmafunct6::MVV_VMADD => BitVector::<6>::new(0b101001),
        mvvmafunct6::MVV_VNMSUB => BitVector::<6>::new(0b101011),
    }
}
fn encdec_mvxfunct6(v: mvxfunct6) -> BitVector<6> {
    match v {
        mvxfunct6::MVX_VAADDU => BitVector::<6>::new(0b001000),
        mvxfunct6::MVX_VAADD => BitVector::<6>::new(0b001001),
        mvxfunct6::MVX_VASUBU => BitVector::<6>::new(0b001010),
        mvxfunct6::MVX_VASUB => BitVector::<6>::new(0b001011),
        mvxfunct6::MVX_VSLIDE1UP => BitVector::<6>::new(0b001110),
        mvxfunct6::MVX_VSLIDE1DOWN => BitVector::<6>::new(0b001111),
        mvxfunct6::MVX_VMUL => BitVector::<6>::new(0b100101),
        mvxfunct6::MVX_VMULH => BitVector::<6>::new(0b100111),
        mvxfunct6::MVX_VMULHU => BitVector::<6>::new(0b100100),
        mvxfunct6::MVX_VMULHSU => BitVector::<6>::new(0b100110),
        mvxfunct6::MVX_VDIVU => BitVector::<6>::new(0b100000),
        mvxfunct6::MVX_VDIV => BitVector::<6>::new(0b100001),
        mvxfunct6::MVX_VREMU => BitVector::<6>::new(0b100010),
        mvxfunct6::MVX_VREM => BitVector::<6>::new(0b100011),
    }
}
fn encdec_mvxmafunct6(v: mvxmafunct6) -> BitVector<6> {
    match v {
        mvxmafunct6::MVX_VMACC => BitVector::<6>::new(0b101101),
        mvxmafunct6::MVX_VNMSAC => BitVector::<6>::new(0b101111),
        mvxmafunct6::MVX_VMADD => BitVector::<6>::new(0b101001),
        mvxmafunct6::MVX_VNMSUB => BitVector::<6>::new(0b101011),
    }
}
fn encdec_nifunct6(v: nifunct6) -> BitVector<6> {
    match v {
        nifunct6::NI_VNCLIPU => BitVector::<6>::new(0b101110),
        nifunct6::NI_VNCLIP => BitVector::<6>::new(0b101111),
    }
}
fn encdec_nisfunct6(v: nisfunct6) -> BitVector<6> {
    match v {
        nisfunct6::NIS_VNSRL => BitVector::<6>::new(0b101100),
        nisfunct6::NIS_VNSRA => BitVector::<6>::new(0b101101),
    }
}
fn encdec_ntl(v: ntl_type) -> BitVector<5> {
    match v {
        ntl_type::NTL_P1 => BitVector::<5>::new(0b00010),
        ntl_type::NTL_PALL => BitVector::<5>::new(0b00011),
        ntl_type::NTL_S1 => BitVector::<5>::new(0b00100),
        ntl_type::NTL_ALL => BitVector::<5>::new(0b00101),
    }
}
fn encdec_nvfunct6(v: nvfunct6) -> BitVector<6> {
    match v {
        nvfunct6::NV_VNCLIPU => BitVector::<6>::new(0b101110),
        nvfunct6::NV_VNCLIP => BitVector::<6>::new(0b101111),
    }
}
fn encdec_nvsfunct6(v: nvsfunct6) -> BitVector<6> {
    match v {
        nvsfunct6::NVS_VNSRL => BitVector::<6>::new(0b101100),
        nvsfunct6::NVS_VNSRA => BitVector::<6>::new(0b101101),
    }
}
fn encdec_nxfunct6(v: nxfunct6) -> BitVector<6> {
    match v {
        nxfunct6::NX_VNCLIPU => BitVector::<6>::new(0b101110),
        nxfunct6::NX_VNCLIP => BitVector::<6>::new(0b101111),
    }
}
fn encdec_nxsfunct6(v: nxsfunct6) -> BitVector<6> {
    match v {
        nxsfunct6::NXS_VNSRL => BitVector::<6>::new(0b101100),
        nxsfunct6::NXS_VNSRA => BitVector::<6>::new(0b101101),
    }
}
fn encdec_rfvvfunct6(v: rfvvfunct6) -> BitVector<6> {
    match v {
        rfvvfunct6::FVV_VFREDOSUM => BitVector::<6>::new(0b000011),
        rfvvfunct6::FVV_VFREDUSUM => BitVector::<6>::new(0b000001),
        rfvvfunct6::FVV_VFREDMAX => BitVector::<6>::new(0b000111),
        rfvvfunct6::FVV_VFREDMIN => BitVector::<6>::new(0b000101),
    }
}
fn encdec_rfwvvfunct6(v: rfwvvfunct6) -> BitVector<6> {
    match v {
        rfwvvfunct6::FVV_VFWREDOSUM => BitVector::<6>::new(0b110011),
        rfwvvfunct6::FVV_VFWREDUSUM => BitVector::<6>::new(0b110001),
    }
}
fn encdec_rivvfunct6(v: rivvfunct6) -> BitVector<6> {
    match v {
        rivvfunct6::IVV_VWREDSUMU => BitVector::<6>::new(0b110000),
        rivvfunct6::IVV_VWREDSUM => BitVector::<6>::new(0b110001),
    }
}
fn encdec_rmvvfunct6(v: rmvvfunct6) -> BitVector<6> {
    match v {
        rmvvfunct6::MVV_VREDSUM => BitVector::<6>::new(0b000000),
        rmvvfunct6::MVV_VREDAND => BitVector::<6>::new(0b000001),
        rmvvfunct6::MVV_VREDOR => BitVector::<6>::new(0b000010),
        rmvvfunct6::MVV_VREDXOR => BitVector::<6>::new(0b000011),
        rmvvfunct6::MVV_VREDMINU => BitVector::<6>::new(0b000100),
        rmvvfunct6::MVV_VREDMIN => BitVector::<6>::new(0b000101),
        rmvvfunct6::MVV_VREDMAXU => BitVector::<6>::new(0b000110),
        rmvvfunct6::MVV_VREDMAX => BitVector::<6>::new(0b000111),
    }
}
fn encdec_rounding_mode(v: rounding_mode) -> BitVector<3> {
    match v {
        rounding_mode::RM_RNE => BitVector::<3>::new(0b000),
        rounding_mode::RM_RTZ => BitVector::<3>::new(0b001),
        rounding_mode::RM_RDN => BitVector::<3>::new(0b010),
        rounding_mode::RM_RUP => BitVector::<3>::new(0b011),
        rounding_mode::RM_RMM => BitVector::<3>::new(0b100),
        rounding_mode::RM_DYN => BitVector::<3>::new(0b111),
    }
}
fn encdec_uop(v: uop) -> BitVector<7> {
    match v {
        uop::LUI => BitVector::<7>::new(0b0110111),
        uop::AUIPC => BitVector::<7>::new(0b0010111),
    }
}
fn vext_vs1(v: vextfunct6) -> BitVector<5> {
    match v {
        vextfunct6::VEXT2_ZVF2 => BitVector::<5>::new(0b00110),
        vextfunct6::VEXT2_SVF2 => BitVector::<5>::new(0b00111),
        vextfunct6::VEXT4_ZVF4 => BitVector::<5>::new(0b00100),
        vextfunct6::VEXT4_SVF4 => BitVector::<5>::new(0b00101),
        vextfunct6::VEXT8_ZVF8 => BitVector::<5>::new(0b00010),
        vextfunct6::VEXT8_SVF8 => BitVector::<5>::new(0b00011),
    }
}
fn encdec_vfnunary0_vs1(v: vfnunary0) -> BitVector<5> {
    match v {
        vfnunary0::FNV_CVT_XU_F => BitVector::<5>::new(0b10000),
        vfnunary0::FNV_CVT_X_F => BitVector::<5>::new(0b10001),
        vfnunary0::FNV_CVT_F_XU => BitVector::<5>::new(0b10010),
        vfnunary0::FNV_CVT_F_X => BitVector::<5>::new(0b10011),
        vfnunary0::FNV_CVT_F_F => BitVector::<5>::new(0b10100),
        vfnunary0::FNV_CVT_ROD_F_F => BitVector::<5>::new(0b10101),
        vfnunary0::FNV_CVT_RTZ_XU_F => BitVector::<5>::new(0b10110),
        vfnunary0::FNV_CVT_RTZ_X_F => BitVector::<5>::new(0b10111),
    }
}
fn encdec_vfunary0_vs1(v: vfunary0) -> BitVector<5> {
    match v {
        vfunary0::FV_CVT_XU_F => BitVector::<5>::new(0b00000),
        vfunary0::FV_CVT_X_F => BitVector::<5>::new(0b00001),
        vfunary0::FV_CVT_F_XU => BitVector::<5>::new(0b00010),
        vfunary0::FV_CVT_F_X => BitVector::<5>::new(0b00011),
        vfunary0::FV_CVT_RTZ_XU_F => BitVector::<5>::new(0b00110),
        vfunary0::FV_CVT_RTZ_X_F => BitVector::<5>::new(0b00111),
    }
}
fn encdec_vfunary1_vs1(v: vfunary1) -> BitVector<5> {
    match v {
        vfunary1::FVV_VSQRT => BitVector::<5>::new(0b00000),
        vfunary1::FVV_VRSQRT7 => BitVector::<5>::new(0b00100),
        vfunary1::FVV_VREC7 => BitVector::<5>::new(0b00101),
        vfunary1::FVV_VCLASS => BitVector::<5>::new(0b10000),
    }
}
fn encdec_vfwunary0_vs1(v: vfwunary0) -> BitVector<5> {
    match v {
        vfwunary0::FWV_CVT_XU_F => BitVector::<5>::new(0b01000),
        vfwunary0::FWV_CVT_X_F => BitVector::<5>::new(0b01001),
        vfwunary0::FWV_CVT_F_XU => BitVector::<5>::new(0b01010),
        vfwunary0::FWV_CVT_F_X => BitVector::<5>::new(0b01011),
        vfwunary0::FWV_CVT_F_F => BitVector::<5>::new(0b01100),
        vfwunary0::FWV_CVT_RTZ_XU_F => BitVector::<5>::new(0b01110),
        vfwunary0::FWV_CVT_RTZ_X_F => BitVector::<5>::new(0b01111),
    }
}
fn encdec_vicmpfunct6(v: vicmpfunct6) -> BitVector<6> {
    match v {
        vicmpfunct6::VICMP_VMSEQ => BitVector::<6>::new(0b011000),
        vicmpfunct6::VICMP_VMSNE => BitVector::<6>::new(0b011001),
        vicmpfunct6::VICMP_VMSLEU => BitVector::<6>::new(0b011100),
        vicmpfunct6::VICMP_VMSLE => BitVector::<6>::new(0b011101),
        vicmpfunct6::VICMP_VMSGTU => BitVector::<6>::new(0b011110),
        vicmpfunct6::VICMP_VMSGT => BitVector::<6>::new(0b011111),
    }
}
fn encdec_vifunct6(v: vifunct6) -> BitVector<6> {
    match v {
        vifunct6::VI_VADD => BitVector::<6>::new(0b000000),
        vifunct6::VI_VRSUB => BitVector::<6>::new(0b000011),
        vifunct6::VI_VAND => BitVector::<6>::new(0b001001),
        vifunct6::VI_VOR => BitVector::<6>::new(0b001010),
        vifunct6::VI_VXOR => BitVector::<6>::new(0b001011),
        vifunct6::VI_VSADDU => BitVector::<6>::new(0b100000),
        vifunct6::VI_VSADD => BitVector::<6>::new(0b100001),
        vifunct6::VI_VSLL => BitVector::<6>::new(0b100101),
        vifunct6::VI_VSRL => BitVector::<6>::new(0b101000),
        vifunct6::VI_VSRA => BitVector::<6>::new(0b101001),
        vifunct6::VI_VSSRL => BitVector::<6>::new(0b101010),
        vifunct6::VI_VSSRA => BitVector::<6>::new(0b101011),
    }
}
fn encdec_vimcfunct6(v: vimcfunct6) -> BitVector<6> {
    match v {
        vimcfunct6::VIMC_VMADC => BitVector::<6>::new(0b010001),
    }
}
fn encdec_vimfunct6(v: vimfunct6) -> BitVector<6> {
    match v {
        vimfunct6::VIM_VMADC => BitVector::<6>::new(0b010001),
    }
}
fn encdec_vimsfunct6(v: vimsfunct6) -> BitVector<6> {
    match v {
        vimsfunct6::VIMS_VADC => BitVector::<6>::new(0b010000),
    }
}
fn encdec_visgfunct6(v: visgfunct6) -> BitVector<6> {
    match v {
        visgfunct6::VI_VSLIDEUP => BitVector::<6>::new(0b001110),
        visgfunct6::VI_VSLIDEDOWN => BitVector::<6>::new(0b001111),
        visgfunct6::VI_VRGATHER => BitVector::<6>::new(0b001100),
    }
}
fn encdec_vlewidth(v: vlewidth) -> BitVector<3> {
    match v {
        vlewidth::VLE8 => BitVector::<3>::new(0b000),
        vlewidth::VLE16 => BitVector::<3>::new(0b101),
        vlewidth::VLE32 => BitVector::<3>::new(0b110),
        vlewidth::VLE64 => BitVector::<3>::new(0b111),
    }
}
fn encdec_lsop(v: vmlsop) -> BitVector<7> {
    match v {
        vmlsop::VLM => BitVector::<7>::new(0b0000111),
        vmlsop::VSM => BitVector::<7>::new(0b0100111),
    }
}
fn encdec_vvcmpfunct6(v: vvcmpfunct6) -> BitVector<6> {
    match v {
        vvcmpfunct6::VVCMP_VMSEQ => BitVector::<6>::new(0b011000),
        vvcmpfunct6::VVCMP_VMSNE => BitVector::<6>::new(0b011001),
        vvcmpfunct6::VVCMP_VMSLTU => BitVector::<6>::new(0b011010),
        vvcmpfunct6::VVCMP_VMSLT => BitVector::<6>::new(0b011011),
        vvcmpfunct6::VVCMP_VMSLEU => BitVector::<6>::new(0b011100),
        vvcmpfunct6::VVCMP_VMSLE => BitVector::<6>::new(0b011101),
    }
}
fn encdec_vvfunct6(v: vvfunct6) -> BitVector<6> {
    match v {
        vvfunct6::VV_VADD => BitVector::<6>::new(0b000000),
        vvfunct6::VV_VSUB => BitVector::<6>::new(0b000010),
        vvfunct6::VV_VMINU => BitVector::<6>::new(0b000100),
        vvfunct6::VV_VMIN => BitVector::<6>::new(0b000101),
        vvfunct6::VV_VMAXU => BitVector::<6>::new(0b000110),
        vvfunct6::VV_VMAX => BitVector::<6>::new(0b000111),
        vvfunct6::VV_VAND => BitVector::<6>::new(0b001001),
        vvfunct6::VV_VOR => BitVector::<6>::new(0b001010),
        vvfunct6::VV_VXOR => BitVector::<6>::new(0b001011),
        vvfunct6::VV_VRGATHER => BitVector::<6>::new(0b001100),
        vvfunct6::VV_VRGATHEREI16 => BitVector::<6>::new(0b001110),
        vvfunct6::VV_VSADDU => BitVector::<6>::new(0b100000),
        vvfunct6::VV_VSADD => BitVector::<6>::new(0b100001),
        vvfunct6::VV_VSSUBU => BitVector::<6>::new(0b100010),
        vvfunct6::VV_VSSUB => BitVector::<6>::new(0b100011),
        vvfunct6::VV_VSLL => BitVector::<6>::new(0b100101),
        vvfunct6::VV_VSMUL => BitVector::<6>::new(0b100111),
        vvfunct6::VV_VSRL => BitVector::<6>::new(0b101000),
        vvfunct6::VV_VSRA => BitVector::<6>::new(0b101001),
        vvfunct6::VV_VSSRL => BitVector::<6>::new(0b101010),
        vvfunct6::VV_VSSRA => BitVector::<6>::new(0b101011),
    }
}
fn encdec_vvmcfunct6(v: vvmcfunct6) -> BitVector<6> {
    match v {
        vvmcfunct6::VVMC_VMADC => BitVector::<6>::new(0b010001),
        vvmcfunct6::VVMC_VMSBC => BitVector::<6>::new(0b010011),
    }
}
fn encdec_vvmfunct6(v: vvmfunct6) -> BitVector<6> {
    match v {
        vvmfunct6::VVM_VMADC => BitVector::<6>::new(0b010001),
        vvmfunct6::VVM_VMSBC => BitVector::<6>::new(0b010011),
    }
}
fn encdec_vvmsfunct6(v: vvmsfunct6) -> BitVector<6> {
    match v {
        vvmsfunct6::VVMS_VADC => BitVector::<6>::new(0b010000),
        vvmsfunct6::VVMS_VSBC => BitVector::<6>::new(0b010010),
    }
}
fn encdec_vxcmpfunct6(v: vxcmpfunct6) -> BitVector<6> {
    match v {
        vxcmpfunct6::VXCMP_VMSEQ => BitVector::<6>::new(0b011000),
        vxcmpfunct6::VXCMP_VMSNE => BitVector::<6>::new(0b011001),
        vxcmpfunct6::VXCMP_VMSLTU => BitVector::<6>::new(0b011010),
        vxcmpfunct6::VXCMP_VMSLT => BitVector::<6>::new(0b011011),
        vxcmpfunct6::VXCMP_VMSLEU => BitVector::<6>::new(0b011100),
        vxcmpfunct6::VXCMP_VMSLE => BitVector::<6>::new(0b011101),
        vxcmpfunct6::VXCMP_VMSGTU => BitVector::<6>::new(0b011110),
        vxcmpfunct6::VXCMP_VMSGT => BitVector::<6>::new(0b011111),
    }
}
fn encdec_vxfunct6(v: vxfunct6) -> BitVector<6> {
    match v {
        vxfunct6::VX_VADD => BitVector::<6>::new(0b000000),
        vxfunct6::VX_VSUB => BitVector::<6>::new(0b000010),
        vxfunct6::VX_VRSUB => BitVector::<6>::new(0b000011),
        vxfunct6::VX_VMINU => BitVector::<6>::new(0b000100),
        vxfunct6::VX_VMIN => BitVector::<6>::new(0b000101),
        vxfunct6::VX_VMAXU => BitVector::<6>::new(0b000110),
        vxfunct6::VX_VMAX => BitVector::<6>::new(0b000111),
        vxfunct6::VX_VAND => BitVector::<6>::new(0b001001),
        vxfunct6::VX_VOR => BitVector::<6>::new(0b001010),
        vxfunct6::VX_VXOR => BitVector::<6>::new(0b001011),
        vxfunct6::VX_VSADDU => BitVector::<6>::new(0b100000),
        vxfunct6::VX_VSADD => BitVector::<6>::new(0b100001),
        vxfunct6::VX_VSSUBU => BitVector::<6>::new(0b100010),
        vxfunct6::VX_VSSUB => BitVector::<6>::new(0b100011),
        vxfunct6::VX_VSLL => BitVector::<6>::new(0b100101),
        vxfunct6::VX_VSMUL => BitVector::<6>::new(0b100111),
        vxfunct6::VX_VSRL => BitVector::<6>::new(0b101000),
        vxfunct6::VX_VSRA => BitVector::<6>::new(0b101001),
        vxfunct6::VX_VSSRL => BitVector::<6>::new(0b101010),
        vxfunct6::VX_VSSRA => BitVector::<6>::new(0b101011),
    }
}
fn encdec_vxmcfunct6(v: vxmcfunct6) -> BitVector<6> {
    match v {
        vxmcfunct6::VXMC_VMADC => BitVector::<6>::new(0b010001),
        vxmcfunct6::VXMC_VMSBC => BitVector::<6>::new(0b010011),
    }
}
fn encdec_vxmfunct6(v: vxmfunct6) -> BitVector<6> {
    match v {
        vxmfunct6::VXM_VMADC => BitVector::<6>::new(0b010001),
        vxmfunct6::VXM_VMSBC => BitVector::<6>::new(0b010011),
    }
}
fn encdec_vxmsfunct6(v: vxmsfunct6) -> BitVector<6> {
    match v {
        vxmsfunct6::VXMS_VADC => BitVector::<6>::new(0b010000),
        vxmsfunct6::VXMS_VSBC => BitVector::<6>::new(0b010010),
    }
}
fn encdec_vxsgfunct6(v: vxsgfunct6) -> BitVector<6> {
    match v {
        vxsgfunct6::VX_VSLIDEUP => BitVector::<6>::new(0b001110),
        vxsgfunct6::VX_VSLIDEDOWN => BitVector::<6>::new(0b001111),
        vxsgfunct6::VX_VRGATHER => BitVector::<6>::new(0b001100),
    }
}
fn encdec_wmvvfunct6(v: wmvvfunct6) -> BitVector<6> {
    match v {
        wmvvfunct6::WMVV_VWMACCU => BitVector::<6>::new(0b111100),
        wmvvfunct6::WMVV_VWMACC => BitVector::<6>::new(0b111101),
        wmvvfunct6::WMVV_VWMACCSU => BitVector::<6>::new(0b111111),
    }
}
fn encdec_wmvxfunct6(v: wmvxfunct6) -> BitVector<6> {
    match v {
        wmvxfunct6::WMVX_VWMACCU => BitVector::<6>::new(0b111100),
        wmvxfunct6::WMVX_VWMACC => BitVector::<6>::new(0b111101),
        wmvxfunct6::WMVX_VWMACCUS => BitVector::<6>::new(0b111110),
        wmvxfunct6::WMVX_VWMACCSU => BitVector::<6>::new(0b111111),
    }
}
fn encdec_wrsop(v: wrsop) -> BitVector<12> {
    match v {
        wrsop::WRS_STO => BitVector::<12>::new(0b000000011101),
        wrsop::WRS_NTO => BitVector::<12>::new(0b000000001101),
    }
}
fn encdec_wvfunct6(v: wvfunct6) -> BitVector<6> {
    match v {
        wvfunct6::WV_VADD => BitVector::<6>::new(0b110101),
        wvfunct6::WV_VSUB => BitVector::<6>::new(0b110111),
        wvfunct6::WV_VADDU => BitVector::<6>::new(0b110100),
        wvfunct6::WV_VSUBU => BitVector::<6>::new(0b110110),
    }
}
fn encdec_wvvfunct6(v: wvvfunct6) -> BitVector<6> {
    match v {
        wvvfunct6::WVV_VADD => BitVector::<6>::new(0b110001),
        wvvfunct6::WVV_VSUB => BitVector::<6>::new(0b110011),
        wvvfunct6::WVV_VADDU => BitVector::<6>::new(0b110000),
        wvvfunct6::WVV_VSUBU => BitVector::<6>::new(0b110010),
        wvvfunct6::WVV_VWMUL => BitVector::<6>::new(0b111011),
        wvvfunct6::WVV_VWMULU => BitVector::<6>::new(0b111000),
        wvvfunct6::WVV_VWMULSU => BitVector::<6>::new(0b111010),
    }
}
fn encdec_wvxfunct6(v: wvxfunct6) -> BitVector<6> {
    match v {
        wvxfunct6::WVX_VADD => BitVector::<6>::new(0b110001),
        wvxfunct6::WVX_VSUB => BitVector::<6>::new(0b110011),
        wvxfunct6::WVX_VADDU => BitVector::<6>::new(0b110000),
        wvxfunct6::WVX_VSUBU => BitVector::<6>::new(0b110010),
        wvxfunct6::WVX_VWMUL => BitVector::<6>::new(0b111011),
        wvxfunct6::WVX_VWMULU => BitVector::<6>::new(0b111000),
        wvxfunct6::WVX_VWMULSU => BitVector::<6>::new(0b111010),
    }
}
fn encdec_wxfunct6(v: wxfunct6) -> BitVector<6> {
    match v {
        wxfunct6::WX_VADD => BitVector::<6>::new(0b110101),
        wxfunct6::WX_VSUB => BitVector::<6>::new(0b110111),
        wxfunct6::WX_VADDU => BitVector::<6>::new(0b110100),
        wxfunct6::WX_VSUBU => BitVector::<6>::new(0b110110),
    }
}
fn encdec_zicondop(v: zicondop) -> BitVector<3> {
    match v {
        zicondop::CZERO_EQZ => BitVector::<3>::new(0b101),
        zicondop::CZERO_NEZ => BitVector::<3>::new(0b111),
    }
}
fn encdec_zilx_mode(v: zilx_mode) -> BitVector<5> {
    match v {
        zilx_mode::ZILX_UNSCALED => BitVector::<5>::new(0b10010),
        zilx_mode::ZILX_SCALED => BitVector::<5>::new(0b11010),
        zilx_mode::ZILX_SCALED_UW => BitVector::<5>::new(0b11110),
    }
}
fn encdec_zvabd_vabd_func6(v: zvabd_vabd_func6) -> BitVector<6> {
    match v {
        zvabd_vabd_func6::VABD => BitVector::<6>::new(0b010101),
        zvabd_vabd_func6::VABDU => BitVector::<6>::new(0b010110),
    }
}
fn encdec_zvabd_vwabda_func6(v: zvabd_vwabda_func6) -> BitVector<6> {
    match v {
        zvabd_vwabda_func6::VWABDA => BitVector::<6>::new(0b111101),
        zvabd_vwabda_func6::VWABDAU => BitVector::<6>::new(0b111110),
    }
}
fn encdec_vaesdf(v: zvk_vaesdf_funct6) -> BitVector<6> {
    match v {
        zvk_vaesdf_funct6::ZVK_VAESDF_VV => BitVector::<6>::new(0b101000),
        zvk_vaesdf_funct6::ZVK_VAESDF_VS => BitVector::<6>::new(0b101001),
    }
}
fn encdec_vaesdm(v: zvk_vaesdm_funct6) -> BitVector<6> {
    match v {
        zvk_vaesdm_funct6::ZVK_VAESDM_VV => BitVector::<6>::new(0b101000),
        zvk_vaesdm_funct6::ZVK_VAESDM_VS => BitVector::<6>::new(0b101001),
    }
}
fn encdec_vaesef(v: zvk_vaesef_funct6) -> BitVector<6> {
    match v {
        zvk_vaesef_funct6::ZVK_VAESEF_VV => BitVector::<6>::new(0b101000),
        zvk_vaesef_funct6::ZVK_VAESEF_VS => BitVector::<6>::new(0b101001),
    }
}
fn encdec_vaesem(v: zvk_vaesem_funct6) -> BitVector<6> {
    match v {
        zvk_vaesem_funct6::ZVK_VAESEM_VV => BitVector::<6>::new(0b101000),
        zvk_vaesem_funct6::ZVK_VAESEM_VS => BitVector::<6>::new(0b101001),
    }
}
fn encdec_vsha2(v: zvk_vsha2_funct6) -> BitVector<6> {
    match v {
        zvk_vsha2_funct6::ZVK_VSHA2CH_VV => BitVector::<6>::new(0b101110),
        zvk_vsha2_funct6::ZVK_VSHA2CL_VV => BitVector::<6>::new(0b101111),
    }
}
fn encode_rtype(rs2: regidx, rs1: regidx, rd: regidx, _arg3: rop) -> crate::Result<u32> {
    match _arg3 {
        rop::ADD => Ok(0b0110011_u32
            | (encdec_reg(rd).val << 7)
            | (0b000_u32 << 12)
            | (encdec_reg(rs1).val << 15)
            | (encdec_reg(rs2).val << 20)
            | (0b0000000_u32 << 25)),
        rop::SLT => Ok(0b0110011_u32
            | (encdec_reg(rd).val << 7)
            | (0b010_u32 << 12)
            | (encdec_reg(rs1).val << 15)
            | (encdec_reg(rs2).val << 20)
            | (0b0000000_u32 << 25)),
        rop::SLTU => Ok(0b0110011_u32
            | (encdec_reg(rd).val << 7)
            | (0b011_u32 << 12)
            | (encdec_reg(rs1).val << 15)
            | (encdec_reg(rs2).val << 20)
            | (0b0000000_u32 << 25)),
        rop::AND => Ok(0b0110011_u32
            | (encdec_reg(rd).val << 7)
            | (0b111_u32 << 12)
            | (encdec_reg(rs1).val << 15)
            | (encdec_reg(rs2).val << 20)
            | (0b0000000_u32 << 25)),
        rop::OR => Ok(0b0110011_u32
            | (encdec_reg(rd).val << 7)
            | (0b110_u32 << 12)
            | (encdec_reg(rs1).val << 15)
            | (encdec_reg(rs2).val << 20)
            | (0b0000000_u32 << 25)),
        rop::XOR => Ok(0b0110011_u32
            | (encdec_reg(rd).val << 7)
            | (0b100_u32 << 12)
            | (encdec_reg(rs1).val << 15)
            | (encdec_reg(rs2).val << 20)
            | (0b0000000_u32 << 25)),
        rop::SLL => Ok(0b0110011_u32
            | (encdec_reg(rd).val << 7)
            | (0b001_u32 << 12)
            | (encdec_reg(rs1).val << 15)
            | (encdec_reg(rs2).val << 20)
            | (0b0000000_u32 << 25)),
        rop::SRL => Ok(0b0110011_u32
            | (encdec_reg(rd).val << 7)
            | (0b101_u32 << 12)
            | (encdec_reg(rs1).val << 15)
            | (encdec_reg(rs2).val << 20)
            | (0b0000000_u32 << 25)),
        rop::SUB => Ok(0b0110011_u32
            | (encdec_reg(rd).val << 7)
            | (0b000_u32 << 12)
            | (encdec_reg(rs1).val << 15)
            | (encdec_reg(rs2).val << 20)
            | (0b0100000_u32 << 25)),
        rop::SRA => Ok(0b0110011_u32
            | (encdec_reg(rd).val << 7)
            | (0b101_u32 << 12)
            | (encdec_reg(rs1).val << 15)
            | (encdec_reg(rs2).val << 20)
            | (0b0100000_u32 << 25)),
    }
}
fn encode_zba_rtypeuw(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    shamt: shamt_zba,
    ctx: &Context,
) -> crate::Result<u32> {
    match shamt.val {
        0b00 => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zba)) {
                return err!("required extension Zba");
            }
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b0111011_u32
                | (encdec_reg(rd).val << 7)
                | (0b000_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0000100_u32 << 25))
        }
        _ => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zba)) {
                return err!("required extension Zba");
            }
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }
            if !(shamt != BitVector::<2>::new(0b00)) {
                return err!("argument `shamt` must not be zero");
            }

            Ok(0b0111011_u32
                | (encdec_reg(rd).val << 7)
                | (0b0_u32 << 12)
                | (shamt.val << 13)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0010000_u32 << 25))
        }
    }
}
fn encode_itype(imm: BitVector<12>, rs1: regidx, rd: regidx, op: iop) -> crate::Result<u32> {
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (encdec_iop(op).val << 12)
        | (encdec_reg(rs1).val << 15)
        | (imm.val << 20))
}
fn encode_addiw(imm: BitVector<12>, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    Ok(0b0011011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (imm.val << 20))
}
fn encode_rtypew(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    _arg3: ropw,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        ropw::ADDW => {
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b0111011_u32
                | (encdec_reg(rd).val << 7)
                | (0b000_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0000000_u32 << 25))
        }
        ropw::SUBW => {
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b0111011_u32
                | (encdec_reg(rd).val << 7)
                | (0b000_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0100000_u32 << 25))
        }
        ropw::SLLW => {
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b0111011_u32
                | (encdec_reg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0000000_u32 << 25))
        }
        ropw::SRLW => {
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b0111011_u32
                | (encdec_reg(rd).val << 7)
                | (0b101_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0000000_u32 << 25))
        }
        ropw::SRAW => {
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b0111011_u32
                | (encdec_reg(rd).val << 7)
                | (0b101_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0100000_u32 << 25))
        }
    }
}
fn encode_aes32dsi(
    bs: BitVector<2>,
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknd)) {
        return err!("required extension Zknd");
    }
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b10101_u32 << 25)
        | (bs.val << 30))
}
fn encode_aes32dsmi(
    bs: BitVector<2>,
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknd)) {
        return err!("required extension Zknd");
    }
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b10111_u32 << 25)
        | (bs.val << 30))
}
fn encode_aes32esi(
    bs: BitVector<2>,
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zkne)) {
        return err!("required extension Zkne");
    }
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b10001_u32 << 25)
        | (bs.val << 30))
}
fn encode_aes32esmi(
    bs: BitVector<2>,
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zkne)) {
        return err!("required extension Zkne");
    }
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b10011_u32 << 25)
        | (bs.val << 30))
}
fn encode_aes64ds(rs2: regidx, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknd)) {
        return err!("required extension Zknd");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0011101_u32 << 25))
}
fn encode_aes64dsm(rs2: regidx, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknd)) {
        return err!("required extension Zknd");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0011111_u32 << 25))
}
fn encode_aes64es(rs2: regidx, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zkne)) {
        return err!("required extension Zkne");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0011001_u32 << 25))
}
fn encode_aes64esm(rs2: regidx, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zkne)) {
        return err!("required extension Zkne");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0011011_u32 << 25))
}
fn encode_aes64im(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknd)) {
        return err!("required extension Zknd");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b001100000000_u32 << 20))
}
fn encode_aes64ks1i(
    rnum: BitVector<4>,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zkne))
        || (is_extension_enabled(ctx, Extension::Ext_Zknd)))
    {
        return err!("required at least one of extension: Zkne or Zknd");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    if !(rnum.val < 11) {
        return err!("argument `rnum` must be less than 11");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (rnum.val << 20)
        | (0b00110001_u32 << 24))
}
fn encode_aes64ks2(rs2: regidx, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zkne))
        || (is_extension_enabled(ctx, Extension::Ext_Zknd)))
    {
        return err!("required at least one of extension: Zkne or Zknd");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0111111_u32 << 25))
}
fn encode_amo(
    op: amoop,
    aq: bool,
    rl: bool,
    rs2: regidx,
    rs1: regidx,
    size: word_width_wide,
    rd: regidx,
) -> crate::Result<u32> {
    Ok(0b0101111_u32
        | (encdec_reg(rd).val << 7)
        | (width_enc_wide(size).val << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (bool_bit(rl).val << 25)
        | (bool_bit(aq).val << 26)
        | (encdec_amoop(op).val << 27))
}
fn encode_zbb_rtype(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    _arg3: brop_zbb,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        brop_zbb::ANDN => {
            if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
                || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
            {
                return err!("required at least one of extension: Zbb or Zbkb");
            }

            Ok(0b0110011_u32
                | (encdec_reg(rd).val << 7)
                | (0b111_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0100000_u32 << 25))
        }
        brop_zbb::ORN => {
            if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
                || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
            {
                return err!("required at least one of extension: Zbb or Zbkb");
            }

            Ok(0b0110011_u32
                | (encdec_reg(rd).val << 7)
                | (0b110_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0100000_u32 << 25))
        }
        brop_zbb::XNOR => {
            if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
                || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
            {
                return err!("required at least one of extension: Zbb or Zbkb");
            }

            Ok(0b0110011_u32
                | (encdec_reg(rd).val << 7)
                | (0b100_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0100000_u32 << 25))
        }
        brop_zbb::MAX => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
                return err!("required extension Zbb");
            }

            Ok(0b0110011_u32
                | (encdec_reg(rd).val << 7)
                | (0b110_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0000101_u32 << 25))
        }
        brop_zbb::MAXU => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
                return err!("required extension Zbb");
            }

            Ok(0b0110011_u32
                | (encdec_reg(rd).val << 7)
                | (0b111_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0000101_u32 << 25))
        }
        brop_zbb::MIN => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
                return err!("required extension Zbb");
            }

            Ok(0b0110011_u32
                | (encdec_reg(rd).val << 7)
                | (0b100_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0000101_u32 << 25))
        }
        brop_zbb::MINU => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
                return err!("required extension Zbb");
            }

            Ok(0b0110011_u32
                | (encdec_reg(rd).val << 7)
                | (0b101_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0000101_u32 << 25))
        }
        brop_zbb::ROL => {
            if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
                || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
            {
                return err!("required at least one of extension: Zbb or Zbkb");
            }

            Ok(0b0110011_u32
                | (encdec_reg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0110000_u32 << 25))
        }
        brop_zbb::ROR => {
            if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
                || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
            {
                return err!("required at least one of extension: Zbb or Zbkb");
            }

            Ok(0b0110011_u32
                | (encdec_reg(rd).val << 7)
                | (0b101_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0110000_u32 << 25))
        }
    }
}
fn encode_utype(imm: BitVector<20>, rd: regidx, op: uop) -> crate::Result<u32> {
    Ok((encdec_uop(op).val << 0) | (encdec_reg(rd).val << 7) | (imm.val << 12))
}
fn encode_zbs_rtype(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    _arg3: brop_zbs,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        brop_zbs::BCLR => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zbs)) {
                return err!("required extension Zbs");
            }

            Ok(0b0110011_u32
                | (encdec_reg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0100100_u32 << 25))
        }
        brop_zbs::BEXT => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zbs)) {
                return err!("required extension Zbs");
            }

            Ok(0b0110011_u32
                | (encdec_reg(rd).val << 7)
                | (0b101_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0100100_u32 << 25))
        }
        brop_zbs::BINV => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zbs)) {
                return err!("required extension Zbs");
            }

            Ok(0b0110011_u32
                | (encdec_reg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0110100_u32 << 25))
        }
        brop_zbs::BSET => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zbs)) {
                return err!("required extension Zbs");
            }

            Ok(0b0110011_u32
                | (encdec_reg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0010100_u32 << 25))
        }
    }
}
fn encode_zbs_iop(
    shamt: BitVector<6>,
    rs1: regidx,
    rd: regidx,
    _arg3: biop_zbs,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        biop_zbs::BCLRI => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zbs)) {
                return err!("required extension Zbs");
            }
            if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
                return err!(
                    "requires 64-bit mode (the context is 32-bit) or bit #5 of argument `shamt` has to be 0b0"
                );
            }

            Ok(0b0010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (shamt.val << 20)
                | (0b010010_u32 << 26))
        }
        biop_zbs::BEXTI => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zbs)) {
                return err!("required extension Zbs");
            }
            if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
                return err!(
                    "requires 64-bit mode (the context is 32-bit) or bit #5 of argument `shamt` has to be 0b0"
                );
            }

            Ok(0b0010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b101_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (shamt.val << 20)
                | (0b010010_u32 << 26))
        }
        biop_zbs::BINVI => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zbs)) {
                return err!("required extension Zbs");
            }
            if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
                return err!(
                    "requires 64-bit mode (the context is 32-bit) or bit #5 of argument `shamt` has to be 0b0"
                );
            }

            Ok(0b0010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (shamt.val << 20)
                | (0b011010_u32 << 26))
        }
        biop_zbs::BSETI => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zbs)) {
                return err!("required extension Zbs");
            }
            if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
                return err!(
                    "requires 64-bit mode (the context is 32-bit) or bit #5 of argument `shamt` has to be 0b0"
                );
            }

            Ok(0b0010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (shamt.val << 20)
                | (0b001010_u32 << 26))
        }
    }
}
fn encode_btype(_arg0: BitVector<13>, rs2: regidx, rs1: regidx, op: bop) -> crate::Result<u32> {
    let actual = BitVector::<1>::from_subword(_arg0.val);
    let expected = BitVector::<1>::new(0b0);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 2 (bit #0 has to be 0b0, got 0b{:01b})",
            actual.val
        );
    }
    let imm = BitVector::<12>::from_subword(_arg0.val >> 1);
    Ok(0b1100011_u32
        | (((imm.val >> 10) & 0b1) << 7)
        | (((imm.val >> 0) & 0b1111) << 8)
        | (encdec_bop(op).val << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (((imm.val >> 4) & 0b111111) << 25)
        | (((imm.val >> 11) & 0b1) << 31))
}
fn encode_bitype(
    _arg0: BitVector<13>,
    cimm: BitVector<5>,
    rs1: regidx,
    op: biop,
    ctx: &Context,
) -> crate::Result<u32> {
    let actual = BitVector::<1>::from_subword(_arg0.val);
    let expected = BitVector::<1>::new(0b0);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 2 (bit #0 has to be 0b0, got 0b{:01b})",
            actual.val
        );
    }
    let imm = BitVector::<12>::from_subword(_arg0.val >> 1);
    if !(is_extension_enabled(ctx, Extension::Ext_Zibi)) {
        return err!("required extension Zibi");
    }
    Ok(0b1100011_u32
        | (((imm.val >> 10) & 0b1) << 7)
        | (((imm.val >> 0) & 0b1111) << 8)
        | (encdec_biop(op).val << 12)
        | (encdec_reg(rs1).val << 15)
        | (cimm.val << 20)
        | (((imm.val >> 4) & 0b111111) << 25)
        | (((imm.val >> 11) & 0b1) << 31))
}
fn encode_brev8(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zbkb)) {
        return err!("required extension Zbkb");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b101_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b011010000111_u32 << 20))
}
fn encode_c_add(rsd: regidx, rs2: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(rs2 != zreg) {
        return err!("argument `rs2` must not be x0");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b10_u32 | (encdec_reg(rs2).val << 2) | (encdec_reg(rsd).val << 7) | (0b1001_u32 << 12))
}
fn encode_c_addi(imm: BitVector<6>, rsd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(rsd != zreg) {
        return err!("argument `rsd` must not be x0");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (((imm.val >> 0) & 0b11111) << 2)
        | (encdec_reg(rsd).val << 7)
        | (((imm.val >> 5) & 0b1) << 12)
        | (0b000_u32 << 13))
}
fn encode_c_addi16sp(nzimm: BitVector<6>, ctx: &Context) -> crate::Result<u32> {
    if !(nzimm != BitVector::<6>::new(0b000000)) {
        return err!("argument `nzimm` must not be zero");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (((nzimm.val >> 1) & 0b1) << 2)
        | (((nzimm.val >> 3) & 0b11) << 3)
        | (((nzimm.val >> 2) & 0b1) << 5)
        | (((nzimm.val >> 0) & 0b1) << 6)
        | (0b00010_u32 << 7)
        | (((nzimm.val >> 5) & 0b1) << 12)
        | (0b011_u32 << 13))
}
fn encode_c_addi4spn(rd: cregidx, nzimm: BitVector<8>, ctx: &Context) -> crate::Result<u32> {
    if !(nzimm != BitVector::<8>::new(0b00000000)) {
        return err!("argument `nzimm` must not be zero");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b00_u32
        | (encdec_creg(rd).val << 2)
        | (((nzimm.val >> 1) & 0b1) << 5)
        | (((nzimm.val >> 0) & 0b1) << 6)
        | (((nzimm.val >> 4) & 0b1111) << 7)
        | (((nzimm.val >> 2) & 0b11) << 11)
        | (0b000_u32 << 13))
}
fn encode_c_addiw(imm: BitVector<6>, rsd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(rsd != zreg) {
        return err!("argument `rsd` must not be x0");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (((imm.val >> 0) & 0b11111) << 2)
        | (encdec_reg(rsd).val << 7)
        | (((imm.val >> 5) & 0b1) << 12)
        | (0b001_u32 << 13))
}
fn encode_c_addw(rsd: cregidx, rs2: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (encdec_creg(rs2).val << 2)
        | (0b01_u32 << 5)
        | (encdec_creg(rsd).val << 7)
        | (0b100111_u32 << 10))
}
fn encode_c_and(rsd: cregidx, rs2: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (encdec_creg(rs2).val << 2)
        | (0b11_u32 << 5)
        | (encdec_creg(rsd).val << 7)
        | (0b100011_u32 << 10))
}
fn encode_c_andi(imm: BitVector<6>, rsd: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (((imm.val >> 0) & 0b11111) << 2)
        | (encdec_creg(rsd).val << 7)
        | (0b10_u32 << 10)
        | (((imm.val >> 5) & 0b1) << 12)
        | (0b100_u32 << 13))
}
fn encode_c_beqz(imm: BitVector<8>, rs: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (((imm.val >> 4) & 0b1) << 2)
        | (((imm.val >> 0) & 0b11) << 3)
        | (((imm.val >> 5) & 0b11) << 5)
        | (encdec_creg(rs).val << 7)
        | (((imm.val >> 2) & 0b11) << 10)
        | (((imm.val >> 7) & 0b1) << 12)
        | (0b110_u32 << 13))
}
fn encode_c_bnez(imm: BitVector<8>, rs: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (((imm.val >> 4) & 0b1) << 2)
        | (((imm.val >> 0) & 0b11) << 3)
        | (((imm.val >> 5) & 0b11) << 5)
        | (encdec_creg(rs).val << 7)
        | (((imm.val >> 2) & 0b11) << 10)
        | (((imm.val >> 7) & 0b1) << 12)
        | (0b111_u32 << 13))
}
fn encode_c_ebreak(ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b1001000000000010_u32)
}
fn encode_c_fld(
    uimm: BitVector<5>,
    rs1: cregidx,
    rd: cfregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcd)) {
        return err!("required extension Zcd");
    }
    Ok(0b00_u32
        | (encdec_cfreg(rd).val << 2)
        | (((uimm.val >> 3) & 0b11) << 5)
        | (encdec_creg(rs1).val << 7)
        | (((uimm.val >> 0) & 0b111) << 10)
        | (0b001_u32 << 13))
}
fn encode_c_fldsp(uimm: BitVector<6>, rd: fregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcd)) {
        return err!("required extension Zcd");
    }
    Ok(0b10_u32
        | (((uimm.val >> 3) & 0b111) << 2)
        | (((uimm.val >> 0) & 0b11) << 5)
        | (encdec_freg(rd).val << 7)
        | (((uimm.val >> 2) & 0b1) << 12)
        | (0b001_u32 << 13))
}
fn encode_c_flw(
    uimm: BitVector<5>,
    rs1: cregidx,
    rd: cfregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcf)) {
        return err!("required extension Zcf");
    }
    Ok(0b00_u32
        | (encdec_cfreg(rd).val << 2)
        | (((uimm.val >> 4) & 0b1) << 5)
        | (((uimm.val >> 0) & 0b1) << 6)
        | (encdec_creg(rs1).val << 7)
        | (((uimm.val >> 1) & 0b111) << 10)
        | (0b011_u32 << 13))
}
fn encode_c_flwsp(uimm: BitVector<6>, rd: fregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcf)) {
        return err!("required extension Zcf");
    }
    Ok(0b10_u32
        | (((uimm.val >> 4) & 0b11) << 2)
        | (((uimm.val >> 0) & 0b111) << 4)
        | (encdec_freg(rd).val << 7)
        | (((uimm.val >> 3) & 0b1) << 12)
        | (0b011_u32 << 13))
}
fn encode_c_fsd(
    uimm: BitVector<5>,
    rs1: cregidx,
    rs2: cfregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcd)) {
        return err!("required extension Zcd");
    }
    Ok(0b00_u32
        | (encdec_cfreg(rs2).val << 2)
        | (((uimm.val >> 3) & 0b11) << 5)
        | (encdec_creg(rs1).val << 7)
        | (((uimm.val >> 0) & 0b111) << 10)
        | (0b101_u32 << 13))
}
fn encode_c_fsdsp(uimm: BitVector<6>, rs2: fregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcd)) {
        return err!("required extension Zcd");
    }
    Ok(0b10_u32
        | (encdec_freg(rs2).val << 2)
        | (((uimm.val >> 3) & 0b111) << 7)
        | (((uimm.val >> 0) & 0b111) << 10)
        | (0b101_u32 << 13))
}
fn encode_c_fsw(
    uimm: BitVector<5>,
    rs1: cregidx,
    rs2: cfregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcf)) {
        return err!("required extension Zcf");
    }
    Ok(0b00_u32
        | (encdec_cfreg(rs2).val << 2)
        | (((uimm.val >> 4) & 0b1) << 5)
        | (((uimm.val >> 0) & 0b1) << 6)
        | (encdec_creg(rs1).val << 7)
        | (((uimm.val >> 1) & 0b111) << 10)
        | (0b111_u32 << 13))
}
fn encode_c_fswsp(uimm: BitVector<6>, rs2: fregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcf)) {
        return err!("required extension Zcf");
    }
    Ok(0b10_u32
        | (encdec_freg(rs2).val << 2)
        | (((uimm.val >> 4) & 0b11) << 7)
        | (((uimm.val >> 0) & 0b1111) << 9)
        | (0b111_u32 << 13))
}
fn encode_c_illegal(s: BitVector<16>) -> crate::Result<u32> {
    Ok(s.val)
}
fn encode_c_j(imm: BitVector<11>, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (((imm.val >> 4) & 0b1) << 2)
        | (((imm.val >> 0) & 0b111) << 3)
        | (((imm.val >> 6) & 0b1) << 6)
        | (((imm.val >> 5) & 0b1) << 7)
        | (((imm.val >> 9) & 0b1) << 8)
        | (((imm.val >> 7) & 0b11) << 9)
        | (((imm.val >> 3) & 0b1) << 11)
        | (((imm.val >> 10) & 0b1) << 12)
        | (0b101_u32 << 13))
}
fn encode_c_jal(imm: BitVector<11>, ctx: &Context) -> crate::Result<u32> {
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (((imm.val >> 4) & 0b1) << 2)
        | (((imm.val >> 0) & 0b111) << 3)
        | (((imm.val >> 6) & 0b1) << 6)
        | (((imm.val >> 5) & 0b1) << 7)
        | (((imm.val >> 9) & 0b1) << 8)
        | (((imm.val >> 7) & 0b11) << 9)
        | (((imm.val >> 3) & 0b1) << 11)
        | (((imm.val >> 10) & 0b1) << 12)
        | (0b001_u32 << 13))
}
fn encode_c_jalr(rs1: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(rs1 != zreg) {
        return err!("argument `rs1` must not be x0");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b0000010_u32 | (encdec_reg(rs1).val << 7) | (0b1001_u32 << 12))
}
fn encode_c_jr(rs1: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(rs1 != zreg) {
        return err!("argument `rs1` must not be x0");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b0000010_u32 | (encdec_reg(rs1).val << 7) | (0b1000_u32 << 12))
}
fn encode_c_lbu(
    uimm: BitVector<2>,
    rdc: cregidx,
    rsc1: cregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
        return err!("required extension Zcb");
    }
    Ok(0b00_u32
        | (encdec_creg(rdc).val << 2)
        | (((uimm.val >> 1) & 0b1) << 5)
        | (((uimm.val >> 0) & 0b1) << 6)
        | (encdec_creg(rsc1).val << 7)
        | (0b100000_u32 << 10))
}
fn encode_c_ld(uimm: BitVector<5>, rs1: cregidx, rd: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b00_u32
        | (encdec_creg(rd).val << 2)
        | (((uimm.val >> 3) & 0b11) << 5)
        | (encdec_creg(rs1).val << 7)
        | (((uimm.val >> 0) & 0b111) << 10)
        | (0b011_u32 << 13))
}
fn encode_c_ldsp(uimm: BitVector<6>, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(rd != zreg) {
        return err!("argument `rd` must not be x0");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b10_u32
        | (((uimm.val >> 3) & 0b111) << 2)
        | (((uimm.val >> 0) & 0b11) << 5)
        | (encdec_reg(rd).val << 7)
        | (((uimm.val >> 2) & 0b1) << 12)
        | (0b011_u32 << 13))
}
fn encode_c_lh(
    _arg0: BitVector<2>,
    rdc: cregidx,
    rsc1: cregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    let actual = BitVector::<1>::from_subword(_arg0.val);
    let expected = BitVector::<1>::new(0b0);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 2 (bit #0 has to be 0b0, got 0b{:01b})",
            actual.val
        );
    }
    let uimm1 = BitVector::<1>::from_subword(_arg0.val >> 1);
    if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
        return err!("required extension Zcb");
    }
    Ok(0b00_u32
        | (encdec_creg(rdc).val << 2)
        | (uimm1.val << 5)
        | (0b1_u32 << 6)
        | (encdec_creg(rsc1).val << 7)
        | (0b100001_u32 << 10))
}
fn encode_c_lhu(
    _arg0: BitVector<2>,
    rdc: cregidx,
    rsc1: cregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    let actual = BitVector::<1>::from_subword(_arg0.val);
    let expected = BitVector::<1>::new(0b0);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 2 (bit #0 has to be 0b0, got 0b{:01b})",
            actual.val
        );
    }
    let uimm1 = BitVector::<1>::from_subword(_arg0.val >> 1);
    if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
        return err!("required extension Zcb");
    }
    Ok(0b00_u32
        | (encdec_creg(rdc).val << 2)
        | (uimm1.val << 5)
        | (0b0_u32 << 6)
        | (encdec_creg(rsc1).val << 7)
        | (0b100001_u32 << 10))
}
fn encode_c_li(imm: BitVector<6>, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (((imm.val >> 0) & 0b11111) << 2)
        | (encdec_reg(rd).val << 7)
        | (((imm.val >> 5) & 0b1) << 12)
        | (0b010_u32 << 13))
}
fn encode_c_lui(imm: BitVector<6>, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(rd != sp) {
        return err!("argument `rd` must not be sp");
    }
    if !(imm != BitVector::<6>::new(0b000000)) {
        return err!("argument `imm` must not be zero");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (((imm.val >> 0) & 0b11111) << 2)
        | (encdec_reg(rd).val << 7)
        | (((imm.val >> 5) & 0b1) << 12)
        | (0b011_u32 << 13))
}
fn encode_c_lw(uimm: BitVector<5>, rs1: cregidx, rd: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b00_u32
        | (encdec_creg(rd).val << 2)
        | (((uimm.val >> 4) & 0b1) << 5)
        | (((uimm.val >> 0) & 0b1) << 6)
        | (encdec_creg(rs1).val << 7)
        | (((uimm.val >> 1) & 0b111) << 10)
        | (0b010_u32 << 13))
}
fn encode_c_lwsp(uimm: BitVector<6>, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(rd != zreg) {
        return err!("argument `rd` must not be x0");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b10_u32
        | (((uimm.val >> 4) & 0b11) << 2)
        | (((uimm.val >> 0) & 0b111) << 4)
        | (encdec_reg(rd).val << 7)
        | (((uimm.val >> 3) & 0b1) << 12)
        | (0b010_u32 << 13))
}
fn encode_zcmop(mop: BitVector<3>, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcmop)) {
        return err!("required extension Zcmop");
    }
    Ok(0b10000001_u32 | (mop.val << 8) | (0b01100_u32 << 11))
}
fn encode_c_mul(rsdc: cregidx, rsc2: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
        return err!("required extension Zcb");
    }
    if !((is_extension_enabled(ctx, Extension::Ext_M))
        || (is_extension_enabled(ctx, Extension::Ext_Zmmul)))
    {
        return err!("required at least one of extension: M or Zmmul");
    }
    Ok(0b01_u32
        | (encdec_creg(rsc2).val << 2)
        | (0b10_u32 << 5)
        | (encdec_creg(rsdc).val << 7)
        | (0b100111_u32 << 10))
}
fn encode_c_mv(rd: regidx, rs2: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(rs2 != zreg) {
        return err!("argument `rs2` must not be x0");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b10_u32 | (encdec_reg(rs2).val << 2) | (encdec_reg(rd).val << 7) | (0b1000_u32 << 12))
}
fn encode_c_nop(imm: BitVector<6>, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (((imm.val >> 0) & 0b11111) << 2)
        | (0b00000_u32 << 7)
        | (((imm.val >> 5) & 0b1) << 12)
        | (0b000_u32 << 13))
}
fn encode_c_not(rsdc: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
        return err!("required extension Zcb");
    }
    Ok(0b1110101_u32 | (encdec_creg(rsdc).val << 7) | (0b100111_u32 << 10))
}
fn encode_c_ntl(op: ntl_type, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zihintntl)) {
        return err!("required extension Zihintntl");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b10_u32 | (encdec_ntl(op).val << 2) | (0b100100000_u32 << 7))
}
fn encode_c_or(rsd: cregidx, rs2: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (encdec_creg(rs2).val << 2)
        | (0b10_u32 << 5)
        | (encdec_creg(rsd).val << 7)
        | (0b100011_u32 << 10))
}
fn encode_c_sb(
    uimm: BitVector<2>,
    rsc1: cregidx,
    rsc2: cregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
        return err!("required extension Zcb");
    }
    Ok(0b00_u32
        | (encdec_creg(rsc2).val << 2)
        | (((uimm.val >> 1) & 0b1) << 5)
        | (((uimm.val >> 0) & 0b1) << 6)
        | (encdec_creg(rsc1).val << 7)
        | (0b100010_u32 << 10))
}
fn encode_c_sd(
    uimm: BitVector<5>,
    rs1: cregidx,
    rs2: cregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b00_u32
        | (encdec_creg(rs2).val << 2)
        | (((uimm.val >> 3) & 0b11) << 5)
        | (encdec_creg(rs1).val << 7)
        | (((uimm.val >> 0) & 0b111) << 10)
        | (0b111_u32 << 13))
}
fn encode_c_sdsp(uimm: BitVector<6>, rs2: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b10_u32
        | (encdec_reg(rs2).val << 2)
        | (((uimm.val >> 3) & 0b111) << 7)
        | (((uimm.val >> 0) & 0b111) << 10)
        | (0b111_u32 << 13))
}
fn encode_c_sext_b(rsdc: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
        return err!("required extension Zcb");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
        return err!("required extension Zbb");
    }
    Ok(0b1100101_u32 | (encdec_creg(rsdc).val << 7) | (0b100111_u32 << 10))
}
fn encode_c_sext_h(rsdc: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
        return err!("required extension Zcb");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
        return err!("required extension Zbb");
    }
    Ok(0b1101101_u32 | (encdec_creg(rsdc).val << 7) | (0b100111_u32 << 10))
}
fn encode_c_sh(
    _arg0: BitVector<2>,
    rsc1: cregidx,
    rsc2: cregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    let actual = BitVector::<1>::from_subword(_arg0.val);
    let expected = BitVector::<1>::new(0b0);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 2 (bit #0 has to be 0b0, got 0b{:01b})",
            actual.val
        );
    }
    let uimm1 = BitVector::<1>::from_subword(_arg0.val >> 1);
    if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
        return err!("required extension Zcb");
    }
    Ok(0b00_u32
        | (encdec_creg(rsc2).val << 2)
        | (uimm1.val << 5)
        | (0b0_u32 << 6)
        | (encdec_creg(rsc1).val << 7)
        | (0b100011_u32 << 10))
}
fn encode_c_slli(shamt: BitVector<6>, rsd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
        return err!(
            "requires 64-bit mode (the context is 32-bit) or bit #5 of argument `shamt` has to be 0b0"
        );
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b10_u32
        | (((shamt.val >> 0) & 0b11111) << 2)
        | (encdec_reg(rsd).val << 7)
        | (((shamt.val >> 5) & 0b1) << 12)
        | (0b000_u32 << 13))
}
fn encode_c_srai(shamt: BitVector<6>, rsd: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
        return err!(
            "requires 64-bit mode (the context is 32-bit) or bit #5 of argument `shamt` has to be 0b0"
        );
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (((shamt.val >> 0) & 0b11111) << 2)
        | (encdec_creg(rsd).val << 7)
        | (0b01_u32 << 10)
        | (((shamt.val >> 5) & 0b1) << 12)
        | (0b100_u32 << 13))
}
fn encode_c_srli(shamt: BitVector<6>, rsd: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
        return err!(
            "requires 64-bit mode (the context is 32-bit) or bit #5 of argument `shamt` has to be 0b0"
        );
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (((shamt.val >> 0) & 0b11111) << 2)
        | (encdec_creg(rsd).val << 7)
        | (0b00_u32 << 10)
        | (((shamt.val >> 5) & 0b1) << 12)
        | (0b100_u32 << 13))
}
fn encode_c_sspopchk(ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zicfiss)) {
        return err!("required extension Zicfiss");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zcmop)) {
        return err!("required extension Zcmop");
    }
    Ok(0b0110001010000001_u32)
}
fn encode_c_sspush(ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zicfiss)) {
        return err!("required extension Zicfiss");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zcmop)) {
        return err!("required extension Zcmop");
    }
    Ok(0b0110000010000001_u32)
}
fn encode_c_sub(rsd: cregidx, rs2: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (encdec_creg(rs2).val << 2)
        | (0b00_u32 << 5)
        | (encdec_creg(rsd).val << 7)
        | (0b100011_u32 << 10))
}
fn encode_c_subw(rsd: cregidx, rs2: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (encdec_creg(rs2).val << 2)
        | (0b00_u32 << 5)
        | (encdec_creg(rsd).val << 7)
        | (0b100111_u32 << 10))
}
fn encode_c_sw(
    uimm: BitVector<5>,
    rs1: cregidx,
    rs2: cregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b00_u32
        | (encdec_creg(rs2).val << 2)
        | (((uimm.val >> 4) & 0b1) << 5)
        | (((uimm.val >> 0) & 0b1) << 6)
        | (encdec_creg(rs1).val << 7)
        | (((uimm.val >> 1) & 0b111) << 10)
        | (0b110_u32 << 13))
}
fn encode_c_swsp(uimm: BitVector<6>, rs2: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b10_u32
        | (encdec_reg(rs2).val << 2)
        | (((uimm.val >> 4) & 0b11) << 7)
        | (((uimm.val >> 0) & 0b1111) << 9)
        | (0b110_u32 << 13))
}
fn encode_c_xor(rsd: cregidx, rs2: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (encdec_creg(rs2).val << 2)
        | (0b01_u32 << 5)
        | (encdec_creg(rsd).val << 7)
        | (0b100011_u32 << 10))
}
fn encode_c_zext_b(rsdc: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
        return err!("required extension Zcb");
    }
    Ok(0b1100001_u32 | (encdec_creg(rsdc).val << 7) | (0b100111_u32 << 10))
}
fn encode_c_zext_h(rsdc: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
        return err!("required extension Zcb");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
        return err!("required extension Zbb");
    }
    Ok(0b1101001_u32 | (encdec_creg(rsdc).val << 7) | (0b100111_u32 << 10))
}
fn encode_c_zext_w(rsdc: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
        return err!("required extension Zcb");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zba)) {
        return err!("required extension Zba");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    Ok(0b1110001_u32 | (encdec_creg(rsdc).val << 7) | (0b100111_u32 << 10))
}
fn encode_zicbom(cbop: cbop_zicbom, rs1: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zicbom)) {
        return err!("required extension Zicbom");
    }
    Ok(0b010000000001111_u32 | (encdec_reg(rs1).val << 15) | (encdec_cbop(cbop).val << 20))
}
fn encode_zicboz(rs1: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zicboz)) {
        return err!("required extension Zicboz");
    }
    Ok(0b010000000001111_u32 | (encdec_reg(rs1).val << 15) | (0b000000000100_u32 << 20))
}
fn encode_clmul(rs2: regidx, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zbc))
        || (is_extension_enabled(ctx, Extension::Ext_Zbkc)))
    {
        return err!("required at least one of extension: Zbc or Zbkc");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0000101_u32 << 25))
}
fn encode_clmulh(rs2: regidx, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zbc))
        || (is_extension_enabled(ctx, Extension::Ext_Zbkc)))
    {
        return err!("required at least one of extension: Zbc or Zbkc");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b011_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0000101_u32 << 25))
}
fn encode_clmulr(rs2: regidx, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zbc)) {
        return err!("required extension Zbc");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b010_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0000101_u32 << 25))
}
fn encode_clz(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
        return err!("required extension Zbb");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b011000000000_u32 << 20))
}
fn encode_clzw(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
        return err!("required extension Zbb");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    Ok(0b0011011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b011000000000_u32 << 20))
}
fn encode_cpop(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
        return err!("required extension Zbb");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b011000000010_u32 << 20))
}
fn encode_cpopw(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
        return err!("required extension Zbb");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    Ok(0b0011011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b011000000010_u32 << 20))
}
fn encode_csrreg(
    csr: csreg,
    rs1: regidx,
    rd: regidx,
    op: csrop,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zicsr)) {
        return err!("required extension Zicsr");
    }
    Ok(0b1110011_u32
        | (encdec_reg(rd).val << 7)
        | (encdec_csrop(op).val << 12)
        | (0b0_u32 << 14)
        | (encdec_reg(rs1).val << 15)
        | (csr.val << 20))
}
fn encode_csrimm(
    csr: csreg,
    imm: BitVector<5>,
    rd: regidx,
    op: csrop,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zicsr)) {
        return err!("required extension Zicsr");
    }
    Ok(0b1110011_u32
        | (encdec_reg(rd).val << 7)
        | (encdec_csrop(op).val << 12)
        | (0b1_u32 << 14)
        | (imm.val << 15)
        | (csr.val << 20))
}
fn encode_ctz(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
        return err!("required extension Zbb");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b011000000001_u32 << 20))
}
fn encode_ctzw(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
        return err!("required extension Zbb");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    Ok(0b0011011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b011000000001_u32 << 20))
}
fn encode_zicond_rtype(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    op: zicondop,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zicond)) {
        return err!("required extension Zicond");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (encdec_zicondop(op).val << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0000111_u32 << 25))
}
fn encode_div(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    is_unsigned: bool,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_M)) {
        return err!("required extension M");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (bool_bit(is_unsigned).val << 12)
        | (0b10_u32 << 13)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0000001_u32 << 25))
}
fn encode_divw(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    is_unsigned: bool,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_M)) {
        return err!("required extension M");
    }
    Ok(0b0111011_u32
        | (encdec_reg(rd).val << 7)
        | (bool_bit(is_unsigned).val << 12)
        | (0b10_u32 << 13)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0000001_u32 << 25))
}
fn encode_ebreak() -> crate::Result<u32> {
    Ok(0b00000000000100000000000001110011_u32)
}
fn encode_ecall() -> crate::Result<u32> {
    Ok(0b00000000000000000000000001110011_u32)
}
fn encode_f_bin_f_type_d(
    rs2: fregidx,
    rs1: fregidx,
    rd: fregidx,
    _arg3: f_bin_f_op_D,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        f_bin_f_op_D::FSGNJ_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (0b000_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0010001_u32 << 25))
        }
        f_bin_f_op_D::FSGNJN_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0010001_u32 << 25))
        }
        f_bin_f_op_D::FSGNJX_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (0b010_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0010001_u32 << 25))
        }
        f_bin_f_op_D::FMIN_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (0b000_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0010101_u32 << 25))
        }
        f_bin_f_op_D::FMAX_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0010101_u32 << 25))
        }
    }
}
fn encode_f_bin_f_type_h(
    rs2: fregidx,
    rs1: fregidx,
    rd: fregidx,
    _arg3: f_bin_f_op_H,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        f_bin_f_op_H::FSGNJ_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (0b000_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0010010_u32 << 25))
        }
        f_bin_f_op_H::FSGNJN_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0010010_u32 << 25))
        }
        f_bin_f_op_H::FSGNJX_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (0b010_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0010010_u32 << 25))
        }
        f_bin_f_op_H::FMIN_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (0b000_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0010110_u32 << 25))
        }
        f_bin_f_op_H::FMAX_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0010110_u32 << 25))
        }
    }
}
fn encode_f_bin_type_f_s(
    rs2: fregidx,
    rs1: fregidx,
    rd: fregidx,
    _arg3: f_bin_op_f_S,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        f_bin_op_f_S::FSGNJ_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (0b000_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0010000_u32 << 25))
        }
        f_bin_op_f_S::FSGNJN_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0010000_u32 << 25))
        }
        f_bin_op_f_S::FSGNJX_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (0b010_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0010000_u32 << 25))
        }
        f_bin_op_f_S::FMIN_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (0b000_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0010100_u32 << 25))
        }
        f_bin_op_f_S::FMAX_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0010100_u32 << 25))
        }
    }
}
fn encode_f_bin_rm_type_d(
    rs2: fregidx,
    rs1: fregidx,
    rm: rounding_mode,
    rd: fregidx,
    _arg4: f_bin_rm_op_D,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg4 {
        f_bin_rm_op_D::FADD_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0000001_u32 << 25))
        }
        f_bin_rm_op_D::FSUB_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0000101_u32 << 25))
        }
        f_bin_rm_op_D::FMUL_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0001001_u32 << 25))
        }
        f_bin_rm_op_D::FDIV_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0001101_u32 << 25))
        }
    }
}
fn encode_f_bin_rm_type_h(
    rs2: fregidx,
    rs1: fregidx,
    rm: rounding_mode,
    rd: fregidx,
    _arg4: f_bin_rm_op_H,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg4 {
        f_bin_rm_op_H::FADD_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0000010_u32 << 25))
        }
        f_bin_rm_op_H::FSUB_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0000110_u32 << 25))
        }
        f_bin_rm_op_H::FMUL_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0001010_u32 << 25))
        }
        f_bin_rm_op_H::FDIV_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0001110_u32 << 25))
        }
    }
}
fn encode_f_bin_rm_type_s(
    rs2: fregidx,
    rs1: fregidx,
    rm: rounding_mode,
    rd: fregidx,
    _arg4: f_bin_rm_op_S,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg4 {
        f_bin_rm_op_S::FADD_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0000000_u32 << 25))
        }
        f_bin_rm_op_S::FSUB_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0000100_u32 << 25))
        }
        f_bin_rm_op_S::FMUL_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0001000_u32 << 25))
        }
        f_bin_rm_op_S::FDIV_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b0001100_u32 << 25))
        }
    }
}
fn encode_f_un_x_type_d(
    rs1: fregidx,
    rd: regidx,
    _arg2: f_un_x_op_D,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg2 {
        f_un_x_op_D::FCLASS_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b111000100000_u32 << 20))
        }
        f_un_x_op_D::FMV_X_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)) {
                return err!("required extension D");
            }
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b000_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b111000100000_u32 << 20))
        }
    }
}
fn encode_f_un_x_type_h(
    rs1: fregidx,
    rd: regidx,
    _arg2: f_un_x_op_H,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg2 {
        f_un_x_op_H::FCLASS_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b111001000000_u32 << 20))
        }
        f_un_x_op_H::FMV_X_H => {
            if !((is_extension_enabled(ctx, Extension::Ext_Zfhmin))
                || (is_extension_enabled(ctx, Extension::Ext_Zfbfmin)))
            {
                return err!("required at least one of extension: Zfhmin or Zfbfmin");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b000_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b111001000000_u32 << 20))
        }
    }
}
fn encode_f_un_type_x_s(
    rs1: fregidx,
    rd: regidx,
    _arg2: f_un_op_x_S,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg2 {
        f_un_op_x_S::FCLASS_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b111000000000_u32 << 20))
        }
        f_un_op_x_S::FMV_X_W => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)) {
                return err!("required extension F");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b000_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b111000000000_u32 << 20))
        }
    }
}
fn encode_fcvt_bf16_s(
    rs1: fregidx,
    rm: rounding_mode,
    rd: fregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zfbfmin)) {
        return err!("required extension Zfbfmin");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (encdec_rounding_mode(rm).val << 12)
        | (encdec_freg(rs1).val << 15)
        | (0b010001001000_u32 << 20))
}
fn encode_f_un_rm_ff_type_h(
    rs1: fregidx,
    rm: rounding_mode,
    rd: fregidx,
    _arg3: f_un_rm_ff_op_H,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        f_un_rm_ff_op_H::FSQRT_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b010111000000_u32 << 20))
        }
        f_un_rm_ff_op_H::FCVT_H_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx)
                || is_extension_enabled(ctx, Extension::Ext_Zfhmin)
                || is_extension_enabled(ctx, Extension::Ext_Zhinxmin))
            {
                return err!(
                    "required at least one of extension: Zfh or Zhinx or Zfhmin or Zhinxmin"
                );
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b010001000000_u32 << 20))
        }
        f_un_rm_ff_op_H::FCVT_H_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx)
                || is_extension_enabled(ctx, Extension::Ext_Zfhmin)
                || is_extension_enabled(ctx, Extension::Ext_Zhinxmin))
            {
                return err!(
                    "required at least one of extension: Zfh or Zhinx or Zfhmin or Zhinxmin"
                );
            }
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b010001000001_u32 << 20))
        }
        f_un_rm_ff_op_H::FCVT_S_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx)
                || is_extension_enabled(ctx, Extension::Ext_Zfhmin)
                || is_extension_enabled(ctx, Extension::Ext_Zhinxmin))
            {
                return err!(
                    "required at least one of extension: Zfh or Zhinx or Zfhmin or Zhinxmin"
                );
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b010000000010_u32 << 20))
        }
        f_un_rm_ff_op_H::FCVT_D_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx)
                || is_extension_enabled(ctx, Extension::Ext_Zfhmin)
                || is_extension_enabled(ctx, Extension::Ext_Zhinxmin))
            {
                return err!(
                    "required at least one of extension: Zfh or Zhinx or Zfhmin or Zhinxmin"
                );
            }
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b010000100010_u32 << 20))
        }
    }
}
fn encode_f_un_rm_xf_type_d(
    rs1: regidx,
    rm: rounding_mode,
    rd: fregidx,
    _arg3: f_un_rm_xf_op_D,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        f_un_rm_xf_op_D::FCVT_D_W => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_reg(rs1).val << 15)
                | (0b110100100000_u32 << 20))
        }
        f_un_rm_xf_op_D::FCVT_D_WU => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_reg(rs1).val << 15)
                | (0b110100100001_u32 << 20))
        }
        f_un_rm_xf_op_D::FCVT_D_L => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_reg(rs1).val << 15)
                | (0b110100100010_u32 << 20))
        }
        f_un_rm_xf_op_D::FCVT_D_LU => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_reg(rs1).val << 15)
                | (0b110100100011_u32 << 20))
        }
    }
}
fn encode_f_un_rm_ff_type_d(
    rs1: fregidx,
    rm: rounding_mode,
    rd: fregidx,
    _arg3: f_un_rm_ff_op_D,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        f_un_rm_ff_op_D::FSQRT_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b010110100000_u32 << 20))
        }
        f_un_rm_ff_op_D::FCVT_S_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b010000000001_u32 << 20))
        }
        f_un_rm_ff_op_D::FCVT_D_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b010000100000_u32 << 20))
        }
    }
}
fn encode_f_un_rm_xf_type_h(
    rs1: regidx,
    rm: rounding_mode,
    rd: fregidx,
    _arg3: f_un_rm_xf_op_H,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        f_un_rm_xf_op_H::FCVT_H_W => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_reg(rs1).val << 15)
                | (0b110101000000_u32 << 20))
        }
        f_un_rm_xf_op_H::FCVT_H_WU => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_reg(rs1).val << 15)
                | (0b110101000001_u32 << 20))
        }
        f_un_rm_xf_op_H::FCVT_H_L => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_reg(rs1).val << 15)
                | (0b110101000010_u32 << 20))
        }
        f_un_rm_xf_op_H::FCVT_H_LU => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_reg(rs1).val << 15)
                | (0b110101000011_u32 << 20))
        }
    }
}
fn encode_f_un_rm_fx_type_d(
    rs1: fregidx,
    rm: rounding_mode,
    rd: regidx,
    _arg3: f_un_rm_fx_op_D,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        f_un_rm_fx_op_D::FCVT_W_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b110000100000_u32 << 20))
        }
        f_un_rm_fx_op_D::FCVT_WU_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b110000100001_u32 << 20))
        }
        f_un_rm_fx_op_D::FCVT_L_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b110000100010_u32 << 20))
        }
        f_un_rm_fx_op_D::FCVT_LU_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b110000100011_u32 << 20))
        }
    }
}
fn encode_f_un_rm_fx_type_h(
    rs1: fregidx,
    rm: rounding_mode,
    rd: regidx,
    _arg3: f_un_rm_fx_op_H,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        f_un_rm_fx_op_H::FCVT_W_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b110001000000_u32 << 20))
        }
        f_un_rm_fx_op_H::FCVT_WU_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b110001000001_u32 << 20))
        }
        f_un_rm_fx_op_H::FCVT_L_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b110001000010_u32 << 20))
        }
        f_un_rm_fx_op_H::FCVT_LU_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b110001000011_u32 << 20))
        }
    }
}
fn encode_f_un_rm_fx_type_s(
    rs1: fregidx,
    rm: rounding_mode,
    rd: regidx,
    _arg3: f_un_rm_fx_op_S,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        f_un_rm_fx_op_S::FCVT_W_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b110000000000_u32 << 20))
        }
        f_un_rm_fx_op_S::FCVT_WU_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b110000000001_u32 << 20))
        }
        f_un_rm_fx_op_S::FCVT_L_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b110000000010_u32 << 20))
        }
        f_un_rm_fx_op_S::FCVT_LU_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (0b110000000011_u32 << 20))
        }
    }
}
fn encode_fcvt_s_bf16(
    rs1: fregidx,
    rm: rounding_mode,
    rd: fregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zfbfmin)) {
        return err!("required extension Zfbfmin");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (encdec_rounding_mode(rm).val << 12)
        | (encdec_freg(rs1).val << 15)
        | (0b010000000110_u32 << 20))
}
fn encode_f_un_rm_xf_type_s(
    rs1: regidx,
    rm: rounding_mode,
    rd: fregidx,
    _arg3: f_un_rm_xf_op_S,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        f_un_rm_xf_op_S::FCVT_S_W => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_reg(rs1).val << 15)
                | (0b110100000000_u32 << 20))
        }
        f_un_rm_xf_op_S::FCVT_S_WU => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_reg(rs1).val << 15)
                | (0b110100000001_u32 << 20))
        }
        f_un_rm_xf_op_S::FCVT_S_L => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_reg(rs1).val << 15)
                | (0b110100000010_u32 << 20))
        }
        f_un_rm_xf_op_S::FCVT_S_LU => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b1010011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_reg(rs1).val << 15)
                | (0b110100000011_u32 << 20))
        }
    }
}
fn encode_fcvtmod_w_d(rs1: fregidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_D)) {
        return err!("required extension D");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (0b110000101000_u32 << 20))
}
fn encode_fence(
    fm: BitVector<4>,
    pred: BitVector<4>,
    succ: BitVector<4>,
    rs: regidx,
    rd: regidx,
) -> crate::Result<u32> {
    Ok(0b0001111_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs).val << 15)
        | (succ.val << 20)
        | (pred.val << 24)
        | (fm.val << 28))
}
fn encode_fence_tso() -> crate::Result<u32> {
    Ok(0b10000011001100000000000000001111_u32)
}
fn encode_f_bin_x_type_d(
    rs2: fregidx,
    rs1: fregidx,
    rd: regidx,
    _arg3: f_bin_x_op_D,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        f_bin_x_op_D::FEQ_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b010_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b1010001_u32 << 25))
        }
        f_bin_x_op_D::FLT_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b1010001_u32 << 25))
        }
        f_bin_x_op_D::FLE_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b000_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b1010001_u32 << 25))
        }
    }
}
fn encode_f_bin_x_type_h(
    rs2: fregidx,
    rs1: fregidx,
    rd: regidx,
    _arg3: f_bin_x_op_H,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        f_bin_x_op_H::FEQ_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b010_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b1010010_u32 << 25))
        }
        f_bin_x_op_H::FLT_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b1010010_u32 << 25))
        }
        f_bin_x_op_H::FLE_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b000_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b1010010_u32 << 25))
        }
    }
}
fn encode_f_bin_type_x_s(
    rs2: fregidx,
    rs1: fregidx,
    rd: regidx,
    _arg3: f_bin_op_x_S,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        f_bin_op_x_S::FEQ_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b010_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b1010000_u32 << 25))
        }
        f_bin_op_x_S::FLT_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b1010000_u32 << 25))
        }
        f_bin_op_x_S::FLE_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }

            Ok(0b1010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b000_u32 << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b1010000_u32 << 25))
        }
    }
}
fn encode_load_fp(
    imm: BitVector<12>,
    rs1: regidx,
    rd: fregidx,
    width: word_width,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(((width == 2)
        && ((is_extension_enabled(ctx, Extension::Ext_Zfhmin))
            || (is_extension_enabled(ctx, Extension::Ext_Zfbfmin))))
        || ((width == 4) && (is_extension_enabled(ctx, Extension::Ext_F)))
        || ((!((width == 1) || (width == 2) || (width == 4)))
            && (is_extension_enabled(ctx, Extension::Ext_D))))
    {
        return err!(
            "(argument `width` must be 2 and required at least one of extension: Zfhmin or Zfbfmin) or (argument `width` must be 4 and required extension F) or (not (argument `width` must be 1 or 2 or 4) and required extension D)"
        );
    }
    Ok(0b0000111_u32
        | (encdec_freg(rd).val << 7)
        | (width_enc(width).val << 12)
        | (0b0_u32 << 14)
        | (encdec_reg(rs1).val << 15)
        | (imm.val << 20))
}
fn encode_fleq_d(rs2: fregidx, rs1: fregidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_D)) {
        return err!("required extension D");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_freg(rs2).val << 20)
        | (0b1010001_u32 << 25))
}
fn encode_fleq_h(rs2: fregidx, rs1: fregidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zfh)) {
        return err!("required extension Zfh");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_freg(rs2).val << 20)
        | (0b1010010_u32 << 25))
}
fn encode_fleq_s(rs2: fregidx, rs1: fregidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_freg(rs2).val << 20)
        | (0b1010000_u32 << 25))
}
fn encode_fli_d(constantidx: BitVector<5>, rd: fregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_D)) {
        return err!("required extension D");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (0b000_u32 << 12)
        | (constantidx.val << 15)
        | (0b111100100001_u32 << 20))
}
fn encode_fli_h(constantidx: BitVector<5>, rd: fregidx, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zfh))
        || (is_extension_supported(ctx, Extension::Ext_Zvfh)))
    {
        return err!("required at least one of extension: Zfh or Zvfh");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (0b000_u32 << 12)
        | (constantidx.val << 15)
        | (0b111101000001_u32 << 20))
}
fn encode_fli_s(constantidx: BitVector<5>, rd: fregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (0b000_u32 << 12)
        | (constantidx.val << 15)
        | (0b111100000001_u32 << 20))
}
fn encode_fltq_d(rs2: fregidx, rs1: fregidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_D)) {
        return err!("required extension D");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b101_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_freg(rs2).val << 20)
        | (0b1010001_u32 << 25))
}
fn encode_fltq_h(rs2: fregidx, rs1: fregidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zfh)) {
        return err!("required extension Zfh");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b101_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_freg(rs2).val << 20)
        | (0b1010010_u32 << 25))
}
fn encode_fltq_s(rs2: fregidx, rs1: fregidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b101_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_freg(rs2).val << 20)
        | (0b1010000_u32 << 25))
}
fn encode_f_madd_type_d(
    rs3: fregidx,
    rs2: fregidx,
    rs1: fregidx,
    rm: rounding_mode,
    rd: fregidx,
    _arg5: f_madd_op_D,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg5 {
        f_madd_op_D::FMADD_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1000011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b01_u32 << 25)
                | (encdec_freg(rs3).val << 27))
        }
        f_madd_op_D::FMSUB_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1000111_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b01_u32 << 25)
                | (encdec_freg(rs3).val << 27))
        }
        f_madd_op_D::FNMSUB_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1001011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b01_u32 << 25)
                | (encdec_freg(rs3).val << 27))
        }
        f_madd_op_D::FNMADD_D => {
            if !(is_extension_enabled(ctx, Extension::Ext_D)
                || is_extension_enabled(ctx, Extension::Ext_Zdinx))
            {
                return err!("required at least one of extension: D or Zdinx");
            }

            Ok(0b1001111_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b01_u32 << 25)
                | (encdec_freg(rs3).val << 27))
        }
    }
}
fn encode_f_madd_type_h(
    rs3: fregidx,
    rs2: fregidx,
    rs1: fregidx,
    rm: rounding_mode,
    rd: fregidx,
    _arg5: f_madd_op_H,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg5 {
        f_madd_op_H::FMADD_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1000011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b10_u32 << 25)
                | (encdec_freg(rs3).val << 27))
        }
        f_madd_op_H::FMSUB_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1000111_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b10_u32 << 25)
                | (encdec_freg(rs3).val << 27))
        }
        f_madd_op_H::FNMSUB_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1001011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b10_u32 << 25)
                | (encdec_freg(rs3).val << 27))
        }
        f_madd_op_H::FNMADD_H => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zfh)
                || is_extension_enabled(ctx, Extension::Ext_Zhinx))
            {
                return err!("required at least one of extension: Zfh or Zhinx");
            }

            Ok(0b1001111_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b10_u32 << 25)
                | (encdec_freg(rs3).val << 27))
        }
    }
}
fn encode_f_madd_type_s(
    rs3: fregidx,
    rs2: fregidx,
    rs1: fregidx,
    rm: rounding_mode,
    rd: fregidx,
    _arg5: f_madd_op_S,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg5 {
        f_madd_op_S::FMADD_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }

            Ok(0b1000011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b00_u32 << 25)
                | (encdec_freg(rs3).val << 27))
        }
        f_madd_op_S::FMSUB_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }

            Ok(0b1000111_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b00_u32 << 25)
                | (encdec_freg(rs3).val << 27))
        }
        f_madd_op_S::FNMSUB_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }

            Ok(0b1001011_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b00_u32 << 25)
                | (encdec_freg(rs3).val << 27))
        }
        f_madd_op_S::FNMADD_S => {
            if !(is_extension_enabled(ctx, Extension::Ext_F)
                || is_extension_enabled(ctx, Extension::Ext_Zfinx))
            {
                return err!("required at least one of extension: F or Zfinx");
            }

            Ok(0b1001111_u32
                | (encdec_freg(rd).val << 7)
                | (encdec_rounding_mode(rm).val << 12)
                | (encdec_freg(rs1).val << 15)
                | (encdec_freg(rs2).val << 20)
                | (0b00_u32 << 25)
                | (encdec_freg(rs3).val << 27))
        }
    }
}
fn encode_fmaxm_d(rs2: fregidx, rs1: fregidx, rd: fregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_D)) {
        return err!("required extension D");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (0b011_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_freg(rs2).val << 20)
        | (0b0010101_u32 << 25))
}
fn encode_fmaxm_h(rs2: fregidx, rs1: fregidx, rd: fregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zfh)) {
        return err!("required extension Zfh");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (0b011_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_freg(rs2).val << 20)
        | (0b0010110_u32 << 25))
}
fn encode_fmaxm_s(rs2: fregidx, rs1: fregidx, rd: fregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (0b011_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_freg(rs2).val << 20)
        | (0b0010100_u32 << 25))
}
fn encode_fminm_d(rs2: fregidx, rs1: fregidx, rd: fregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_D)) {
        return err!("required extension D");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (0b010_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_freg(rs2).val << 20)
        | (0b0010101_u32 << 25))
}
fn encode_fminm_h(rs2: fregidx, rs1: fregidx, rd: fregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zfh)) {
        return err!("required extension Zfh");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (0b010_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_freg(rs2).val << 20)
        | (0b0010110_u32 << 25))
}
fn encode_fminm_s(rs2: fregidx, rs1: fregidx, rd: fregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (0b010_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_freg(rs2).val << 20)
        | (0b0010100_u32 << 25))
}
fn encode_f_un_f_type_d(
    rs1: regidx,
    rd: fregidx,
    _arg2: f_un_f_op_D,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_D)) {
        return err!("required extension D");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b111100100000_u32 << 20))
}
fn encode_f_un_f_type_h(
    rs1: regidx,
    rd: fregidx,
    _arg2: f_un_f_op_H,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zfhmin))
        || (is_extension_enabled(ctx, Extension::Ext_Zfbfmin)))
    {
        return err!("required at least one of extension: Zfhmin or Zfbfmin");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b111101000000_u32 << 20))
}
fn encode_f_un_type_f_s(
    rs1: regidx,
    rd: fregidx,
    _arg2: f_un_op_f_S,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_F)) {
        return err!("required extension F");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b111100000000_u32 << 20))
}
fn encode_fmvh_x_d(rs1: fregidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_D)) {
        return err!("required extension D");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }
    Ok(0b1010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (0b111000100001_u32 << 20))
}
fn encode_fmvp_d_x(rs2: regidx, rs1: regidx, rd: fregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_D)) {
        return err!("required extension D");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b1011001_u32 << 25))
}
fn encode_fround_d(
    rs1: fregidx,
    rm: rounding_mode,
    rd: fregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_D)) {
        return err!("required extension D");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (encdec_rounding_mode(rm).val << 12)
        | (encdec_freg(rs1).val << 15)
        | (0b010000100100_u32 << 20))
}
fn encode_fround_h(
    rs1: fregidx,
    rm: rounding_mode,
    rd: fregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zfh)) {
        return err!("required extension Zfh");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (encdec_rounding_mode(rm).val << 12)
        | (encdec_freg(rs1).val << 15)
        | (0b010001000100_u32 << 20))
}
fn encode_fround_s(
    rs1: fregidx,
    rm: rounding_mode,
    rd: fregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (encdec_rounding_mode(rm).val << 12)
        | (encdec_freg(rs1).val << 15)
        | (0b010000000100_u32 << 20))
}
fn encode_froundnx_d(
    rs1: fregidx,
    rm: rounding_mode,
    rd: fregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_D)) {
        return err!("required extension D");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (encdec_rounding_mode(rm).val << 12)
        | (encdec_freg(rs1).val << 15)
        | (0b010000100101_u32 << 20))
}
fn encode_froundnx_h(
    rs1: fregidx,
    rm: rounding_mode,
    rd: fregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zfh)) {
        return err!("required extension Zfh");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (encdec_rounding_mode(rm).val << 12)
        | (encdec_freg(rs1).val << 15)
        | (0b010001000101_u32 << 20))
}
fn encode_froundnx_s(
    rs1: fregidx,
    rm: rounding_mode,
    rd: fregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (encdec_rounding_mode(rm).val << 12)
        | (encdec_freg(rs1).val << 15)
        | (0b010000000101_u32 << 20))
}
fn encode_store_fp(
    imm: BitVector<12>,
    rs2: fregidx,
    rs1: regidx,
    width: word_width,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(((width == 2)
        && ((is_extension_enabled(ctx, Extension::Ext_Zfhmin))
            || (is_extension_enabled(ctx, Extension::Ext_Zfbfmin))))
        || ((width == 4) && (is_extension_enabled(ctx, Extension::Ext_F)))
        || ((!((width == 1) || (width == 2) || (width == 4)))
            && (is_extension_enabled(ctx, Extension::Ext_D))))
    {
        return err!(
            "(argument `width` must be 2 and required at least one of extension: Zfhmin or Zfbfmin) or (argument `width` must be 4 and required extension F) or (not (argument `width` must be 1 or 2 or 4) and required extension D)"
        );
    }
    Ok(0b0100111_u32
        | (((imm.val >> 0) & 0b11111) << 7)
        | (width_enc(width).val << 12)
        | (0b0_u32 << 14)
        | (encdec_reg(rs1).val << 15)
        | (encdec_freg(rs2).val << 20)
        | (((imm.val >> 5) & 0b1111111) << 25))
}
fn encode_f_un_rm_ff_type_s(
    rs1: fregidx,
    rm: rounding_mode,
    rd: fregidx,
    _arg3: f_un_rm_ff_op_S,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_F)
        || is_extension_enabled(ctx, Extension::Ext_Zfinx))
    {
        return err!("required at least one of extension: F or Zfinx");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (encdec_rounding_mode(rm).val << 12)
        | (encdec_freg(rs1).val << 15)
        | (0b010110000000_u32 << 20))
}
fn encode_hfence_gvma(rs1: regidx, rs2: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_H)) {
        return err!("required extension H");
    }
    Ok(0b000000001110011_u32
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0110001_u32 << 25))
}
fn encode_hfence_vvma(rs1: regidx, rs2: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_H)) {
        return err!("required extension H");
    }
    Ok(0b000000001110011_u32
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0010001_u32 << 25))
}
fn encode_hinval_gvma(rs1: regidx, rs2: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Svinval)) {
        return err!("required extension Svinval");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_H)) {
        return err!("required extension H");
    }
    Ok(0b000000001110011_u32
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0110011_u32 << 25))
}
fn encode_hinval_vvma(rs1: regidx, rs2: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Svinval)) {
        return err!("required extension Svinval");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_H)) {
        return err!("required extension H");
    }
    Ok(0b000000001110011_u32
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0010011_u32 << 25))
}
fn encode_hlvtype(
    width: word_width,
    _arg1: hlvop,
    is_unsigned: bool,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
    match (_arg1, is_unsigned) {
        (hlvop::HLV, _) => {
            if !(is_extension_enabled(ctx, Extension::Ext_H)) {
                return err!("required extension H");
            }
            if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
                return err!(
                    "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
                );
            }

            Ok(0b1110011_u32
                | (encdec_reg(rd).val << 7)
                | (0b100_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (bool_bit(is_unsigned).val << 20)
                | (0b00000_u32 << 21)
                | (width_enc(width).val << 26)
                | (0b0110_u32 << 28))
        }
        (hlvop::HLVX, true) => {
            if !(is_extension_enabled(ctx, Extension::Ext_H)) {
                return err!("required extension H");
            }
            if !((width == 2) || (width == 4)) {
                return err!("argument `width` must be 2 or 4");
            }

            Ok(0b1110011_u32
                | (encdec_reg(rd).val << 7)
                | (0b100_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (0b000011_u32 << 20)
                | (width_enc(width).val << 26)
                | (0b0110_u32 << 28))
        }
        _ => err!("invalid encoding"),
    }
}
fn encode_hsv(width: word_width, rs1: regidx, rs2: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_H)) {
        return err!("required extension H");
    }
    if !(width <= ctx.xlen_bytes()) {
        return err!("argument `width` must not exceed XLEN/8 bytes");
    }
    Ok(0b100000001110011_u32
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b1_u32 << 25)
        | (width_enc(width).val << 26)
        | (0b0110_u32 << 28))
}
fn encode_illegal(s: BitVector<32>) -> crate::Result<u32> {
    Ok(s.val)
}
fn encode_jal(_arg0: BitVector<21>, rd: regidx) -> crate::Result<u32> {
    let actual = BitVector::<1>::from_subword(_arg0.val);
    let expected = BitVector::<1>::new(0b0);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 2 (bit #0 has to be 0b0, got 0b{:01b})",
            actual.val
        );
    }
    let imm = BitVector::<20>::from_subword(_arg0.val >> 1);
    Ok(0b1101111_u32
        | (encdec_reg(rd).val << 7)
        | (((imm.val >> 11) & 0b11111111) << 12)
        | (((imm.val >> 10) & 0b1) << 20)
        | (((imm.val >> 0) & 0b1111111111) << 21)
        | (((imm.val >> 19) & 0b1) << 31))
}
fn encode_jalr(imm: BitVector<12>, rs1: regidx, rd: regidx) -> crate::Result<u32> {
    Ok(0b1100111_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (imm.val << 20))
}
fn encode_load(
    imm: BitVector<12>,
    rs1: regidx,
    rd: regidx,
    is_unsigned: bool,
    width: word_width,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    Ok(0b0000011_u32
        | (encdec_reg(rd).val << 7)
        | (width_enc(width).val << 12)
        | (bool_bit(is_unsigned).val << 14)
        | (encdec_reg(rs1).val << 15)
        | (imm.val << 20))
}
fn encode_lpad(lpl: BitVector<20>, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zicfilp)) {
        return err!("required extension Zicfilp");
    }
    Ok(0b000000010111_u32 | (lpl.val << 12))
}
fn encode_loadres(
    aq: bool,
    rl: bool,
    rs1: regidx,
    width: word_width,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zalrsc)) {
        return err!("required extension Zalrsc");
    }
    if !((width == 4) || ((width == 8) && (ctx.is_64bit()))) {
        return err!(
            "argument `width` must be 4 or (argument `width` must be 8 and requires 64-bit mode (the context is 32-bit))"
        );
    }
    Ok(0b0101111_u32
        | (encdec_reg(rd).val << 7)
        | (width_enc(width).val << 12)
        | (0b0_u32 << 14)
        | (encdec_reg(rs1).val << 15)
        | (0b00000_u32 << 20)
        | (bool_bit(rl).val << 25)
        | (bool_bit(aq).val << 26)
        | (0b00010_u32 << 27))
}
fn encode_zilx_load(
    mode: zilx_mode,
    rs2: regidx,
    rs1: regidx,
    is_unsigned: bool,
    width: word_width,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zilx)) {
        return err!("required extension Zilx");
    }
    if !((width < ctx.xlen_bytes()) || ((!is_unsigned) && (width <= ctx.xlen_bytes()))) {
        return err!(
            "argument `width` must be less than XLEN/8 bytes or (argument `is_unsigned` must be false and argument `width` must not exceed XLEN/8 bytes)"
        );
    }
    if !((mode != zilx_mode::ZILX_UNSCALED) || (width != 1)) {
        return err!("argument `mode` must not be ZILX_UNSCALED or argument `width` must not be 1");
    }
    if !((mode != zilx_mode::ZILX_SCALED_UW) || (ctx.is_64bit())) {
        return err!(
            "argument `mode` must not be ZILX_SCALED_UW or requires 64-bit mode (the context is 32-bit)"
        );
    }
    Ok(0b0101111_u32
        | (encdec_reg(rd).val << 7)
        | (width_enc(width).val << 12)
        | (bool_bit(is_unsigned).val << 14)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b00_u32 << 25)
        | (encdec_zilx_mode(mode).val << 27))
}
fn encode_zimop_mop_r(
    _arg0: BitVector<5>,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
    let mop_21_20 = BitVector::<2>::from_subword(_arg0.val);
    let mop_27_26 = BitVector::<2>::from_subword(_arg0.val >> 2);
    let mop_30 = BitVector::<1>::from_subword(_arg0.val >> 4);
    if !(is_extension_enabled(ctx, Extension::Ext_Zimop)) {
        return err!("required extension Zimop");
    }
    Ok(0b1110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (mop_21_20.val << 20)
        | (0b0111_u32 << 22)
        | (mop_27_26.val << 26)
        | (0b00_u32 << 28)
        | (mop_30.val << 30)
        | (0b1_u32 << 31))
}
fn encode_zimop_mop_rr(
    _arg0: BitVector<3>,
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
    let mop_27_26 = BitVector::<2>::from_subword(_arg0.val);
    let mop_30 = BitVector::<1>::from_subword(_arg0.val >> 2);
    if !(is_extension_enabled(ctx, Extension::Ext_Zimop)) {
        return err!("required extension Zimop");
    }
    Ok(0b1110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b1_u32 << 25)
        | (mop_27_26.val << 26)
        | (0b00_u32 << 28)
        | (mop_30.val << 30)
        | (0b1_u32 << 31))
}
fn encode_mret() -> crate::Result<u32> {
    Ok(0b00110000001000000000000001110011_u32)
}
fn encode_mul(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    mul_op: mul_op,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_M))
        || (is_extension_enabled(ctx, Extension::Ext_Zmmul)))
    {
        return err!("required at least one of extension: M or Zmmul");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (encdec_mul_op(mul_op).val << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0000001_u32 << 25))
}
fn encode_mulw(rs2: regidx, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    if !((is_extension_enabled(ctx, Extension::Ext_M))
        || (is_extension_enabled(ctx, Extension::Ext_Zmmul)))
    {
        return err!("required at least one of extension: M or Zmmul");
    }
    Ok(0b0111011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0000001_u32 << 25))
}
fn encode_ntl(op: ntl_type, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zihintntl)) {
        return err!("required extension Zihintntl");
    }
    Ok(0b00000000000000110011_u32 | (encdec_ntl(op).val << 20) | (0b0000000_u32 << 25))
}
fn encode_orcb(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
        return err!("required extension Zbb");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b101_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b001010000111_u32 << 20))
}
fn encode_zbkb_rtype(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    _arg3: brop_zbkb,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        brop_zbkb::PACK => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zbkb)) {
                return err!("required extension Zbkb");
            }

            Ok(0b0110011_u32
                | (encdec_reg(rd).val << 7)
                | (0b100_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0000100_u32 << 25))
        }
        brop_zbkb::PACKH => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zbkb)) {
                return err!("required extension Zbkb");
            }

            Ok(0b0110011_u32
                | (encdec_reg(rd).val << 7)
                | (0b111_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0000100_u32 << 25))
        }
    }
}
fn encode_zbkb_packw(rs2: regidx, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zbkb)) {
        return err!("required extension Zbkb");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    Ok(0b0111011_u32
        | (encdec_reg(rd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0000100_u32 << 25))
}
fn encode_pause(ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zihintpause)) {
        return err!("required extension Zihintpause");
    }
    Ok(0b00000001000000000000000000001111_u32)
}
fn encode_zicbop(
    cbop: cbop_zicbop,
    rs1: regidx,
    _arg2: BitVector<12>,
    ctx: &Context,
) -> crate::Result<u32> {
    let actual = BitVector::<5>::from_subword(_arg2.val);
    let expected = BitVector::<5>::new(0b00000);
    if actual != expected {
        return err!(
            "immediate must be a multiple of 32 (bits [4:0] have to be 0b00000, got 0b{:05b})",
            actual.val
        );
    }
    let offset11_5 = BitVector::<7>::from_subword(_arg2.val >> 5);
    if !(is_extension_enabled(ctx, Extension::Ext_Zicbop)) {
        return err!("required extension Zicbop");
    }
    Ok(0b110000000010011_u32
        | (encdec_reg(rs1).val << 15)
        | (encdec_cbop_zicbop(cbop).val << 20)
        | (offset11_5.val << 25))
}
fn encode_rem(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    is_unsigned: bool,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_M)) {
        return err!("required extension M");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (bool_bit(is_unsigned).val << 12)
        | (0b11_u32 << 13)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0000001_u32 << 25))
}
fn encode_remw(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    is_unsigned: bool,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_M)) {
        return err!("required extension M");
    }
    Ok(0b0111011_u32
        | (encdec_reg(rd).val << 7)
        | (bool_bit(is_unsigned).val << 12)
        | (0b11_u32 << 13)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0000001_u32 << 25))
}
fn encode_rev8(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if ctx.is_32bit() {
        return Ok(0b0010011_u32
            | (encdec_reg(rd).val << 7)
            | (0b101_u32 << 12)
            | (encdec_reg(rs1).val << 15)
            | (0b011010011000_u32 << 20));
    }
    if ctx.is_64bit() {
        return Ok(0b0010011_u32
            | (encdec_reg(rd).val << 7)
            | (0b101_u32 << 12)
            | (encdec_reg(rs1).val << 15)
            | (0b011010111000_u32 << 20));
    }
    err!(
        "instruction is available conditionally, none of conditions is met: requires 32-bit mode (the context is 64-bit) or requires 64-bit mode (the context is 32-bit)"
    )
}
fn encode_zbb_rtypew(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    _arg3: bropw_zbb,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        bropw_zbb::ROLW => {
            if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
                || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
            {
                return err!("required at least one of extension: Zbb or Zbkb");
            }
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b0111011_u32
                | (encdec_reg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0110000_u32 << 25))
        }
        bropw_zbb::RORW => {
            if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
                || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
            {
                return err!("required at least one of extension: Zbb or Zbkb");
            }
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b0111011_u32
                | (encdec_reg(rd).val << 7)
                | (0b101_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (encdec_reg(rs2).val << 20)
                | (0b0110000_u32 << 25))
        }
    }
}
fn encode_rori(shamt: BitVector<6>, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
        || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
    {
        return err!("required at least one of extension: Zbb or Zbkb");
    }
    if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
        return err!(
            "requires 64-bit mode (the context is 32-bit) or bit #5 of argument `shamt` has to be 0b0"
        );
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b101_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (shamt.val << 20)
        | (0b011000_u32 << 26))
}
fn encode_roriw(shamt: BitVector<5>, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
        || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
    {
        return err!("required at least one of extension: Zbb or Zbkb");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    Ok(0b0011011_u32
        | (encdec_reg(rd).val << 7)
        | (0b101_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (shamt.val << 20)
        | (0b0110000_u32 << 25))
}
fn encode_store(
    imm: BitVector<12>,
    rs2: regidx,
    rs1: regidx,
    width: word_width,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(width <= ctx.xlen_bytes()) {
        return err!("argument `width` must not exceed XLEN/8 bytes");
    }
    Ok(0b0100011_u32
        | (((imm.val >> 0) & 0b11111) << 7)
        | (width_enc(width).val << 12)
        | (0b0_u32 << 14)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (((imm.val >> 5) & 0b1111111) << 25))
}
fn encode_storecon(
    aq: bool,
    rl: bool,
    rs2: regidx,
    rs1: regidx,
    width: word_width,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zalrsc)) {
        return err!("required extension Zalrsc");
    }
    if !((width == 4) || ((width == 8) && (ctx.is_64bit()))) {
        return err!(
            "argument `width` must be 4 or (argument `width` must be 8 and requires 64-bit mode (the context is 32-bit))"
        );
    }
    Ok(0b0101111_u32
        | (encdec_reg(rd).val << 7)
        | (width_enc(width).val << 12)
        | (0b0_u32 << 14)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (bool_bit(rl).val << 25)
        | (bool_bit(aq).val << 26)
        | (0b00011_u32 << 27))
}
fn encode_zbb_extop(
    rs1: regidx,
    rd: regidx,
    _arg2: extop_zbb,
    ctx: &Context,
) -> crate::Result<u32> {
    if matches!(_arg2, extop_zbb::SEXTB) {
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            return err!("required extension Zbb");
        }

        return Ok(0b0010011_u32
            | (encdec_reg(rd).val << 7)
            | (0b001_u32 << 12)
            | (encdec_reg(rs1).val << 15)
            | (0b011000000100_u32 << 20));
    }
    if matches!(_arg2, extop_zbb::SEXTH) {
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            return err!("required extension Zbb");
        }

        return Ok(0b0010011_u32
            | (encdec_reg(rd).val << 7)
            | (0b001_u32 << 12)
            | (encdec_reg(rs1).val << 15)
            | (0b011000000101_u32 << 20));
    }
    if matches!(_arg2, extop_zbb::ZEXTH) {
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            return err!("required extension Zbb");
        }
        if !(ctx.is_32bit()) {
            return err!("requires 32-bit mode (the context is 64-bit)");
        }

        return Ok(0b0110011_u32
            | (encdec_reg(rd).val << 7)
            | (0b100_u32 << 12)
            | (encdec_reg(rs1).val << 15)
            | (0b000010000000_u32 << 20));
    }
    if matches!(_arg2, extop_zbb::ZEXTH) {
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            return err!("required extension Zbb");
        }
        if !(ctx.is_64bit()) {
            return err!("requires 64-bit mode (the context is 32-bit)");
        }

        return Ok(0b0111011_u32
            | (encdec_reg(rd).val << 7)
            | (0b100_u32 << 12)
            | (encdec_reg(rs1).val << 15)
            | (0b000010000000_u32 << 20));
    }
    err!("invalid encoding")
}
fn encode_sfence_inval_ir(ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Svinval)) {
        return err!("required extension Svinval");
    }
    Ok(0b00011000000100000000000001110011_u32)
}
fn encode_sfence_vma(rs1: regidx, rs2: regidx, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Sv32))
        || ((is_extension_enabled(ctx, Extension::Ext_Sv39))
            || ((is_extension_enabled(ctx, Extension::Ext_Sv48))
                || (is_extension_enabled(ctx, Extension::Ext_Sv57)))))
    {
        return err!("required at least one of extension: Sv32 or Sv39 or Sv48 or Sv57");
    }
    Ok(0b000000001110011_u32
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0001001_u32 << 25))
}
fn encode_sfence_w_inval(ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Svinval)) {
        return err!("required extension Svinval");
    }
    Ok(0b00011000000000000000000001110011_u32)
}
fn encode_zba_rtype(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    shamt: shamt_zba,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(shamt != BitVector::<2>::new(0b00)) {
        return err!("argument `shamt` must not be zero");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zba)) {
        return err!("required extension Zba");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b0_u32 << 12)
        | (shamt.val << 13)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0010000_u32 << 25))
}
fn encode_sha256sig0(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
        return err!("required extension Zknh");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000100000010_u32 << 20))
}
fn encode_sha256sig1(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
        return err!("required extension Zknh");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000100000011_u32 << 20))
}
fn encode_sha256sum0(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
        return err!("required extension Zknh");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000100000000_u32 << 20))
}
fn encode_sha256sum1(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
        return err!("required extension Zknh");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000100000001_u32 << 20))
}
fn encode_sha512sig0(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
        return err!("required extension Zknh");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000100000110_u32 << 20))
}
fn encode_sha512sig0h(rs2: regidx, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
        return err!("required extension Zknh");
    }
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0101110_u32 << 25))
}
fn encode_sha512sig0l(rs2: regidx, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
        return err!("required extension Zknh");
    }
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0101010_u32 << 25))
}
fn encode_sha512sig1(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
        return err!("required extension Zknh");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000100000111_u32 << 20))
}
fn encode_sha512sig1h(rs2: regidx, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
        return err!("required extension Zknh");
    }
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0101111_u32 << 25))
}
fn encode_sha512sig1l(rs2: regidx, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
        return err!("required extension Zknh");
    }
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0101011_u32 << 25))
}
fn encode_sha512sum0(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
        return err!("required extension Zknh");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000100000100_u32 << 20))
}
fn encode_sha512sum0r(rs2: regidx, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
        return err!("required extension Zknh");
    }
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0101000_u32 << 25))
}
fn encode_sha512sum1(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
        return err!("required extension Zknh");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000100000101_u32 << 20))
}
fn encode_sha512sum1r(rs2: regidx, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
        return err!("required extension Zknh");
    }
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0101001_u32 << 25))
}
fn encode_sinval_vma(rs1: regidx, rs2: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Svinval)) {
        return err!("required extension Svinval");
    }
    Ok(0b000000001110011_u32
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0001011_u32 << 25))
}
fn encode_shiftiop(
    shamt: BitVector<6>,
    rs1: regidx,
    rd: regidx,
    _arg3: sop,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        sop::SLLI => {
            if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
                return err!(
                    "requires 64-bit mode (the context is 32-bit) or bit #5 of argument `shamt` has to be 0b0"
                );
            }

            Ok(0b0010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (shamt.val << 20)
                | (0b000000_u32 << 26))
        }
        sop::SRLI => {
            if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
                return err!(
                    "requires 64-bit mode (the context is 32-bit) or bit #5 of argument `shamt` has to be 0b0"
                );
            }

            Ok(0b0010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b101_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (shamt.val << 20)
                | (0b000000_u32 << 26))
        }
        sop::SRAI => {
            if !((ctx.is_64bit()) || (((shamt.val >> 5) & 1) == 0)) {
                return err!(
                    "requires 64-bit mode (the context is 32-bit) or bit #5 of argument `shamt` has to be 0b0"
                );
            }

            Ok(0b0010011_u32
                | (encdec_reg(rd).val << 7)
                | (0b101_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (shamt.val << 20)
                | (0b010000_u32 << 26))
        }
    }
}
fn encode_slliuw(
    shamt: BitVector<6>,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zba)) {
        return err!("required extension Zba");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    Ok(0b0011011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (shamt.val << 20)
        | (0b000010_u32 << 26))
}
fn encode_shiftiwop(
    shamt: BitVector<5>,
    rs1: regidx,
    rd: regidx,
    _arg3: sopw,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg3 {
        sopw::SLLIW => {
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b0011011_u32
                | (encdec_reg(rd).val << 7)
                | (0b001_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (shamt.val << 20)
                | (0b0000000_u32 << 25))
        }
        sopw::SRLIW => {
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b0011011_u32
                | (encdec_reg(rd).val << 7)
                | (0b101_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (shamt.val << 20)
                | (0b0000000_u32 << 25))
        }
        sopw::SRAIW => {
            if !(ctx.is_64bit()) {
                return err!("requires 64-bit mode (the context is 32-bit)");
            }

            Ok(0b0011011_u32
                | (encdec_reg(rd).val << 7)
                | (0b101_u32 << 12)
                | (encdec_reg(rs1).val << 15)
                | (shamt.val << 20)
                | (0b0100000_u32 << 25))
        }
    }
}
fn encode_sm3p0(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zksh)) {
        return err!("required extension Zksh");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000100001000_u32 << 20))
}
fn encode_sm3p1(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zksh)) {
        return err!("required extension Zksh");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000100001001_u32 << 20))
}
fn encode_sm4ed(
    bs: BitVector<2>,
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zksed)) {
        return err!("required extension Zksed");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b11000_u32 << 25)
        | (bs.val << 30))
}
fn encode_sm4ks(
    bs: BitVector<2>,
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zksed)) {
        return err!("required extension Zksed");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b11010_u32 << 25)
        | (bs.val << 30))
}
fn encode_sret() -> crate::Result<u32> {
    Ok(0b00010000001000000000000001110011_u32)
}
fn encode_ssamoswap(
    aq: bool,
    rl: bool,
    rs2: regidx,
    rs1: regidx,
    width: word_width,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((width == 4) || ((ctx.is_64bit()) && (width == 8))) {
        return err!(
            "argument `width` must be 4 or (requires 64-bit mode (the context is 32-bit) and argument `width` must be 8)"
        );
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zicfiss)) {
        return err!("required extension Zicfiss");
    }
    Ok(0b0101111_u32
        | (encdec_reg(rd).val << 7)
        | (width_enc(width).val << 12)
        | (0b0_u32 << 14)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (bool_bit(rl).val << 25)
        | (bool_bit(aq).val << 26)
        | (0b01001_u32 << 27))
}
fn encode_sspopchk(rs1: regidx, ctx: &Context) -> crate::Result<u32> {
    if !((rs1 == ra) || (rs1 == t0)) {
        return err!("argument `rs1` must be ra or t0");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zicfiss)) {
        return err!("required extension Zicfiss");
    }
    Ok(0b100000001110011_u32 | (encdec_reg(rs1).val << 15) | (0b110011011100_u32 << 20))
}
fn encode_sspush(rs2: regidx, ctx: &Context) -> crate::Result<u32> {
    if !((rs2 == ra) || (rs2 == t0)) {
        return err!("argument `rs2` must be ra or t0");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zicfiss)) {
        return err!("required extension Zicfiss");
    }
    Ok(0b00000100000001110011_u32 | (encdec_reg(rs2).val << 20) | (0b1100111_u32 << 25))
}
fn encode_ssrdp(rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zicfiss)) {
        return err!("required extension Zicfiss");
    }
    Ok(0b1110011_u32 | (encdec_reg(rd).val << 7) | (0b11001101110000000100_u32 << 12))
}
fn encode_unzip(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zbkb)) {
        return err!("required extension Zbkb");
    }
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b101_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000010001111_u32 << 20))
}
fn encode_mvvtype(
    funct6: mvvfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
        return err!(
            "required extension Zve32x or (required extension Zve64x and ((argument `funct6` must be MVV_VMULH and (required extension V and required extension Zvl128b)) or (argument `funct6` must be MVV_VMULHU and (required extension V and required extension Zvl128b)) or (argument `funct6` must be MVV_VMULHSU and (required extension V and required extension Zvl128b)) or not (argument `funct6` must be MVV_VMULH or MVV_VMULHU or MVV_VMULHSU)))"
        );
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b010_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_mvvfunct6(funct6).val << 26))
}
fn encode_mvxtype(
    funct6: mvxfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: regidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
        return err!(
            "required extension Zve32x or (required extension Zve64x and ((argument `funct6` must be MVX_VMULH and (required extension V and required extension Zvl128b)) or (argument `funct6` must be MVX_VMULHU and (required extension V and required extension Zvl128b)) or (argument `funct6` must be MVX_VMULHSU and (required extension V and required extension Zvl128b)) or not (argument `funct6` must be MVX_VMULH or MVX_VMULHU or MVX_VMULHSU)))"
        );
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b110_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_mvxfunct6(funct6).val << 26))
}
fn encode_zvabd_vv(
    funct6: zvabd_vabd_func6,
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvabd)) {
        return err!("required extension Zvabd");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b010_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_zvabd_vabd_func6(funct6).val << 26))
}
fn encode_zvabd_vx(
    funct6: zvabd_vabd_func6,
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: regidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvabd)) {
        return err!("required extension Zvabd");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b110_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_zvabd_vabd_func6(funct6).val << 26))
}
fn encode_vimstype(
    funct6: vimsfunct6,
    vs2: vregidx,
    simm: BitVector<5>,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b011_u32 << 12)
        | (simm.val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b0_u32 << 25)
        | (encdec_vimsfunct6(funct6).val << 26))
}
fn encode_vvmstype(
    funct6: vvmsfunct6,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b0_u32 << 25)
        | (encdec_vvmsfunct6(funct6).val << 26))
}
fn encode_vxmstype(
    funct6: vxmsfunct6,
    vs2: vregidx,
    rs1: regidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b0_u32 << 25)
        | (encdec_vxmsfunct6(funct6).val << 26))
}
fn encode_vitype(
    funct6: vifunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    simm: BitVector<5>,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b011_u32 << 12)
        | (simm.val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_vifunct6(funct6).val << 26))
}
fn encode_vvtype(
    funct6: vvfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || ((is_extension_enabled(ctx, Extension::Ext_Zve64x))
            && (((funct6 == vvfunct6::VV_VSMUL)
                && ((is_extension_supported(ctx, Extension::Ext_V))
                    && (is_extension_enabled(ctx, Extension::Ext_Zvl128b))))
                || (!(funct6 == vvfunct6::VV_VSMUL)))))
    {
        return err!(
            "required extension Zve32x or (required extension Zve64x and ((argument `funct6` must be VV_VSMUL and (required extension V and required extension Zvl128b)) or not (argument `funct6` must be VV_VSMUL)))"
        );
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_vvfunct6(funct6).val << 26))
}
fn encode_vxtype(
    funct6: vxfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: regidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || ((is_extension_enabled(ctx, Extension::Ext_Zve64x))
            && (((funct6 == vxfunct6::VX_VSMUL)
                && ((is_extension_supported(ctx, Extension::Ext_V))
                    && (is_extension_enabled(ctx, Extension::Ext_Zvl128b))))
                || (!(funct6 == vxfunct6::VX_VSMUL)))))
    {
        return err!(
            "required extension Zve32x or (required extension Zve64x and ((argument `funct6` must be VX_VSMUL and (required extension V and required extension Zvl128b)) or not (argument `funct6` must be VX_VSMUL)))"
        );
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_vxfunct6(funct6).val << 26))
}
fn encode_vaesdf(
    funct6: zvk_vaesdf_funct6,
    vs2: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvkned)) {
        return err!("required extension Zvkned");
    }
    Ok(0b1110111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b00001010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (0b1_u32 << 25)
        | (encdec_vaesdf(funct6).val << 26))
}
fn encode_vaesdm(
    funct6: zvk_vaesdm_funct6,
    vs2: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvkned)) {
        return err!("required extension Zvkned");
    }
    Ok(0b1110111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b00000010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (0b1_u32 << 25)
        | (encdec_vaesdm(funct6).val << 26))
}
fn encode_vaesef(
    funct6: zvk_vaesef_funct6,
    vs2: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvkned)) {
        return err!("required extension Zvkned");
    }
    Ok(0b1110111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b00011010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (0b1_u32 << 25)
        | (encdec_vaesef(funct6).val << 26))
}
fn encode_vaesem(
    funct6: zvk_vaesem_funct6,
    vs2: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvkned)) {
        return err!("required extension Zvkned");
    }
    Ok(0b1110111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b00010010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (0b1_u32 << 25)
        | (encdec_vaesem(funct6).val << 26))
}
fn encode_vaeskf1_vi(
    vs2: vregidx,
    rnd: BitVector<5>,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvkned)) {
        return err!("required extension Zvkned");
    }
    Ok(0b1110111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b010_u32 << 12)
        | (rnd.val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b1000101_u32 << 25))
}
fn encode_vaeskf2_vi(
    vs2: vregidx,
    rnd: BitVector<5>,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvkned)) {
        return err!("required extension Zvkned");
    }
    Ok(0b1110111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b010_u32 << 12)
        | (rnd.val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b1010101_u32 << 25))
}
fn encode_vaesz_vs(vs2: vregidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvkned)) {
        return err!("required extension Zvkned");
    }
    Ok(0b1110111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b00111010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (0b1010011_u32 << 25))
}
fn encode_vandn_vv(
    vm: BitVector<1>,
    vs1: vregidx,
    vs2: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvkb)) {
        return err!("required extension Zvkb");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b000001_u32 << 26))
}
fn encode_vandn_vx(
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: regidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvkb)) {
        return err!("required extension Zvkb");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b000001_u32 << 26))
}
fn encode_vbrev_v(
    vm: BitVector<1>,
    vs2: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvbb)) {
        return err!("required extension Zvbb");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b01010010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010010_u32 << 26))
}
fn encode_vbrev8_v(
    vm: BitVector<1>,
    vs2: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvkb)) {
        return err!("required extension Zvkb");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b01000010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010010_u32 << 26))
}
fn encode_vclmul_vv(
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvbc)) {
        return err!("required extension Zvbc");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b010_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b001100_u32 << 26))
}
fn encode_vclmul_vx(
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: regidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvbc)) {
        return err!("required extension Zvbc");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b110_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b001100_u32 << 26))
}
fn encode_vclmulh_vv(
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvbc)) {
        return err!("required extension Zvbc");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b010_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b001101_u32 << 26))
}
fn encode_vclmulh_vx(
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: regidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvbc)) {
        return err!("required extension Zvbc");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b110_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b001101_u32 << 26))
}
fn encode_vclz_v(vm: BitVector<1>, vs2: vregidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvbb)) {
        return err!("required extension Zvbb");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b01100010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010010_u32 << 26))
}
fn encode_mvvcompress(
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b010_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b0101111_u32 << 25))
}
fn encode_vcpop_m(vm: BitVector<1>, vs2: vregidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_reg(rd).val << 7)
        | (0b10000010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010000_u32 << 26))
}
fn encode_vcpop_v(
    vm: BitVector<1>,
    vs2: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvbb)) {
        return err!("required extension Zvbb");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b01110010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010010_u32 << 26))
}
fn encode_vctz_v(vm: BitVector<1>, vs2: vregidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvbb)) {
        return err!("required extension Zvbb");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b01101010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010010_u32 << 26))
}
fn encode_fvvtype(
    funct6: fvvfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
        || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
    {
        return err!("required at least one of extension: Zvfh or Zve32f or Zve64d");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_fvvfunct6(funct6).val << 26))
}
fn encode_fvftype(
    funct6: fvffunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: fregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
        || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
    {
        return err!("required at least one of extension: Zvfh or Zve32f or Zve64d");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b101_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_fvffunct6(funct6).val << 26))
}
fn encode_vfunary1(
    vm: BitVector<1>,
    vs2: vregidx,
    vfunary1: vfunary1,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
        || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
    {
        return err!("required at least one of extension: Zvfh or Zve32f or Zve64d");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_vfunary1_vs1(vfunary1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010011_u32 << 26))
}
fn encode_vfunary0(
    vm: BitVector<1>,
    vs2: vregidx,
    vfunary0: vfunary0,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
        || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
    {
        return err!("required at least one of extension: Zvfh or Zve32f or Zve64d");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_vfunary0_vs1(vfunary0).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010010_u32 << 26))
}
fn encode_vfirst_m(
    vm: BitVector<1>,
    vs2: vregidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_reg(rd).val << 7)
        | (0b10001010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010000_u32 << 26))
}
fn encode_fvfmatype(
    funct6: fvfmafunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: fregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
        || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
    {
        return err!("required at least one of extension: Zvfh or Zve32f or Zve64d");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b101_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_fvfmafunct6(funct6).val << 26))
}
fn encode_fvvmatype(
    funct6: fvvmafunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
        || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
    {
        return err!("required at least one of extension: Zvfh or Zve32f or Zve64d");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_fvvmafunct6(funct6).val << 26))
}
fn encode_vfmerge(vs2: vregidx, rs1: fregidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
        || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
    {
        return err!("required at least one of extension: Zvfh or Zve32f or Zve64d");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b101_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b0101110_u32 << 25))
}
fn encode_vfmvfs(vs2: vregidx, rd: fregidx, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
        || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
    {
        return err!("required at least one of extension: Zvfh or Zve32f or Zve64d");
    }
    Ok(0b1010111_u32
        | (encdec_freg(rd).val << 7)
        | (0b00000001_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (0b0100001_u32 << 25))
}
fn encode_vfmvsf(rs1: fregidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
        || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
    {
        return err!("required at least one of extension: Zvfh or Zve32f or Zve64d");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b101_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (0b010000100000_u32 << 20))
}
fn encode_vfmv(rs1: fregidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
        || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
    {
        return err!("required at least one of extension: Zvfh or Zve32f or Zve64d");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b101_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (0b010111100000_u32 << 20))
}
fn encode_vfnunary0(
    vm: BitVector<1>,
    vs2: vregidx,
    vfnunary0: vfnunary0,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
        return err!(
            "(argument `vfnunary0` must be FNV_CVT_F_F and required at least one of extension: Zvfhmin or Zve64d) or (argument `vfnunary0` must be FNV_CVT_ROD_F_F and required at least one of extension: Zvfh or Zve64d) or (argument `vfnunary0` must be FNV_CVT_F_XU and required at least one of extension: Zvfh or Zve64f) or (argument `vfnunary0` must be FNV_CVT_F_X and required at least one of extension: Zvfh or Zve64f) or (not (argument `vfnunary0` must be FNV_CVT_F_F or FNV_CVT_ROD_F_F or FNV_CVT_F_XU or FNV_CVT_F_X) and required at least one of extension: Zvfh or Zve32f or Zve64d)"
        );
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_vfnunary0_vs1(vfnunary0).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010010_u32 << 26))
}
fn encode_vfncvtbf16_f_f_w(
    vm: BitVector<1>,
    vs2: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvfbfmin)) {
        return err!("required extension Zvfbfmin");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b11101001_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010010_u32 << 26))
}
fn encode_rfvvtype(
    funct6: rfvvfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
        || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
    {
        return err!("required at least one of extension: Zvfh or Zve32f or Zve64d");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_rfvvfunct6(funct6).val << 26))
}
fn encode_fwvftype(
    funct6: fwvffunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: fregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64d)))
    {
        return err!("required at least one of extension: Zvfh or Zve64d");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b101_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_fwvffunct6(funct6).val << 26))
}
fn encode_fwvvtype(
    funct6: fwvvfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64d)))
    {
        return err!("required at least one of extension: Zvfh or Zve64d");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_fwvvfunct6(funct6).val << 26))
}
fn encode_fwftype(
    funct6: fwffunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: fregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64d)))
    {
        return err!("required at least one of extension: Zvfh or Zve64d");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b101_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_fwffunct6(funct6).val << 26))
}
fn encode_fwvtype(
    funct6: fwvfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64d)))
    {
        return err!("required at least one of extension: Zvfh or Zve64d");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_fwvfunct6(funct6).val << 26))
}
fn encode_vfwunary0(
    vm: BitVector<1>,
    vs2: vregidx,
    vfwunary0: vfwunary0,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
        return err!(
            "(argument `vfwunary0` must be FWV_CVT_F_F and required at least one of extension: Zvfhmin or Zve64d) or (argument `vfwunary0` must be FWV_CVT_F_XU and required at least one of extension: Zvfh or Zve32f or Zve64d) or (argument `vfwunary0` must be FWV_CVT_F_X and required at least one of extension: Zvfh or Zve32f or Zve64d) or (not (argument `vfwunary0` must be FWV_CVT_F_F or FWV_CVT_F_XU or FWV_CVT_F_X) and required at least one of extension: Zvfh or Zve64f)"
        );
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_vfwunary0_vs1(vfwunary0).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010010_u32 << 26))
}
fn encode_vfwcvtbf16_f_f_v(
    vm: BitVector<1>,
    vs2: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvfbfmin)) {
        return err!("required extension Zvfbfmin");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b01101001_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010010_u32 << 26))
}
fn encode_fwvfmatype(
    funct6: fwvfmafunct6,
    vm: BitVector<1>,
    rs1: fregidx,
    vs2: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64d)))
    {
        return err!("required at least one of extension: Zvfh or Zve64d");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b101_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_fwvfmafunct6(funct6).val << 26))
}
fn encode_fwvvmatype(
    funct6: fwvvmafunct6,
    vm: BitVector<1>,
    vs1: vregidx,
    vs2: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64d)))
    {
        return err!("required at least one of extension: Zvfh or Zve64d");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_vreg(vs2).val << 15)
        | (encdec_vreg(vs1).val << 20)
        | (vm.val << 25)
        | (encdec_fwvvmafunct6(funct6).val << 26))
}
fn encode_vfwmaccbf16_vf(
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: fregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvfbfwma)) {
        return err!("required extension Zvfbfwma");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b101_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b111011_u32 << 26))
}
fn encode_vfwmaccbf16_vv(
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvfbfwma)) {
        return err!("required extension Zvfbfwma");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b111011_u32 << 26))
}
fn encode_rfwvvtype(
    funct6: rfwvvfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64d)))
    {
        return err!("required at least one of extension: Zvfh or Zve64d");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_rfwvvfunct6(funct6).val << 26))
}
fn encode_vghsh_vv(vs2: vregidx, vs1: vregidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvkg)) {
        return err!("required extension Zvkg");
    }
    Ok(0b1110111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b010_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b1011001_u32 << 25))
}
fn encode_vgmul_vv(vs2: vregidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvkg)) {
        return err!("required extension Zvkg");
    }
    Ok(0b1110111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b10001010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (0b1010001_u32 << 25))
}
fn encode_vid_v(vm: BitVector<1>, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b0000010001010_u32 << 12)
        | (vm.val << 25)
        | (0b010100_u32 << 26))
}
fn encode_viota_m(
    vm: BitVector<1>,
    vs2: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b10000010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010100_u32 << 26))
}
fn encode_vlretype(
    nf: nfields_pow2,
    rs1: regidx,
    width: vlewidth,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b0000111_u32
        | (encdec_vreg(vd).val << 7)
        | (encdec_vlewidth(width).val << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000101000_u32 << 20)
        | (encdec_nfields_pow2(nf).val << 29))
}
fn encode_vlsegtype(
    nf: nfields,
    vm: BitVector<1>,
    rs1: regidx,
    width: vlewidth,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b0000111_u32
        | (encdec_vreg(vd).val << 7)
        | (encdec_vlewidth(width).val << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b00000_u32 << 20)
        | (vm.val << 25)
        | (0b000_u32 << 26)
        | (encdec_nfields(nf).val << 29))
}
fn encode_vlsegfftype(
    nf: nfields,
    vm: BitVector<1>,
    rs1: regidx,
    width: vlewidth,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b0000111_u32
        | (encdec_vreg(vd).val << 7)
        | (encdec_vlewidth(width).val << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b10000_u32 << 20)
        | (vm.val << 25)
        | (0b000_u32 << 26)
        | (encdec_nfields(nf).val << 29))
}
fn encode_vmtype(rs1: regidx, vd_or_vs3: vregidx, op: vmlsop, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zve32x)) {
        return err!("required extension Zve32x");
    }
    Ok((encdec_lsop(op).val << 0)
        | (encdec_vreg(vd_or_vs3).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000000101011_u32 << 20))
}
fn encode_vlxsegtype(
    nf: nfields,
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: regidx,
    width: vlewidth,
    vd: vregidx,
    mop: indexed_mop,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zve32x)) {
        return err!("required extension Zve32x");
    }
    Ok(0b0000111_u32
        | (encdec_vreg(vd).val << 7)
        | (encdec_vlewidth(width).val << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_indexed_mop(mop).val << 26)
        | (0b0_u32 << 28)
        | (encdec_nfields(nf).val << 29))
}
fn encode_vlssegtype(
    nf: nfields,
    vm: BitVector<1>,
    rs2: regidx,
    rs1: regidx,
    width: vlewidth,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b0000111_u32
        | (encdec_vreg(vd).val << 7)
        | (encdec_vlewidth(width).val << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (vm.val << 25)
        | (0b010_u32 << 26)
        | (encdec_nfields(nf).val << 29))
}
fn encode_mvvmatype(
    funct6: mvvmafunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b010_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_mvvmafunct6(funct6).val << 26))
}
fn encode_mvxmatype(
    funct6: mvxmafunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: regidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b110_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_mvxmafunct6(funct6).val << 26))
}
fn encode_vimctype(
    funct6: vimcfunct6,
    vs2: vregidx,
    simm: BitVector<5>,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b011_u32 << 12)
        | (simm.val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b1_u32 << 25)
        | (encdec_vimcfunct6(funct6).val << 26))
}
fn encode_vimtype(
    funct6: vimfunct6,
    vs2: vregidx,
    simm: BitVector<5>,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b011_u32 << 12)
        | (simm.val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b0_u32 << 25)
        | (encdec_vimfunct6(funct6).val << 26))
}
fn encode_vvmctype(
    funct6: vvmcfunct6,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b1_u32 << 25)
        | (encdec_vvmcfunct6(funct6).val << 26))
}
fn encode_vvmtype(
    funct6: vvmfunct6,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b0_u32 << 25)
        | (encdec_vvmfunct6(funct6).val << 26))
}
fn encode_vxmctype(
    funct6: vxmcfunct6,
    vs2: vregidx,
    rs1: regidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b1_u32 << 25)
        | (encdec_vxmcfunct6(funct6).val << 26))
}
fn encode_vxmtype(
    funct6: vxmfunct6,
    vs2: vregidx,
    rs1: regidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b0_u32 << 25)
        | (encdec_vxmfunct6(funct6).val << 26))
}
fn encode_mmtype(
    funct6: mmfunct6,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b010_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b1_u32 << 25)
        | (encdec_mmfunct6(funct6).val << 26))
}
fn encode_masktypei(
    vs2: vregidx,
    simm: BitVector<5>,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b011_u32 << 12)
        | (simm.val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b0101110_u32 << 25))
}
fn encode_masktypev(vs2: vregidx, vs1: vregidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b0101110_u32 << 25))
}
fn encode_masktypex(vs2: vregidx, rs1: regidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b0101110_u32 << 25))
}
fn encode_fvfmtype(
    funct6: fvfmfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: fregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
        || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
    {
        return err!("required at least one of extension: Zvfh or Zve32f or Zve64d");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b101_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_fvfmfunct6(funct6).val << 26))
}
fn encode_fvvmtype(
    funct6: fvvmfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvfh))
        || ((is_extension_enabled(ctx, Extension::Ext_Zve32f))
            || (is_extension_enabled(ctx, Extension::Ext_Zve64d))))
    {
        return err!("required at least one of extension: Zvfh or Zve32f or Zve64d");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_fvvmfunct6(funct6).val << 26))
}
fn encode_vmsbf_m(
    vm: BitVector<1>,
    vs2: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b00001010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010100_u32 << 26))
}
fn encode_vicmptype(
    funct6: vicmpfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    simm: BitVector<5>,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b011_u32 << 12)
        | (simm.val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_vicmpfunct6(funct6).val << 26))
}
fn encode_vvcmptype(
    funct6: vvcmpfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_vvcmpfunct6(funct6).val << 26))
}
fn encode_vxcmptype(
    funct6: vxcmpfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: regidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_vxcmpfunct6(funct6).val << 26))
}
fn encode_vmsif_m(
    vm: BitVector<1>,
    vs2: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b00011010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010100_u32 << 26))
}
fn encode_vmsof_m(
    vm: BitVector<1>,
    vs2: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b00010010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010100_u32 << 26))
}
fn encode_vmvsx(rs1: regidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b110_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b010000100000_u32 << 20))
}
fn encode_movetypei(vd: vregidx, simm: BitVector<5>, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b011_u32 << 12)
        | (simm.val << 15)
        | (0b010111100000_u32 << 20))
}
fn encode_movetypev(vs1: vregidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (0b010111100000_u32 << 20))
}
fn encode_movetypex(rs1: regidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b010111100000_u32 << 20))
}
fn encode_vmvxs(vs2: vregidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_reg(rd).val << 7)
        | (0b00000010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (0b0100001_u32 << 25))
}
fn encode_vmvrtype(vs2: vregidx, nreg: usize, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b011_u32 << 12)
        | (encdec_nreg(nreg).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b1001111_u32 << 25))
}
fn encode_nitype(
    funct6: nifunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    uimm: BitVector<5>,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b011_u32 << 12)
        | (uimm.val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_nifunct6(funct6).val << 26))
}
fn encode_nvtype(
    funct6: nvfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_nvfunct6(funct6).val << 26))
}
fn encode_nxtype(
    funct6: nxfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: regidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_nxfunct6(funct6).val << 26))
}
fn encode_nxstype(
    funct6: nxsfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: regidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_nxsfunct6(funct6).val << 26))
}
fn encode_nistype(
    funct6: nisfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    uimm: BitVector<5>,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b011_u32 << 12)
        | (uimm.val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_nisfunct6(funct6).val << 26))
}
fn encode_nvstype(
    funct6: nvsfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_nvsfunct6(funct6).val << 26))
}
fn encode_rmvvtype(
    funct6: rmvvfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b010_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_rmvvfunct6(funct6).val << 26))
}
fn encode_vrev8_v(
    vm: BitVector<1>,
    vs2: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvkb)) {
        return err!("required extension Zvkb");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b01001010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010010_u32 << 26))
}
fn encode_visg(
    funct6: visgfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    simm: BitVector<5>,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b011_u32 << 12)
        | (simm.val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_visgfunct6(funct6).val << 26))
}
fn encode_vxsg(
    funct6: vxsgfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: regidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_vxsgfunct6(funct6).val << 26))
}
fn encode_vrol_vv(
    vm: BitVector<1>,
    vs1: vregidx,
    vs2: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvkb)) {
        return err!("required extension Zvkb");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010101_u32 << 26))
}
fn encode_vrol_vx(
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: regidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvkb)) {
        return err!("required extension Zvkb");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010101_u32 << 26))
}
fn encode_vror_vi(
    vm: BitVector<1>,
    vs2: vregidx,
    uimm: BitVector<6>,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvkb)) {
        return err!("required extension Zvkb");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b011_u32 << 12)
        | (((uimm.val >> 0) & 0b11111) << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (((uimm.val >> 5) & 0b1) << 26)
        | (0b01010_u32 << 27))
}
fn encode_vror_vv(
    vm: BitVector<1>,
    vs1: vregidx,
    vs2: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvkb)) {
        return err!("required extension Zvkb");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010100_u32 << 26))
}
fn encode_vror_vx(
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: regidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvkb)) {
        return err!("required extension Zvkb");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010100_u32 << 26))
}
fn encode_vsretype(
    nf: nfields_pow2,
    rs1: regidx,
    vs3: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zve32x)) {
        return err!("required extension Zve32x");
    }
    Ok(0b0100111_u32
        | (encdec_vreg(vs3).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000101000_u32 << 20)
        | (encdec_nfields_pow2(nf).val << 29))
}
fn encode_vssegtype(
    nf: nfields,
    vm: BitVector<1>,
    rs1: regidx,
    width: vlewidth,
    vs3: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b0100111_u32
        | (encdec_vreg(vs3).val << 7)
        | (encdec_vlewidth(width).val << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b00000_u32 << 20)
        | (vm.val << 25)
        | (0b000_u32 << 26)
        | (encdec_nfields(nf).val << 29))
}
fn encode_vsetivli(
    _arg0: BitVector<3>,
    ma: BitVector<1>,
    ta: BitVector<1>,
    sew: BitVector<3>,
    lmul: BitVector<3>,
    uimm: BitVector<5>,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
    let vtr = BitVector::<2>::from_subword(_arg0.val);
    let actual = BitVector::<1>::from_subword(_arg0.val >> 2);
    let expected = BitVector::<1>::new(0b0);
    if actual != expected {
        return err!("bit #2 has to be 0b0, got 0b{:01b}", actual.val);
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zve32x)) {
        return err!("required extension Zve32x");
    }
    Ok(0b1010111_u32
        | (encdec_reg(rd).val << 7)
        | (0b111_u32 << 12)
        | (uimm.val << 15)
        | (lmul.val << 20)
        | (sew.val << 23)
        | (ta.val << 26)
        | (ma.val << 27)
        | (vtr.val << 28)
        | (0b11_u32 << 30))
}
fn encode_vsetvl(rs2: regidx, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zve32x)) {
        return err!("required extension Zve32x");
    }
    Ok(0b1010111_u32
        | (encdec_reg(rd).val << 7)
        | (0b111_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b1000000_u32 << 25))
}
fn encode_vsetvli(
    vtr: BitVector<3>,
    ma: BitVector<1>,
    ta: BitVector<1>,
    sew: BitVector<3>,
    lmul: BitVector<3>,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zve32x)) {
        return err!("required extension Zve32x");
    }
    Ok(0b1010111_u32
        | (encdec_reg(rd).val << 7)
        | (0b111_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (lmul.val << 20)
        | (sew.val << 23)
        | (ta.val << 26)
        | (ma.val << 27)
        | (vtr.val << 28)
        | (0b0_u32 << 31))
}
fn encode_vexttype(
    funct6: vextfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b010_u32 << 12)
        | (vext_vs1(funct6).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010010_u32 << 26))
}
fn encode_zvksha2type(
    funct6: zvk_vsha2_funct6,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvknha))
        || (is_extension_enabled(ctx, Extension::Ext_Zvknhb)))
    {
        return err!("required at least one of extension: Zvknha or Zvknhb");
    }
    Ok(0b1110111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b010_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b1_u32 << 25)
        | (encdec_vsha2(funct6).val << 26))
}
fn encode_vsha2ms_vv(vs2: vregidx, vs1: vregidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zvknha))
        || (is_extension_enabled(ctx, Extension::Ext_Zvknhb)))
    {
        return err!("required at least one of extension: Zvknha or Zvknhb");
    }
    Ok(0b1110111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b010_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b1011011_u32 << 25))
}
fn encode_vsm3c_vi(
    vs2: vregidx,
    uimm: BitVector<5>,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvksh)) {
        return err!("required extension Zvksh");
    }
    Ok(0b1110111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b010_u32 << 12)
        | (uimm.val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b1010111_u32 << 25))
}
fn encode_vsm3me_vv(vs2: vregidx, vs1: vregidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvksh)) {
        return err!("required extension Zvksh");
    }
    Ok(0b1110111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b010_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b1000001_u32 << 25))
}
fn encode_vsm4k_vi(
    vs2: vregidx,
    uimm: BitVector<5>,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvksed)) {
        return err!("required extension Zvksed");
    }
    Ok(0b1110111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b010_u32 << 12)
        | (uimm.val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b1000011_u32 << 25))
}
fn encode_zvksm4rtype(
    _arg0: zvk_vsm4r_funct6,
    vs2: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    match _arg0 {
        zvk_vsm4r_funct6::ZVK_VSM4R_VV => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zvksed)) {
                return err!("required extension Zvksed");
            }

            Ok(0b1110111_u32
                | (encdec_vreg(vd).val << 7)
                | (0b10000010_u32 << 12)
                | (encdec_vreg(vs2).val << 20)
                | (0b1010001_u32 << 25))
        }
        zvk_vsm4r_funct6::ZVK_VSM4R_VS => {
            if !(is_extension_enabled(ctx, Extension::Ext_Zvksed)) {
                return err!("required extension Zvksed");
            }

            Ok(0b1110111_u32
                | (encdec_vreg(vd).val << 7)
                | (0b10000010_u32 << 12)
                | (encdec_vreg(vs2).val << 20)
                | (0b1010011_u32 << 25))
        }
    }
}
fn encode_vsxsegtype(
    nf: nfields,
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: regidx,
    width: vlewidth,
    vs3: vregidx,
    mop: indexed_mop,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zve32x)) {
        return err!("required extension Zve32x");
    }
    Ok(0b0100111_u32
        | (encdec_vreg(vs3).val << 7)
        | (encdec_vlewidth(width).val << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_indexed_mop(mop).val << 26)
        | (0b0_u32 << 28)
        | (encdec_nfields(nf).val << 29))
}
fn encode_vsssegtype(
    nf: nfields,
    vm: BitVector<1>,
    rs2: regidx,
    rs1: regidx,
    width: vlewidth,
    vs3: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b0100111_u32
        | (encdec_vreg(vs3).val << 7)
        | (encdec_vlewidth(width).val << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (vm.val << 25)
        | (0b010_u32 << 26)
        | (encdec_nfields(nf).val << 29))
}
fn encode_zvwabda_vv(
    funct6: zvabd_vwabda_func6,
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvabd)) {
        return err!("required extension Zvabd");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_zvabd_vwabda_func6(funct6).val << 26))
}
fn encode_zvwabda_vx(
    funct6: zvabd_vwabda_func6,
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: regidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvabd)) {
        return err!("required extension Zvabd");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_zvabd_vwabda_func6(funct6).val << 26))
}
fn encode_wvvtype(
    funct6: wvvfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b010_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_wvvfunct6(funct6).val << 26))
}
fn encode_wvxtype(
    funct6: wvxfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: regidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b110_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_wvxfunct6(funct6).val << 26))
}
fn encode_wvtype(
    funct6: wvfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b010_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_wvfunct6(funct6).val << 26))
}
fn encode_wxtype(
    funct6: wxfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: regidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b110_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_wxfunct6(funct6).val << 26))
}
fn encode_wmvvtype(
    funct6: wmvvfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b010_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_wmvvfunct6(funct6).val << 26))
}
fn encode_wmvxtype(
    funct6: wmvxfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: regidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b110_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_wmvxfunct6(funct6).val << 26))
}
fn encode_rivvtype(
    funct6: rivvfunct6,
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !((is_extension_enabled(ctx, Extension::Ext_Zve32x))
        || (is_extension_enabled(ctx, Extension::Ext_Zve64x)))
    {
        return err!("required at least one of extension: Zve32x or Zve64x");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (encdec_rivvfunct6(funct6).val << 26))
}
fn encode_vwsll_vi(
    vm: BitVector<1>,
    vs2: vregidx,
    uimm: BitVector<5>,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvbb)) {
        return err!("required extension Zvbb");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b011_u32 << 12)
        | (uimm.val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b110101_u32 << 26))
}
fn encode_vwsll_vv(
    vm: BitVector<1>,
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvbb)) {
        return err!("required extension Zvbb");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_vreg(vs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b110101_u32 << 26))
}
fn encode_vwsll_vx(
    vm: BitVector<1>,
    vs2: vregidx,
    rs1: regidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvbb)) {
        return err!("required extension Zvbb");
    }
    Ok(0b1010111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b110101_u32 << 26))
}
fn encode_wfi() -> crate::Result<u32> {
    Ok(0b00010000010100000000000001110011_u32)
}
fn encode_wrs(op: wrsop, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zawrs)) {
        return err!("required extension Zawrs");
    }
    Ok(0b00000000000001110011_u32 | (encdec_wrsop(op).val << 20))
}
fn encode_xperm4(rs2: regidx, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zbkx)) {
        return err!("required extension Zbkx");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b010_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0010100_u32 << 25))
}
fn encode_xperm8(rs2: regidx, rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zbkx)) {
        return err!("required extension Zbkx");
    }
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b100_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0010100_u32 << 25))
}
fn encode_zip(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zbkb)) {
        return err!("required extension Zbkb");
    }
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000010001111_u32 << 20))
}
