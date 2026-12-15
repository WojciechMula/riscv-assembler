#![allow(clippy::identity_op)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::upper_case_acronyms)]
// Code generated automatically; DO NOT EDIT
use crate::err;
use crate::helpers::*;
/// The commit of https://github.com/riscv/sail-riscv the assembler is generated from.
pub const SAIL_HASH: &str = "d5310f5280a4b6274caec1e5af336fe62c953253";
/// The date of the commit `SAIL_HASH`, `YYYY-MM-DD`.
pub const SAIL_DATE: &str = "2026-12-08";
/// Assembles a single instruction.
///
/// The caller has to pass a trimmed line, i.e. the result of `str::trim()`:
/// there are no leading spaces and no comments, the line is not split.
pub fn assemble(s: &str, ctx: &Context, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let mut p = Parser::new(s);
    let code = assemble_aux(&mut p, ctx, l).map_err(|e| e.explain_missing_operand(s))?;
    p.expect_end()?;
    Ok(code)
}
fn assemble_aux(
    p: &mut Parser,
    ctx: &Context,
    l: &mut dyn LabelResolverTrait,
) -> crate::Result<u32> {
    let ident = p.consume_instruction();
    match ident.as_bytes() {
        b"add" => parse_add(p),
        b"add.uw" => parse_add_uw(p, ctx),
        b"addi" => parse_addi(p),
        b"addiw" => parse_addiw(p, ctx),
        b"addw" => parse_addw(p, ctx),
        b"aes32dsi" => parse_aes32dsi(p, ctx),
        b"aes32dsmi" => parse_aes32dsmi(p, ctx),
        b"aes32esi" => parse_aes32esi(p, ctx),
        b"aes32esmi" => parse_aes32esmi(p, ctx),
        b"aes64ds" => parse_aes64ds(p, ctx),
        b"aes64dsm" => parse_aes64dsm(p, ctx),
        b"aes64es" => parse_aes64es(p, ctx),
        b"aes64esm" => parse_aes64esm(p, ctx),
        b"aes64im" => parse_aes64im(p, ctx),
        b"aes64ks1i" => parse_aes64ks1i(p, ctx),
        b"aes64ks2" => parse_aes64ks2(p, ctx),
        b"amoadd.b" => parse_amoadd_b(p, ctx),
        b"amoadd.b.aq" => parse_amoadd_b_aq(p, ctx),
        b"amoadd.b.aqrl" => parse_amoadd_b_aqrl(p, ctx),
        b"amoadd.b.rl" => parse_amoadd_b_rl(p, ctx),
        b"amoadd.d" => parse_amoadd_d(p, ctx),
        b"amoadd.d.aq" => parse_amoadd_d_aq(p, ctx),
        b"amoadd.d.aqrl" => parse_amoadd_d_aqrl(p, ctx),
        b"amoadd.d.rl" => parse_amoadd_d_rl(p, ctx),
        b"amoadd.h" => parse_amoadd_h(p, ctx),
        b"amoadd.h.aq" => parse_amoadd_h_aq(p, ctx),
        b"amoadd.h.aqrl" => parse_amoadd_h_aqrl(p, ctx),
        b"amoadd.h.rl" => parse_amoadd_h_rl(p, ctx),
        b"amoadd.q" => parse_amoadd_q(p, ctx),
        b"amoadd.q.aq" => parse_amoadd_q_aq(p, ctx),
        b"amoadd.q.aqrl" => parse_amoadd_q_aqrl(p, ctx),
        b"amoadd.q.rl" => parse_amoadd_q_rl(p, ctx),
        b"amoadd.w" => parse_amoadd_w(p, ctx),
        b"amoadd.w.aq" => parse_amoadd_w_aq(p, ctx),
        b"amoadd.w.aqrl" => parse_amoadd_w_aqrl(p, ctx),
        b"amoadd.w.rl" => parse_amoadd_w_rl(p, ctx),
        b"amoand.b" => parse_amoand_b(p, ctx),
        b"amoand.b.aq" => parse_amoand_b_aq(p, ctx),
        b"amoand.b.aqrl" => parse_amoand_b_aqrl(p, ctx),
        b"amoand.b.rl" => parse_amoand_b_rl(p, ctx),
        b"amoand.d" => parse_amoand_d(p, ctx),
        b"amoand.d.aq" => parse_amoand_d_aq(p, ctx),
        b"amoand.d.aqrl" => parse_amoand_d_aqrl(p, ctx),
        b"amoand.d.rl" => parse_amoand_d_rl(p, ctx),
        b"amoand.h" => parse_amoand_h(p, ctx),
        b"amoand.h.aq" => parse_amoand_h_aq(p, ctx),
        b"amoand.h.aqrl" => parse_amoand_h_aqrl(p, ctx),
        b"amoand.h.rl" => parse_amoand_h_rl(p, ctx),
        b"amoand.q" => parse_amoand_q(p, ctx),
        b"amoand.q.aq" => parse_amoand_q_aq(p, ctx),
        b"amoand.q.aqrl" => parse_amoand_q_aqrl(p, ctx),
        b"amoand.q.rl" => parse_amoand_q_rl(p, ctx),
        b"amoand.w" => parse_amoand_w(p, ctx),
        b"amoand.w.aq" => parse_amoand_w_aq(p, ctx),
        b"amoand.w.aqrl" => parse_amoand_w_aqrl(p, ctx),
        b"amoand.w.rl" => parse_amoand_w_rl(p, ctx),
        b"amocas.b" => parse_amocas_b(p, ctx),
        b"amocas.b.aq" => parse_amocas_b_aq(p, ctx),
        b"amocas.b.aqrl" => parse_amocas_b_aqrl(p, ctx),
        b"amocas.b.rl" => parse_amocas_b_rl(p, ctx),
        b"amocas.d" => parse_amocas_d(p, ctx),
        b"amocas.d.aq" => parse_amocas_d_aq(p, ctx),
        b"amocas.d.aqrl" => parse_amocas_d_aqrl(p, ctx),
        b"amocas.d.rl" => parse_amocas_d_rl(p, ctx),
        b"amocas.h" => parse_amocas_h(p, ctx),
        b"amocas.h.aq" => parse_amocas_h_aq(p, ctx),
        b"amocas.h.aqrl" => parse_amocas_h_aqrl(p, ctx),
        b"amocas.h.rl" => parse_amocas_h_rl(p, ctx),
        b"amocas.q" => parse_amocas_q(p, ctx),
        b"amocas.q.aq" => parse_amocas_q_aq(p, ctx),
        b"amocas.q.aqrl" => parse_amocas_q_aqrl(p, ctx),
        b"amocas.q.rl" => parse_amocas_q_rl(p, ctx),
        b"amocas.w" => parse_amocas_w(p, ctx),
        b"amocas.w.aq" => parse_amocas_w_aq(p, ctx),
        b"amocas.w.aqrl" => parse_amocas_w_aqrl(p, ctx),
        b"amocas.w.rl" => parse_amocas_w_rl(p, ctx),
        b"amomax.b" => parse_amomax_b(p, ctx),
        b"amomax.b.aq" => parse_amomax_b_aq(p, ctx),
        b"amomax.b.aqrl" => parse_amomax_b_aqrl(p, ctx),
        b"amomax.b.rl" => parse_amomax_b_rl(p, ctx),
        b"amomax.d" => parse_amomax_d(p, ctx),
        b"amomax.d.aq" => parse_amomax_d_aq(p, ctx),
        b"amomax.d.aqrl" => parse_amomax_d_aqrl(p, ctx),
        b"amomax.d.rl" => parse_amomax_d_rl(p, ctx),
        b"amomax.h" => parse_amomax_h(p, ctx),
        b"amomax.h.aq" => parse_amomax_h_aq(p, ctx),
        b"amomax.h.aqrl" => parse_amomax_h_aqrl(p, ctx),
        b"amomax.h.rl" => parse_amomax_h_rl(p, ctx),
        b"amomax.q" => parse_amomax_q(p, ctx),
        b"amomax.q.aq" => parse_amomax_q_aq(p, ctx),
        b"amomax.q.aqrl" => parse_amomax_q_aqrl(p, ctx),
        b"amomax.q.rl" => parse_amomax_q_rl(p, ctx),
        b"amomax.w" => parse_amomax_w(p, ctx),
        b"amomax.w.aq" => parse_amomax_w_aq(p, ctx),
        b"amomax.w.aqrl" => parse_amomax_w_aqrl(p, ctx),
        b"amomax.w.rl" => parse_amomax_w_rl(p, ctx),
        b"amomaxu.b" => parse_amomaxu_b(p, ctx),
        b"amomaxu.b.aq" => parse_amomaxu_b_aq(p, ctx),
        b"amomaxu.b.aqrl" => parse_amomaxu_b_aqrl(p, ctx),
        b"amomaxu.b.rl" => parse_amomaxu_b_rl(p, ctx),
        b"amomaxu.d" => parse_amomaxu_d(p, ctx),
        b"amomaxu.d.aq" => parse_amomaxu_d_aq(p, ctx),
        b"amomaxu.d.aqrl" => parse_amomaxu_d_aqrl(p, ctx),
        b"amomaxu.d.rl" => parse_amomaxu_d_rl(p, ctx),
        b"amomaxu.h" => parse_amomaxu_h(p, ctx),
        b"amomaxu.h.aq" => parse_amomaxu_h_aq(p, ctx),
        b"amomaxu.h.aqrl" => parse_amomaxu_h_aqrl(p, ctx),
        b"amomaxu.h.rl" => parse_amomaxu_h_rl(p, ctx),
        b"amomaxu.q" => parse_amomaxu_q(p, ctx),
        b"amomaxu.q.aq" => parse_amomaxu_q_aq(p, ctx),
        b"amomaxu.q.aqrl" => parse_amomaxu_q_aqrl(p, ctx),
        b"amomaxu.q.rl" => parse_amomaxu_q_rl(p, ctx),
        b"amomaxu.w" => parse_amomaxu_w(p, ctx),
        b"amomaxu.w.aq" => parse_amomaxu_w_aq(p, ctx),
        b"amomaxu.w.aqrl" => parse_amomaxu_w_aqrl(p, ctx),
        b"amomaxu.w.rl" => parse_amomaxu_w_rl(p, ctx),
        b"amomin.b" => parse_amomin_b(p, ctx),
        b"amomin.b.aq" => parse_amomin_b_aq(p, ctx),
        b"amomin.b.aqrl" => parse_amomin_b_aqrl(p, ctx),
        b"amomin.b.rl" => parse_amomin_b_rl(p, ctx),
        b"amomin.d" => parse_amomin_d(p, ctx),
        b"amomin.d.aq" => parse_amomin_d_aq(p, ctx),
        b"amomin.d.aqrl" => parse_amomin_d_aqrl(p, ctx),
        b"amomin.d.rl" => parse_amomin_d_rl(p, ctx),
        b"amomin.h" => parse_amomin_h(p, ctx),
        b"amomin.h.aq" => parse_amomin_h_aq(p, ctx),
        b"amomin.h.aqrl" => parse_amomin_h_aqrl(p, ctx),
        b"amomin.h.rl" => parse_amomin_h_rl(p, ctx),
        b"amomin.q" => parse_amomin_q(p, ctx),
        b"amomin.q.aq" => parse_amomin_q_aq(p, ctx),
        b"amomin.q.aqrl" => parse_amomin_q_aqrl(p, ctx),
        b"amomin.q.rl" => parse_amomin_q_rl(p, ctx),
        b"amomin.w" => parse_amomin_w(p, ctx),
        b"amomin.w.aq" => parse_amomin_w_aq(p, ctx),
        b"amomin.w.aqrl" => parse_amomin_w_aqrl(p, ctx),
        b"amomin.w.rl" => parse_amomin_w_rl(p, ctx),
        b"amominu.b" => parse_amominu_b(p, ctx),
        b"amominu.b.aq" => parse_amominu_b_aq(p, ctx),
        b"amominu.b.aqrl" => parse_amominu_b_aqrl(p, ctx),
        b"amominu.b.rl" => parse_amominu_b_rl(p, ctx),
        b"amominu.d" => parse_amominu_d(p, ctx),
        b"amominu.d.aq" => parse_amominu_d_aq(p, ctx),
        b"amominu.d.aqrl" => parse_amominu_d_aqrl(p, ctx),
        b"amominu.d.rl" => parse_amominu_d_rl(p, ctx),
        b"amominu.h" => parse_amominu_h(p, ctx),
        b"amominu.h.aq" => parse_amominu_h_aq(p, ctx),
        b"amominu.h.aqrl" => parse_amominu_h_aqrl(p, ctx),
        b"amominu.h.rl" => parse_amominu_h_rl(p, ctx),
        b"amominu.q" => parse_amominu_q(p, ctx),
        b"amominu.q.aq" => parse_amominu_q_aq(p, ctx),
        b"amominu.q.aqrl" => parse_amominu_q_aqrl(p, ctx),
        b"amominu.q.rl" => parse_amominu_q_rl(p, ctx),
        b"amominu.w" => parse_amominu_w(p, ctx),
        b"amominu.w.aq" => parse_amominu_w_aq(p, ctx),
        b"amominu.w.aqrl" => parse_amominu_w_aqrl(p, ctx),
        b"amominu.w.rl" => parse_amominu_w_rl(p, ctx),
        b"amoor.b" => parse_amoor_b(p, ctx),
        b"amoor.b.aq" => parse_amoor_b_aq(p, ctx),
        b"amoor.b.aqrl" => parse_amoor_b_aqrl(p, ctx),
        b"amoor.b.rl" => parse_amoor_b_rl(p, ctx),
        b"amoor.d" => parse_amoor_d(p, ctx),
        b"amoor.d.aq" => parse_amoor_d_aq(p, ctx),
        b"amoor.d.aqrl" => parse_amoor_d_aqrl(p, ctx),
        b"amoor.d.rl" => parse_amoor_d_rl(p, ctx),
        b"amoor.h" => parse_amoor_h(p, ctx),
        b"amoor.h.aq" => parse_amoor_h_aq(p, ctx),
        b"amoor.h.aqrl" => parse_amoor_h_aqrl(p, ctx),
        b"amoor.h.rl" => parse_amoor_h_rl(p, ctx),
        b"amoor.q" => parse_amoor_q(p, ctx),
        b"amoor.q.aq" => parse_amoor_q_aq(p, ctx),
        b"amoor.q.aqrl" => parse_amoor_q_aqrl(p, ctx),
        b"amoor.q.rl" => parse_amoor_q_rl(p, ctx),
        b"amoor.w" => parse_amoor_w(p, ctx),
        b"amoor.w.aq" => parse_amoor_w_aq(p, ctx),
        b"amoor.w.aqrl" => parse_amoor_w_aqrl(p, ctx),
        b"amoor.w.rl" => parse_amoor_w_rl(p, ctx),
        b"amoswap.b" => parse_amoswap_b(p, ctx),
        b"amoswap.b.aq" => parse_amoswap_b_aq(p, ctx),
        b"amoswap.b.aqrl" => parse_amoswap_b_aqrl(p, ctx),
        b"amoswap.b.rl" => parse_amoswap_b_rl(p, ctx),
        b"amoswap.d" => parse_amoswap_d(p, ctx),
        b"amoswap.d.aq" => parse_amoswap_d_aq(p, ctx),
        b"amoswap.d.aqrl" => parse_amoswap_d_aqrl(p, ctx),
        b"amoswap.d.rl" => parse_amoswap_d_rl(p, ctx),
        b"amoswap.h" => parse_amoswap_h(p, ctx),
        b"amoswap.h.aq" => parse_amoswap_h_aq(p, ctx),
        b"amoswap.h.aqrl" => parse_amoswap_h_aqrl(p, ctx),
        b"amoswap.h.rl" => parse_amoswap_h_rl(p, ctx),
        b"amoswap.q" => parse_amoswap_q(p, ctx),
        b"amoswap.q.aq" => parse_amoswap_q_aq(p, ctx),
        b"amoswap.q.aqrl" => parse_amoswap_q_aqrl(p, ctx),
        b"amoswap.q.rl" => parse_amoswap_q_rl(p, ctx),
        b"amoswap.w" => parse_amoswap_w(p, ctx),
        b"amoswap.w.aq" => parse_amoswap_w_aq(p, ctx),
        b"amoswap.w.aqrl" => parse_amoswap_w_aqrl(p, ctx),
        b"amoswap.w.rl" => parse_amoswap_w_rl(p, ctx),
        b"amoxor.b" => parse_amoxor_b(p, ctx),
        b"amoxor.b.aq" => parse_amoxor_b_aq(p, ctx),
        b"amoxor.b.aqrl" => parse_amoxor_b_aqrl(p, ctx),
        b"amoxor.b.rl" => parse_amoxor_b_rl(p, ctx),
        b"amoxor.d" => parse_amoxor_d(p, ctx),
        b"amoxor.d.aq" => parse_amoxor_d_aq(p, ctx),
        b"amoxor.d.aqrl" => parse_amoxor_d_aqrl(p, ctx),
        b"amoxor.d.rl" => parse_amoxor_d_rl(p, ctx),
        b"amoxor.h" => parse_amoxor_h(p, ctx),
        b"amoxor.h.aq" => parse_amoxor_h_aq(p, ctx),
        b"amoxor.h.aqrl" => parse_amoxor_h_aqrl(p, ctx),
        b"amoxor.h.rl" => parse_amoxor_h_rl(p, ctx),
        b"amoxor.q" => parse_amoxor_q(p, ctx),
        b"amoxor.q.aq" => parse_amoxor_q_aq(p, ctx),
        b"amoxor.q.aqrl" => parse_amoxor_q_aqrl(p, ctx),
        b"amoxor.q.rl" => parse_amoxor_q_rl(p, ctx),
        b"amoxor.w" => parse_amoxor_w(p, ctx),
        b"amoxor.w.aq" => parse_amoxor_w_aq(p, ctx),
        b"amoxor.w.aqrl" => parse_amoxor_w_aqrl(p, ctx),
        b"amoxor.w.rl" => parse_amoxor_w_rl(p, ctx),
        b"and" => parse_and(p),
        b"andi" => parse_andi(p),
        b"andn" => parse_andn(p, ctx),
        b"auipc" => parse_auipc(p),
        b"bclr" => parse_bclr(p, ctx),
        b"bclri" => parse_bclri(p, ctx),
        b"beq" => parse_beq(p),
        b"beqi" => parse_beqi(p, ctx),
        b"beqz" => parse_beqz(p, l),
        b"bext" => parse_bext(p, ctx),
        b"bexti" => parse_bexti(p, ctx),
        b"bge" => parse_bge(p),
        b"bgeu" => parse_bgeu(p),
        b"bgez" => parse_bgez(p, l),
        b"bgt" => parse_bgt(p, l),
        b"bgtu" => parse_bgtu(p, l),
        b"bgtz" => parse_bgtz(p, l),
        b"binv" => parse_binv(p, ctx),
        b"binvi" => parse_binvi(p, ctx),
        b"ble" => parse_ble(p, l),
        b"bleu" => parse_bleu(p, l),
        b"blez" => parse_blez(p, l),
        b"blt" => parse_blt(p),
        b"bltu" => parse_bltu(p),
        b"bltz" => parse_bltz(p, l),
        b"bne" => parse_bne(p),
        b"bnei" => parse_bnei(p, ctx),
        b"bnez" => parse_bnez(p, l),
        b"brev8" => parse_brev8(p, ctx),
        b"bset" => parse_bset(p, ctx),
        b"bseti" => parse_bseti(p, ctx),
        b"c.add" => parse_c_add(p, ctx),
        b"c.addi" => parse_c_addi(p, ctx),
        b"c.addi16sp" => parse_c_addi16sp(p, ctx),
        b"c.addi4spn" => parse_c_addi4spn(p, ctx),
        b"c.addiw" => parse_c_addiw(p, ctx),
        b"c.addw" => parse_c_addw(p, ctx),
        b"c.and" => parse_c_and(p, ctx),
        b"c.andi" => parse_c_andi(p, ctx),
        b"c.beqz" => parse_c_beqz(p, ctx),
        b"c.bnez" => parse_c_bnez(p, ctx),
        b"c.ebreak" => parse_c_ebreak(ctx),
        b"c.fld" => parse_c_fld(p, ctx),
        b"c.fldsp" => parse_c_fldsp(p, ctx),
        b"c.flw" => parse_c_flw(p, ctx),
        b"c.flwsp" => parse_c_flwsp(p, ctx),
        b"c.fsd" => parse_c_fsd(p, ctx),
        b"c.fsdsp" => parse_c_fsdsp(p, ctx),
        b"c.fsw" => parse_c_fsw(p, ctx),
        b"c.fswsp" => parse_c_fswsp(p, ctx),
        b"c.illegal" => parse_c_illegal(p),
        b"c.j" => parse_c_j(p, ctx),
        b"c.jal" => parse_c_jal(p, ctx),
        b"c.jalr" => parse_c_jalr(p, ctx),
        b"c.jr" => parse_c_jr(p, ctx),
        b"c.lbu" => parse_c_lbu(p, ctx),
        b"c.ld" => parse_c_ld(p, ctx),
        b"c.ldsp" => parse_c_ldsp(p, ctx),
        b"c.lh" => parse_c_lh(p, ctx),
        b"c.lhu" => parse_c_lhu(p, ctx),
        b"c.li" => parse_c_li(p, ctx),
        b"c.lui" => parse_c_lui(p, ctx),
        b"c.lw" => parse_c_lw(p, ctx),
        b"c.lwsp" => parse_c_lwsp(p, ctx),
        b"c.mop.1" => parse_c_mop_1(ctx),
        b"c.mop.11" => parse_c_mop_11(ctx),
        b"c.mop.13" => parse_c_mop_13(ctx),
        b"c.mop.15" => parse_c_mop_15(ctx),
        b"c.mop.3" => parse_c_mop_3(ctx),
        b"c.mop.5" => parse_c_mop_5(ctx),
        b"c.mop.7" => parse_c_mop_7(ctx),
        b"c.mop.9" => parse_c_mop_9(ctx),
        b"c.mul" => parse_c_mul(p, ctx),
        b"c.mv" => parse_c_mv(p, ctx),
        b"c.nop" => parse_c_nop(p, ctx),
        b"c.not" => parse_c_not(p, ctx),
        b"c.ntl.all" => parse_c_ntl_all(ctx),
        b"c.ntl.p1" => parse_c_ntl_p1(ctx),
        b"c.ntl.pall" => parse_c_ntl_pall(ctx),
        b"c.ntl.s1" => parse_c_ntl_s1(ctx),
        b"c.or" => parse_c_or(p, ctx),
        b"c.sb" => parse_c_sb(p, ctx),
        b"c.sd" => parse_c_sd(p, ctx),
        b"c.sdsp" => parse_c_sdsp(p, ctx),
        b"c.sext.b" => parse_c_sext_b(p, ctx),
        b"c.sext.h" => parse_c_sext_h(p, ctx),
        b"c.sh" => parse_c_sh(p, ctx),
        b"c.slli" => parse_c_slli(p, ctx),
        b"c.srai" => parse_c_srai(p, ctx),
        b"c.srli" => parse_c_srli(p, ctx),
        b"c.sspopchk" => parse_c_sspopchk(p, ctx),
        b"c.sspush" => parse_c_sspush(p, ctx),
        b"c.sub" => parse_c_sub(p, ctx),
        b"c.subw" => parse_c_subw(p, ctx),
        b"c.sw" => parse_c_sw(p, ctx),
        b"c.swsp" => parse_c_swsp(p, ctx),
        b"c.xor" => parse_c_xor(p, ctx),
        b"c.zext.b" => parse_c_zext_b(p, ctx),
        b"c.zext.h" => parse_c_zext_h(p, ctx),
        b"c.zext.w" => parse_c_zext_w(p, ctx),
        b"cbo.clean" => parse_cbo_clean(p, ctx),
        b"cbo.flush" => parse_cbo_flush(p, ctx),
        b"cbo.inval" => parse_cbo_inval(p, ctx),
        b"cbo.zero" => parse_cbo_zero(p, ctx),
        b"clmul" => parse_clmul(p, ctx),
        b"clmulh" => parse_clmulh(p, ctx),
        b"clmulr" => parse_clmulr(p, ctx),
        b"clz" => parse_clz(p, ctx),
        b"clzw" => parse_clzw(p, ctx),
        b"cpop" => parse_cpop(p, ctx),
        b"cpopw" => parse_cpopw(p, ctx),
        b"csrc" => parse_csrc(p, ctx),
        b"csrci" => parse_csrci(p, ctx),
        b"csrr" => parse_csrr(p, ctx),
        b"csrrc" => parse_csrrc(p, ctx),
        b"csrrci" => parse_csrrci(p, ctx),
        b"csrrs" => parse_csrrs(p, ctx),
        b"csrrsi" => parse_csrrsi(p, ctx),
        b"csrrw" => parse_csrrw(p, ctx),
        b"csrrwi" => parse_csrrwi(p, ctx),
        b"csrs" => parse_csrs(p, ctx),
        b"csrsi" => parse_csrsi(p, ctx),
        b"csrw" => parse_csrw(p, ctx),
        b"csrwi" => parse_csrwi(p, ctx),
        b"ctz" => parse_ctz(p, ctx),
        b"ctzw" => parse_ctzw(p, ctx),
        b"czero.eqz" => parse_czero_eqz(p, ctx),
        b"czero.nez" => parse_czero_nez(p, ctx),
        b"div" => parse_div(p, ctx),
        b"divu" => parse_divu(p, ctx),
        b"divuw" => parse_divuw(p, ctx),
        b"divw" => parse_divw(p, ctx),
        b"ebreak" => parse_ebreak(),
        b"ecall" => parse_ecall(),
        b"fabs.d" => parse_fabs_d(p, ctx),
        b"fabs.h" => parse_fabs_h(p, ctx),
        b"fabs.s" => parse_fabs_s(p, ctx),
        b"fadd.d" => parse_fadd_d(p, ctx),
        b"fadd.h" => parse_fadd_h(p, ctx),
        b"fadd.s" => parse_fadd_s(p, ctx),
        b"fclass.d" => parse_fclass_d(p, ctx),
        b"fclass.h" => parse_fclass_h(p, ctx),
        b"fclass.s" => parse_fclass_s(p, ctx),
        b"fcvt.bf16.s" => parse_fcvt_bf16_s(p, ctx),
        b"fcvt.d.h" => parse_fcvt_d_h(p, ctx),
        b"fcvt.d.l" => parse_fcvt_d_l(p, ctx),
        b"fcvt.d.lu" => parse_fcvt_d_lu(p, ctx),
        b"fcvt.d.s" => parse_fcvt_d_s(p, ctx),
        b"fcvt.d.w" => parse_fcvt_d_w(p, ctx),
        b"fcvt.d.wu" => parse_fcvt_d_wu(p, ctx),
        b"fcvt.h.d" => parse_fcvt_h_d(p, ctx),
        b"fcvt.h.l" => parse_fcvt_h_l(p, ctx),
        b"fcvt.h.lu" => parse_fcvt_h_lu(p, ctx),
        b"fcvt.h.s" => parse_fcvt_h_s(p, ctx),
        b"fcvt.h.w" => parse_fcvt_h_w(p, ctx),
        b"fcvt.h.wu" => parse_fcvt_h_wu(p, ctx),
        b"fcvt.l.d" => parse_fcvt_l_d(p, ctx),
        b"fcvt.l.h" => parse_fcvt_l_h(p, ctx),
        b"fcvt.l.s" => parse_fcvt_l_s(p, ctx),
        b"fcvt.lu.d" => parse_fcvt_lu_d(p, ctx),
        b"fcvt.lu.h" => parse_fcvt_lu_h(p, ctx),
        b"fcvt.lu.s" => parse_fcvt_lu_s(p, ctx),
        b"fcvt.s.bf16" => parse_fcvt_s_bf16(p, ctx),
        b"fcvt.s.d" => parse_fcvt_s_d(p, ctx),
        b"fcvt.s.h" => parse_fcvt_s_h(p, ctx),
        b"fcvt.s.l" => parse_fcvt_s_l(p, ctx),
        b"fcvt.s.lu" => parse_fcvt_s_lu(p, ctx),
        b"fcvt.s.w" => parse_fcvt_s_w(p, ctx),
        b"fcvt.s.wu" => parse_fcvt_s_wu(p, ctx),
        b"fcvt.w.d" => parse_fcvt_w_d(p, ctx),
        b"fcvt.w.h" => parse_fcvt_w_h(p, ctx),
        b"fcvt.w.s" => parse_fcvt_w_s(p, ctx),
        b"fcvt.wu.d" => parse_fcvt_wu_d(p, ctx),
        b"fcvt.wu.h" => parse_fcvt_wu_h(p, ctx),
        b"fcvt.wu.s" => parse_fcvt_wu_s(p, ctx),
        b"fcvtmod.w.d" => parse_fcvtmod_w_d(p, ctx),
        b"fdiv.d" => parse_fdiv_d(p, ctx),
        b"fdiv.h" => parse_fdiv_h(p, ctx),
        b"fdiv.s" => parse_fdiv_s(p, ctx),
        b"fence" => parse_fence(p),
        b"fence.i" => parse_fence_i(ctx),
        b"fence.tso" => parse_fence_tso(),
        b"feq.d" => parse_feq_d(p, ctx),
        b"feq.h" => parse_feq_h(p, ctx),
        b"feq.s" => parse_feq_s(p, ctx),
        b"fge.d" => parse_fge_d(p, ctx),
        b"fge.h" => parse_fge_h(p, ctx),
        b"fge.s" => parse_fge_s(p, ctx),
        b"fgt.d" => parse_fgt_d(p, ctx),
        b"fgt.h" => parse_fgt_h(p, ctx),
        b"fgt.s" => parse_fgt_s(p, ctx),
        b"flb" => parse_flb(p, ctx),
        b"fld" => parse_fld(p, ctx),
        b"fle.d" => parse_fle_d(p, ctx),
        b"fle.h" => parse_fle_h(p, ctx),
        b"fle.s" => parse_fle_s(p, ctx),
        b"fleq.d" => parse_fleq_d(p, ctx),
        b"fleq.h" => parse_fleq_h(p, ctx),
        b"fleq.s" => parse_fleq_s(p, ctx),
        b"flh" => parse_flh(p, ctx),
        b"fli.d" => parse_fli_d(p, ctx),
        b"fli.h" => parse_fli_h(p, ctx),
        b"fli.s" => parse_fli_s(p, ctx),
        b"flt.d" => parse_flt_d(p, ctx),
        b"flt.h" => parse_flt_h(p, ctx),
        b"flt.s" => parse_flt_s(p, ctx),
        b"fltq.d" => parse_fltq_d(p, ctx),
        b"fltq.h" => parse_fltq_h(p, ctx),
        b"fltq.s" => parse_fltq_s(p, ctx),
        b"flw" => parse_flw(p, ctx),
        b"fmadd.d" => parse_fmadd_d(p, ctx),
        b"fmadd.h" => parse_fmadd_h(p, ctx),
        b"fmadd.s" => parse_fmadd_s(p, ctx),
        b"fmax.d" => parse_fmax_d(p, ctx),
        b"fmax.h" => parse_fmax_h(p, ctx),
        b"fmax.s" => parse_fmax_s(p, ctx),
        b"fmaxm.d" => parse_fmaxm_d(p, ctx),
        b"fmaxm.h" => parse_fmaxm_h(p, ctx),
        b"fmaxm.s" => parse_fmaxm_s(p, ctx),
        b"fmin.d" => parse_fmin_d(p, ctx),
        b"fmin.h" => parse_fmin_h(p, ctx),
        b"fmin.s" => parse_fmin_s(p, ctx),
        b"fminm.d" => parse_fminm_d(p, ctx),
        b"fminm.h" => parse_fminm_h(p, ctx),
        b"fminm.s" => parse_fminm_s(p, ctx),
        b"fmsub.d" => parse_fmsub_d(p, ctx),
        b"fmsub.h" => parse_fmsub_h(p, ctx),
        b"fmsub.s" => parse_fmsub_s(p, ctx),
        b"fmul.d" => parse_fmul_d(p, ctx),
        b"fmul.h" => parse_fmul_h(p, ctx),
        b"fmul.s" => parse_fmul_s(p, ctx),
        b"fmv.d" => parse_fmv_d(p, ctx),
        b"fmv.d.x" => parse_fmv_d_x(p, ctx),
        b"fmv.h" => parse_fmv_h(p, ctx),
        b"fmv.h.x" => parse_fmv_h_x(p, ctx),
        b"fmv.s" => parse_fmv_s(p, ctx),
        b"fmv.w.x" => parse_fmv_w_x(p, ctx),
        b"fmv.x.d" => parse_fmv_x_d(p, ctx),
        b"fmv.x.h" => parse_fmv_x_h(p, ctx),
        b"fmv.x.w" => parse_fmv_x_w(p, ctx),
        b"fmvh.x.d" => parse_fmvh_x_d(p, ctx),
        b"fmvp.d.x" => parse_fmvp_d_x(p, ctx),
        b"fneg.d" => parse_fneg_d(p, ctx),
        b"fneg.h" => parse_fneg_h(p, ctx),
        b"fneg.s" => parse_fneg_s(p, ctx),
        b"fnmadd.d" => parse_fnmadd_d(p, ctx),
        b"fnmadd.h" => parse_fnmadd_h(p, ctx),
        b"fnmadd.s" => parse_fnmadd_s(p, ctx),
        b"fnmsub.d" => parse_fnmsub_d(p, ctx),
        b"fnmsub.h" => parse_fnmsub_h(p, ctx),
        b"fnmsub.s" => parse_fnmsub_s(p, ctx),
        b"frcsr" => parse_frcsr(p, ctx),
        b"frflags" => parse_frflags(p, ctx),
        b"fround.d" => parse_fround_d(p, ctx),
        b"fround.h" => parse_fround_h(p, ctx),
        b"fround.s" => parse_fround_s(p, ctx),
        b"froundnx.d" => parse_froundnx_d(p, ctx),
        b"froundnx.h" => parse_froundnx_h(p, ctx),
        b"froundnx.s" => parse_froundnx_s(p, ctx),
        b"frrm" => parse_frrm(p, ctx),
        b"fsb" => parse_fsb(p, ctx),
        b"fscsr" => parse_fscsr(p, ctx),
        b"fsd" => parse_fsd(p, ctx),
        b"fsflags" => parse_fsflags(p, ctx),
        b"fsflagsi" => parse_fsflagsi(p, ctx),
        b"fsgnj.d" => parse_fsgnj_d(p, ctx),
        b"fsgnj.h" => parse_fsgnj_h(p, ctx),
        b"fsgnj.s" => parse_fsgnj_s(p, ctx),
        b"fsgnjn.d" => parse_fsgnjn_d(p, ctx),
        b"fsgnjn.h" => parse_fsgnjn_h(p, ctx),
        b"fsgnjn.s" => parse_fsgnjn_s(p, ctx),
        b"fsgnjx.d" => parse_fsgnjx_d(p, ctx),
        b"fsgnjx.h" => parse_fsgnjx_h(p, ctx),
        b"fsgnjx.s" => parse_fsgnjx_s(p, ctx),
        b"fsh" => parse_fsh(p, ctx),
        b"fsqrt.d" => parse_fsqrt_d(p, ctx),
        b"fsqrt.h" => parse_fsqrt_h(p, ctx),
        b"fsqrt.s" => parse_fsqrt_s(p, ctx),
        b"fsrm" => parse_fsrm(p, ctx),
        b"fsrmi" => parse_fsrmi(p, ctx),
        b"fsub.d" => parse_fsub_d(p, ctx),
        b"fsub.h" => parse_fsub_h(p, ctx),
        b"fsub.s" => parse_fsub_s(p, ctx),
        b"fsw" => parse_fsw(p, ctx),
        b"hfence.gvma" => parse_hfence_gvma(p, ctx),
        b"hfence.vvma" => parse_hfence_vvma(p, ctx),
        b"hinval.gvma" => parse_hinval_gvma(p, ctx),
        b"hinval.vvma" => parse_hinval_vvma(p, ctx),
        b"hlv.b" => parse_hlv_b(p, ctx),
        b"hlv.bu" => parse_hlv_bu(p, ctx),
        b"hlv.d" => parse_hlv_d(p, ctx),
        b"hlv.du" => parse_hlv_du(p, ctx),
        b"hlv.h" => parse_hlv_h(p, ctx),
        b"hlv.hu" => parse_hlv_hu(p, ctx),
        b"hlv.w" => parse_hlv_w(p, ctx),
        b"hlv.wu" => parse_hlv_wu(p, ctx),
        b"hlvx.b" => parse_hlvx_b(p, ctx),
        b"hlvx.bu" => parse_hlvx_bu(p, ctx),
        b"hlvx.d" => parse_hlvx_d(p, ctx),
        b"hlvx.du" => parse_hlvx_du(p, ctx),
        b"hlvx.h" => parse_hlvx_h(p, ctx),
        b"hlvx.hu" => parse_hlvx_hu(p, ctx),
        b"hlvx.w" => parse_hlvx_w(p, ctx),
        b"hlvx.wu" => parse_hlvx_wu(p, ctx),
        b"hsv.b" => parse_hsv_b(p, ctx),
        b"hsv.d" => parse_hsv_d(p, ctx),
        b"hsv.h" => parse_hsv_h(p, ctx),
        b"hsv.w" => parse_hsv_w(p, ctx),
        b"illegal" => parse_illegal(p),
        b"j" => parse_j(p, l),
        b"jal" => parse_jal(p, l),
        b"jalr" => parse_jalr(p),
        b"jr" => parse_jr(p),
        b"lb" => parse_lb(p, ctx),
        b"lbu" => parse_lbu(p, ctx),
        b"ld" => parse_ld(p, ctx),
        b"ldu" => parse_ldu(p, ctx),
        b"lh" => parse_lh(p, ctx),
        b"lhu" => parse_lhu(p, ctx),
        b"lpad" => parse_lpad(p, ctx),
        b"lr.b" => parse_lr_b(p, ctx),
        b"lr.b.aq" => parse_lr_b_aq(p, ctx),
        b"lr.b.aqrl" => parse_lr_b_aqrl(p, ctx),
        b"lr.b.rl" => parse_lr_b_rl(p, ctx),
        b"lr.d" => parse_lr_d(p, ctx),
        b"lr.d.aq" => parse_lr_d_aq(p, ctx),
        b"lr.d.aqrl" => parse_lr_d_aqrl(p, ctx),
        b"lr.d.rl" => parse_lr_d_rl(p, ctx),
        b"lr.h" => parse_lr_h(p, ctx),
        b"lr.h.aq" => parse_lr_h_aq(p, ctx),
        b"lr.h.aqrl" => parse_lr_h_aqrl(p, ctx),
        b"lr.h.rl" => parse_lr_h_rl(p, ctx),
        b"lr.w" => parse_lr_w(p, ctx),
        b"lr.w.aq" => parse_lr_w_aq(p, ctx),
        b"lr.w.aqrl" => parse_lr_w_aqrl(p, ctx),
        b"lr.w.rl" => parse_lr_w_rl(p, ctx),
        b"lui" => parse_lui(p),
        b"lw" => parse_lw(p, ctx),
        b"lwu" => parse_lwu(p, ctx),
        b"lxb" => parse_lxb(p, ctx),
        b"lxbu" => parse_lxbu(p, ctx),
        b"lxd" => parse_lxd(p, ctx),
        b"lxdu" => parse_lxdu(p, ctx),
        b"lxh" => parse_lxh(p, ctx),
        b"lxhu" => parse_lxhu(p, ctx),
        b"lxsb" => parse_lxsb(p, ctx),
        b"lxsbu" => parse_lxsbu(p, ctx),
        b"lxsd" => parse_lxsd(p, ctx),
        b"lxsdu" => parse_lxsdu(p, ctx),
        b"lxsh" => parse_lxsh(p, ctx),
        b"lxshu" => parse_lxshu(p, ctx),
        b"lxsuwb" => parse_lxsuwb(p, ctx),
        b"lxsuwbu" => parse_lxsuwbu(p, ctx),
        b"lxsuwd" => parse_lxsuwd(p, ctx),
        b"lxsuwdu" => parse_lxsuwdu(p, ctx),
        b"lxsuwh" => parse_lxsuwh(p, ctx),
        b"lxsuwhu" => parse_lxsuwhu(p, ctx),
        b"lxsuww" => parse_lxsuww(p, ctx),
        b"lxsuwwu" => parse_lxsuwwu(p, ctx),
        b"lxsw" => parse_lxsw(p, ctx),
        b"lxswu" => parse_lxswu(p, ctx),
        b"lxw" => parse_lxw(p, ctx),
        b"lxwu" => parse_lxwu(p, ctx),
        b"max" => parse_max(p, ctx),
        b"maxu" => parse_maxu(p, ctx),
        b"min" => parse_min(p, ctx),
        b"minu" => parse_minu(p, ctx),
        b"mop.r.0" => parse_mop_r_0(p, ctx),
        b"mop.r.1" => parse_mop_r_1(p, ctx),
        b"mop.r.10" => parse_mop_r_10(p, ctx),
        b"mop.r.11" => parse_mop_r_11(p, ctx),
        b"mop.r.12" => parse_mop_r_12(p, ctx),
        b"mop.r.13" => parse_mop_r_13(p, ctx),
        b"mop.r.14" => parse_mop_r_14(p, ctx),
        b"mop.r.15" => parse_mop_r_15(p, ctx),
        b"mop.r.16" => parse_mop_r_16(p, ctx),
        b"mop.r.17" => parse_mop_r_17(p, ctx),
        b"mop.r.18" => parse_mop_r_18(p, ctx),
        b"mop.r.19" => parse_mop_r_19(p, ctx),
        b"mop.r.2" => parse_mop_r_2(p, ctx),
        b"mop.r.20" => parse_mop_r_20(p, ctx),
        b"mop.r.21" => parse_mop_r_21(p, ctx),
        b"mop.r.22" => parse_mop_r_22(p, ctx),
        b"mop.r.23" => parse_mop_r_23(p, ctx),
        b"mop.r.24" => parse_mop_r_24(p, ctx),
        b"mop.r.25" => parse_mop_r_25(p, ctx),
        b"mop.r.26" => parse_mop_r_26(p, ctx),
        b"mop.r.27" => parse_mop_r_27(p, ctx),
        b"mop.r.28" => parse_mop_r_28(p, ctx),
        b"mop.r.29" => parse_mop_r_29(p, ctx),
        b"mop.r.3" => parse_mop_r_3(p, ctx),
        b"mop.r.30" => parse_mop_r_30(p, ctx),
        b"mop.r.31" => parse_mop_r_31(p, ctx),
        b"mop.r.4" => parse_mop_r_4(p, ctx),
        b"mop.r.5" => parse_mop_r_5(p, ctx),
        b"mop.r.6" => parse_mop_r_6(p, ctx),
        b"mop.r.7" => parse_mop_r_7(p, ctx),
        b"mop.r.8" => parse_mop_r_8(p, ctx),
        b"mop.r.9" => parse_mop_r_9(p, ctx),
        b"mop.rr.0" => parse_mop_rr_0(p, ctx),
        b"mop.rr.1" => parse_mop_rr_1(p, ctx),
        b"mop.rr.2" => parse_mop_rr_2(p, ctx),
        b"mop.rr.3" => parse_mop_rr_3(p, ctx),
        b"mop.rr.4" => parse_mop_rr_4(p, ctx),
        b"mop.rr.5" => parse_mop_rr_5(p, ctx),
        b"mop.rr.6" => parse_mop_rr_6(p, ctx),
        b"mop.rr.7" => parse_mop_rr_7(p, ctx),
        b"mret" => parse_mret(),
        b"mul" => parse_mul(p, ctx),
        b"mulh" => parse_mulh(p, ctx),
        b"mulhsu" => parse_mulhsu(p, ctx),
        b"mulhu" => parse_mulhu(p, ctx),
        b"mulw" => parse_mulw(p, ctx),
        b"mv" => parse_mv(p),
        b"neg" => parse_neg(p),
        b"negw" => parse_negw(p, ctx),
        b"nop" => parse_nop(),
        b"not" => parse_not(p),
        b"ntl.all" => parse_ntl_all(ctx),
        b"ntl.p1" => parse_ntl_p1(ctx),
        b"ntl.pall" => parse_ntl_pall(ctx),
        b"ntl.s1" => parse_ntl_s1(ctx),
        b"or" => parse_or(p),
        b"orc.b" => parse_orc_b(p, ctx),
        b"ori" => parse_ori(p),
        b"orn" => parse_orn(p, ctx),
        b"pack" => parse_pack(p, ctx),
        b"packh" => parse_packh(p, ctx),
        b"packw" => parse_packw(p, ctx),
        b"pause" => parse_pause(ctx),
        b"prefetch.i" => parse_prefetch_i(p, ctx),
        b"prefetch.r" => parse_prefetch_r(p, ctx),
        b"prefetch.w" => parse_prefetch_w(p, ctx),
        b"rdcycle" => parse_rdcycle(p, ctx),
        b"rdcycleh" => parse_rdcycleh(p, ctx),
        b"rdinstret" => parse_rdinstret(p, ctx),
        b"rdinstreth" => parse_rdinstreth(p, ctx),
        b"rdtime" => parse_rdtime(p, ctx),
        b"rdtimeh" => parse_rdtimeh(p, ctx),
        b"rem" => parse_rem(p, ctx),
        b"remu" => parse_remu(p, ctx),
        b"remuw" => parse_remuw(p, ctx),
        b"remw" => parse_remw(p, ctx),
        b"ret" => parse_ret(),
        b"rev8" => parse_rev8(p, ctx),
        b"rol" => parse_rol(p, ctx),
        b"rolw" => parse_rolw(p, ctx),
        b"ror" => parse_ror(p, ctx),
        b"rori" => parse_rori(p, ctx),
        b"roriw" => parse_roriw(p, ctx),
        b"rorw" => parse_rorw(p, ctx),
        b"sb" => parse_sb(p, ctx),
        b"sc.b" => parse_sc_b(p, ctx),
        b"sc.b.aq" => parse_sc_b_aq(p, ctx),
        b"sc.b.aqrl" => parse_sc_b_aqrl(p, ctx),
        b"sc.b.rl" => parse_sc_b_rl(p, ctx),
        b"sc.d" => parse_sc_d(p, ctx),
        b"sc.d.aq" => parse_sc_d_aq(p, ctx),
        b"sc.d.aqrl" => parse_sc_d_aqrl(p, ctx),
        b"sc.d.rl" => parse_sc_d_rl(p, ctx),
        b"sc.h" => parse_sc_h(p, ctx),
        b"sc.h.aq" => parse_sc_h_aq(p, ctx),
        b"sc.h.aqrl" => parse_sc_h_aqrl(p, ctx),
        b"sc.h.rl" => parse_sc_h_rl(p, ctx),
        b"sc.w" => parse_sc_w(p, ctx),
        b"sc.w.aq" => parse_sc_w_aq(p, ctx),
        b"sc.w.aqrl" => parse_sc_w_aqrl(p, ctx),
        b"sc.w.rl" => parse_sc_w_rl(p, ctx),
        b"sd" => parse_sd(p, ctx),
        b"seqz" => parse_seqz(p),
        b"sext.b" => parse_sext_b(p, ctx),
        b"sext.h" => parse_sext_h(p, ctx),
        b"sext.w" => parse_sext_w(p, ctx),
        b"sfence.inval.ir" => parse_sfence_inval_ir(ctx),
        b"sfence.vma" => parse_sfence_vma(p, ctx),
        b"sfence.w.inval" => parse_sfence_w_inval(ctx),
        b"sgt" => parse_sgt(p),
        b"sgtu" => parse_sgtu(p),
        b"sgtz" => parse_sgtz(p),
        b"sh" => parse_sh(p, ctx),
        b"sh1add" => parse_sh1add(p, ctx),
        b"sh1add.uw" => parse_sh1add_uw(p, ctx),
        b"sh2add" => parse_sh2add(p, ctx),
        b"sh2add.uw" => parse_sh2add_uw(p, ctx),
        b"sh3add" => parse_sh3add(p, ctx),
        b"sh3add.uw" => parse_sh3add_uw(p, ctx),
        b"sha256sig0" => parse_sha256sig0(p, ctx),
        b"sha256sig1" => parse_sha256sig1(p, ctx),
        b"sha256sum0" => parse_sha256sum0(p, ctx),
        b"sha256sum1" => parse_sha256sum1(p, ctx),
        b"sha512sig0" => parse_sha512sig0(p, ctx),
        b"sha512sig0h" => parse_sha512sig0h(p, ctx),
        b"sha512sig0l" => parse_sha512sig0l(p, ctx),
        b"sha512sig1" => parse_sha512sig1(p, ctx),
        b"sha512sig1h" => parse_sha512sig1h(p, ctx),
        b"sha512sig1l" => parse_sha512sig1l(p, ctx),
        b"sha512sum0" => parse_sha512sum0(p, ctx),
        b"sha512sum0r" => parse_sha512sum0r(p, ctx),
        b"sha512sum1" => parse_sha512sum1(p, ctx),
        b"sha512sum1r" => parse_sha512sum1r(p, ctx),
        b"sinval.vma" => parse_sinval_vma(p, ctx),
        b"sll" => parse_sll(p),
        b"slli" => parse_slli(p, ctx),
        b"slli.uw" => parse_slli_uw(p, ctx),
        b"slliw" => parse_slliw(p, ctx),
        b"sllw" => parse_sllw(p, ctx),
        b"slt" => parse_slt(p),
        b"slti" => parse_slti(p),
        b"sltiu" => parse_sltiu(p),
        b"sltu" => parse_sltu(p),
        b"sltz" => parse_sltz(p),
        b"sm3p0" => parse_sm3p0(p, ctx),
        b"sm3p1" => parse_sm3p1(p, ctx),
        b"sm4ed" => parse_sm4ed(p, ctx),
        b"sm4ks" => parse_sm4ks(p, ctx),
        b"snez" => parse_snez(p),
        b"sra" => parse_sra(p),
        b"srai" => parse_srai(p, ctx),
        b"sraiw" => parse_sraiw(p, ctx),
        b"sraw" => parse_sraw(p, ctx),
        b"sret" => parse_sret(),
        b"srl" => parse_srl(p),
        b"srli" => parse_srli(p, ctx),
        b"srliw" => parse_srliw(p, ctx),
        b"srlw" => parse_srlw(p, ctx),
        b"ssamoswap.b" => parse_ssamoswap_b(p, ctx),
        b"ssamoswap.b.aq" => parse_ssamoswap_b_aq(p, ctx),
        b"ssamoswap.b.aqrl" => parse_ssamoswap_b_aqrl(p, ctx),
        b"ssamoswap.b.rl" => parse_ssamoswap_b_rl(p, ctx),
        b"ssamoswap.d" => parse_ssamoswap_d(p, ctx),
        b"ssamoswap.d.aq" => parse_ssamoswap_d_aq(p, ctx),
        b"ssamoswap.d.aqrl" => parse_ssamoswap_d_aqrl(p, ctx),
        b"ssamoswap.d.rl" => parse_ssamoswap_d_rl(p, ctx),
        b"ssamoswap.h" => parse_ssamoswap_h(p, ctx),
        b"ssamoswap.h.aq" => parse_ssamoswap_h_aq(p, ctx),
        b"ssamoswap.h.aqrl" => parse_ssamoswap_h_aqrl(p, ctx),
        b"ssamoswap.h.rl" => parse_ssamoswap_h_rl(p, ctx),
        b"ssamoswap.w" => parse_ssamoswap_w(p, ctx),
        b"ssamoswap.w.aq" => parse_ssamoswap_w_aq(p, ctx),
        b"ssamoswap.w.aqrl" => parse_ssamoswap_w_aqrl(p, ctx),
        b"ssamoswap.w.rl" => parse_ssamoswap_w_rl(p, ctx),
        b"sspopchk" => parse_sspopchk(p, ctx),
        b"sspush" => parse_sspush(p, ctx),
        b"ssrdp" => parse_ssrdp(p, ctx),
        b"sub" => parse_sub(p),
        b"subw" => parse_subw(p, ctx),
        b"sw" => parse_sw(p, ctx),
        b"unimp" => parse_unimp(ctx),
        b"unzip" => parse_unzip(p, ctx),
        b"vaadd.vv" => parse_vaadd_vv(p, ctx),
        b"vaadd.vx" => parse_vaadd_vx(p, ctx),
        b"vaaddu.vv" => parse_vaaddu_vv(p, ctx),
        b"vaaddu.vx" => parse_vaaddu_vx(p, ctx),
        b"vabd.vv" => parse_vabd_vv(p, ctx),
        b"vabd.vx" => parse_vabd_vx(p, ctx),
        b"vabdu.vv" => parse_vabdu_vv(p, ctx),
        b"vabdu.vx" => parse_vabdu_vx(p, ctx),
        b"vabs.v" => parse_vabs_v(p, ctx),
        b"vadc.vim" => parse_vadc_vim(p, ctx),
        b"vadc.vvm" => parse_vadc_vvm(p, ctx),
        b"vadc.vxm" => parse_vadc_vxm(p, ctx),
        b"vadd.vi" => parse_vadd_vi(p, ctx),
        b"vadd.vv" => parse_vadd_vv(p, ctx),
        b"vadd.vx" => parse_vadd_vx(p, ctx),
        b"vaesdf.vs" => parse_vaesdf_vs(p, ctx),
        b"vaesdf.vv" => parse_vaesdf_vv(p, ctx),
        b"vaesdm.vs" => parse_vaesdm_vs(p, ctx),
        b"vaesdm.vv" => parse_vaesdm_vv(p, ctx),
        b"vaesef.vs" => parse_vaesef_vs(p, ctx),
        b"vaesef.vv" => parse_vaesef_vv(p, ctx),
        b"vaesem.vs" => parse_vaesem_vs(p, ctx),
        b"vaesem.vv" => parse_vaesem_vv(p, ctx),
        b"vaeskf1.vi" => parse_vaeskf1_vi(p, ctx),
        b"vaeskf2.vi" => parse_vaeskf2_vi(p, ctx),
        b"vaesz.vs" => parse_vaesz_vs(p, ctx),
        b"vand.vi" => parse_vand_vi(p, ctx),
        b"vand.vv" => parse_vand_vv(p, ctx),
        b"vand.vx" => parse_vand_vx(p, ctx),
        b"vandn.vv" => parse_vandn_vv(p, ctx),
        b"vandn.vx" => parse_vandn_vx(p, ctx),
        b"vasub.vv" => parse_vasub_vv(p, ctx),
        b"vasub.vx" => parse_vasub_vx(p, ctx),
        b"vasubu.vv" => parse_vasubu_vv(p, ctx),
        b"vasubu.vx" => parse_vasubu_vx(p, ctx),
        b"vbrev.v" => parse_vbrev_v(p, ctx),
        b"vbrev8.v" => parse_vbrev8_v(p, ctx),
        b"vclmul.vv" => parse_vclmul_vv(p, ctx),
        b"vclmul.vx" => parse_vclmul_vx(p, ctx),
        b"vclmulh.vv" => parse_vclmulh_vv(p, ctx),
        b"vclmulh.vx" => parse_vclmulh_vx(p, ctx),
        b"vclz.v" => parse_vclz_v(p, ctx),
        b"vcompress.vm" => parse_vcompress_vm(p, ctx),
        b"vcpop.m" => parse_vcpop_m(p, ctx),
        b"vcpop.v" => parse_vcpop_v(p, ctx),
        b"vctz.v" => parse_vctz_v(p, ctx),
        b"vdiv.vv" => parse_vdiv_vv(p, ctx),
        b"vdiv.vx" => parse_vdiv_vx(p, ctx),
        b"vdivu.vv" => parse_vdivu_vv(p, ctx),
        b"vdivu.vx" => parse_vdivu_vx(p, ctx),
        b"vfabs.v" => parse_vfabs_v(p, ctx),
        b"vfadd.vf" => parse_vfadd_vf(p, ctx),
        b"vfadd.vv" => parse_vfadd_vv(p, ctx),
        b"vfclass.v" => parse_vfclass_v(p, ctx),
        b"vfcvt.f.x.v" => parse_vfcvt_f_x_v(p, ctx),
        b"vfcvt.f.xu.v" => parse_vfcvt_f_xu_v(p, ctx),
        b"vfcvt.rtz.x.f.v" => parse_vfcvt_rtz_x_f_v(p, ctx),
        b"vfcvt.rtz.xu.f.v" => parse_vfcvt_rtz_xu_f_v(p, ctx),
        b"vfcvt.x.f.v" => parse_vfcvt_x_f_v(p, ctx),
        b"vfcvt.xu.f.v" => parse_vfcvt_xu_f_v(p, ctx),
        b"vfdiv.vf" => parse_vfdiv_vf(p, ctx),
        b"vfdiv.vv" => parse_vfdiv_vv(p, ctx),
        b"vfirst.m" => parse_vfirst_m(p, ctx),
        b"vfmacc.vf" => parse_vfmacc_vf(p, ctx),
        b"vfmacc.vv" => parse_vfmacc_vv(p, ctx),
        b"vfmadd.vf" => parse_vfmadd_vf(p, ctx),
        b"vfmadd.vv" => parse_vfmadd_vv(p, ctx),
        b"vfmax.vf" => parse_vfmax_vf(p, ctx),
        b"vfmax.vv" => parse_vfmax_vv(p, ctx),
        b"vfmerge.vfm" => parse_vfmerge_vfm(p, ctx),
        b"vfmin.vf" => parse_vfmin_vf(p, ctx),
        b"vfmin.vv" => parse_vfmin_vv(p, ctx),
        b"vfmsac.vf" => parse_vfmsac_vf(p, ctx),
        b"vfmsac.vv" => parse_vfmsac_vv(p, ctx),
        b"vfmsub.vf" => parse_vfmsub_vf(p, ctx),
        b"vfmsub.vv" => parse_vfmsub_vv(p, ctx),
        b"vfmul.vf" => parse_vfmul_vf(p, ctx),
        b"vfmul.vv" => parse_vfmul_vv(p, ctx),
        b"vfmv.f.s" => parse_vfmv_f_s(p, ctx),
        b"vfmv.s.f" => parse_vfmv_s_f(p, ctx),
        b"vfmv.v.f" => parse_vfmv_v_f(p, ctx),
        b"vfncvt.f.f.w" => parse_vfncvt_f_f_w(p, ctx),
        b"vfncvt.f.x.w" => parse_vfncvt_f_x_w(p, ctx),
        b"vfncvt.f.xu.w" => parse_vfncvt_f_xu_w(p, ctx),
        b"vfncvt.rod.f.f.w" => parse_vfncvt_rod_f_f_w(p, ctx),
        b"vfncvt.rtz.x.f.w" => parse_vfncvt_rtz_x_f_w(p, ctx),
        b"vfncvt.rtz.xu.f.w" => parse_vfncvt_rtz_xu_f_w(p, ctx),
        b"vfncvt.x.f.w" => parse_vfncvt_x_f_w(p, ctx),
        b"vfncvt.xu.f.w" => parse_vfncvt_xu_f_w(p, ctx),
        b"vfncvtbf16.f.f.w" => parse_vfncvtbf16_f_f_w(p, ctx),
        b"vfneg.v" => parse_vfneg_v(p, ctx),
        b"vfnmacc.vf" => parse_vfnmacc_vf(p, ctx),
        b"vfnmacc.vv" => parse_vfnmacc_vv(p, ctx),
        b"vfnmadd.vf" => parse_vfnmadd_vf(p, ctx),
        b"vfnmadd.vv" => parse_vfnmadd_vv(p, ctx),
        b"vfnmsac.vf" => parse_vfnmsac_vf(p, ctx),
        b"vfnmsac.vv" => parse_vfnmsac_vv(p, ctx),
        b"vfnmsub.vf" => parse_vfnmsub_vf(p, ctx),
        b"vfnmsub.vv" => parse_vfnmsub_vv(p, ctx),
        b"vfrdiv.vf" => parse_vfrdiv_vf(p, ctx),
        b"vfrec7.v" => parse_vfrec7_v(p, ctx),
        b"vfredmax.vs" => parse_vfredmax_vs(p, ctx),
        b"vfredmin.vs" => parse_vfredmin_vs(p, ctx),
        b"vfredosum.vs" => parse_vfredosum_vs(p, ctx),
        b"vfredusum.vs" => parse_vfredusum_vs(p, ctx),
        b"vfrsqrt7.v" => parse_vfrsqrt7_v(p, ctx),
        b"vfrsub.vf" => parse_vfrsub_vf(p, ctx),
        b"vfsgnj.vf" => parse_vfsgnj_vf(p, ctx),
        b"vfsgnj.vv" => parse_vfsgnj_vv(p, ctx),
        b"vfsgnjn.vf" => parse_vfsgnjn_vf(p, ctx),
        b"vfsgnjn.vv" => parse_vfsgnjn_vv(p, ctx),
        b"vfsgnjx.vf" => parse_vfsgnjx_vf(p, ctx),
        b"vfsgnjx.vv" => parse_vfsgnjx_vv(p, ctx),
        b"vfslide1down.vf" => parse_vfslide1down_vf(p, ctx),
        b"vfslide1up.vf" => parse_vfslide1up_vf(p, ctx),
        b"vfsqrt.v" => parse_vfsqrt_v(p, ctx),
        b"vfsub.vf" => parse_vfsub_vf(p, ctx),
        b"vfsub.vv" => parse_vfsub_vv(p, ctx),
        b"vfwadd.vf" => parse_vfwadd_vf(p, ctx),
        b"vfwadd.vv" => parse_vfwadd_vv(p, ctx),
        b"vfwadd.wf" => parse_vfwadd_wf(p, ctx),
        b"vfwadd.wv" => parse_vfwadd_wv(p, ctx),
        b"vfwcvt.f.f.v" => parse_vfwcvt_f_f_v(p, ctx),
        b"vfwcvt.f.x.v" => parse_vfwcvt_f_x_v(p, ctx),
        b"vfwcvt.f.xu.v" => parse_vfwcvt_f_xu_v(p, ctx),
        b"vfwcvt.rtz.x.f.v" => parse_vfwcvt_rtz_x_f_v(p, ctx),
        b"vfwcvt.rtz.xu.f.v" => parse_vfwcvt_rtz_xu_f_v(p, ctx),
        b"vfwcvt.x.f.v" => parse_vfwcvt_x_f_v(p, ctx),
        b"vfwcvt.xu.f.v" => parse_vfwcvt_xu_f_v(p, ctx),
        b"vfwcvtbf16.f.f.v" => parse_vfwcvtbf16_f_f_v(p, ctx),
        b"vfwmacc.vf" => parse_vfwmacc_vf(p, ctx),
        b"vfwmacc.vv" => parse_vfwmacc_vv(p, ctx),
        b"vfwmaccbf16.vf" => parse_vfwmaccbf16_vf(p, ctx),
        b"vfwmaccbf16.vv" => parse_vfwmaccbf16_vv(p, ctx),
        b"vfwmsac.vf" => parse_vfwmsac_vf(p, ctx),
        b"vfwmsac.vv" => parse_vfwmsac_vv(p, ctx),
        b"vfwmul.vf" => parse_vfwmul_vf(p, ctx),
        b"vfwmul.vv" => parse_vfwmul_vv(p, ctx),
        b"vfwnmacc.vf" => parse_vfwnmacc_vf(p, ctx),
        b"vfwnmacc.vv" => parse_vfwnmacc_vv(p, ctx),
        b"vfwnmsac.vf" => parse_vfwnmsac_vf(p, ctx),
        b"vfwnmsac.vv" => parse_vfwnmsac_vv(p, ctx),
        b"vfwredosum.vs" => parse_vfwredosum_vs(p, ctx),
        b"vfwredusum.vs" => parse_vfwredusum_vs(p, ctx),
        b"vfwsub.vf" => parse_vfwsub_vf(p, ctx),
        b"vfwsub.vv" => parse_vfwsub_vv(p, ctx),
        b"vfwsub.wf" => parse_vfwsub_wf(p, ctx),
        b"vfwsub.wv" => parse_vfwsub_wv(p, ctx),
        b"vghsh.vv" => parse_vghsh_vv(p, ctx),
        b"vgmul.vv" => parse_vgmul_vv(p, ctx),
        b"vid.v" => parse_vid_v(p, ctx),
        b"viota.m" => parse_viota_m(p, ctx),
        b"vl1r.v" => parse_vl1r_v(p, ctx),
        b"vl1re16.v" => parse_vl1re16_v(p, ctx),
        b"vl1re32.v" => parse_vl1re32_v(p, ctx),
        b"vl1re64.v" => parse_vl1re64_v(p, ctx),
        b"vl1re8.v" => parse_vl1re8_v(p, ctx),
        b"vl2r.v" => parse_vl2r_v(p, ctx),
        b"vl2re16.v" => parse_vl2re16_v(p, ctx),
        b"vl2re32.v" => parse_vl2re32_v(p, ctx),
        b"vl2re64.v" => parse_vl2re64_v(p, ctx),
        b"vl2re8.v" => parse_vl2re8_v(p, ctx),
        b"vl4r.v" => parse_vl4r_v(p, ctx),
        b"vl4re16.v" => parse_vl4re16_v(p, ctx),
        b"vl4re32.v" => parse_vl4re32_v(p, ctx),
        b"vl4re64.v" => parse_vl4re64_v(p, ctx),
        b"vl4re8.v" => parse_vl4re8_v(p, ctx),
        b"vl8r.v" => parse_vl8r_v(p, ctx),
        b"vl8re16.v" => parse_vl8re16_v(p, ctx),
        b"vl8re32.v" => parse_vl8re32_v(p, ctx),
        b"vl8re64.v" => parse_vl8re64_v(p, ctx),
        b"vl8re8.v" => parse_vl8re8_v(p, ctx),
        b"vle16.v" => parse_vle16_v(p, ctx),
        b"vle16ff.v" => parse_vle16ff_v(p, ctx),
        b"vle32.v" => parse_vle32_v(p, ctx),
        b"vle32ff.v" => parse_vle32ff_v(p, ctx),
        b"vle64.v" => parse_vle64_v(p, ctx),
        b"vle64ff.v" => parse_vle64ff_v(p, ctx),
        b"vle8.v" => parse_vle8_v(p, ctx),
        b"vle8ff.v" => parse_vle8ff_v(p, ctx),
        b"vlm.v" => parse_vlm_v(p, ctx),
        b"vloxei16.v" => parse_vloxei16_v(p, ctx),
        b"vloxei32.v" => parse_vloxei32_v(p, ctx),
        b"vloxei64.v" => parse_vloxei64_v(p, ctx),
        b"vloxei8.v" => parse_vloxei8_v(p, ctx),
        b"vloxseg2ei16.v" => parse_vloxseg2ei16_v(p, ctx),
        b"vloxseg2ei32.v" => parse_vloxseg2ei32_v(p, ctx),
        b"vloxseg2ei64.v" => parse_vloxseg2ei64_v(p, ctx),
        b"vloxseg2ei8.v" => parse_vloxseg2ei8_v(p, ctx),
        b"vloxseg3ei16.v" => parse_vloxseg3ei16_v(p, ctx),
        b"vloxseg3ei32.v" => parse_vloxseg3ei32_v(p, ctx),
        b"vloxseg3ei64.v" => parse_vloxseg3ei64_v(p, ctx),
        b"vloxseg3ei8.v" => parse_vloxseg3ei8_v(p, ctx),
        b"vloxseg4ei16.v" => parse_vloxseg4ei16_v(p, ctx),
        b"vloxseg4ei32.v" => parse_vloxseg4ei32_v(p, ctx),
        b"vloxseg4ei64.v" => parse_vloxseg4ei64_v(p, ctx),
        b"vloxseg4ei8.v" => parse_vloxseg4ei8_v(p, ctx),
        b"vloxseg5ei16.v" => parse_vloxseg5ei16_v(p, ctx),
        b"vloxseg5ei32.v" => parse_vloxseg5ei32_v(p, ctx),
        b"vloxseg5ei64.v" => parse_vloxseg5ei64_v(p, ctx),
        b"vloxseg5ei8.v" => parse_vloxseg5ei8_v(p, ctx),
        b"vloxseg6ei16.v" => parse_vloxseg6ei16_v(p, ctx),
        b"vloxseg6ei32.v" => parse_vloxseg6ei32_v(p, ctx),
        b"vloxseg6ei64.v" => parse_vloxseg6ei64_v(p, ctx),
        b"vloxseg6ei8.v" => parse_vloxseg6ei8_v(p, ctx),
        b"vloxseg7ei16.v" => parse_vloxseg7ei16_v(p, ctx),
        b"vloxseg7ei32.v" => parse_vloxseg7ei32_v(p, ctx),
        b"vloxseg7ei64.v" => parse_vloxseg7ei64_v(p, ctx),
        b"vloxseg7ei8.v" => parse_vloxseg7ei8_v(p, ctx),
        b"vloxseg8ei16.v" => parse_vloxseg8ei16_v(p, ctx),
        b"vloxseg8ei32.v" => parse_vloxseg8ei32_v(p, ctx),
        b"vloxseg8ei64.v" => parse_vloxseg8ei64_v(p, ctx),
        b"vloxseg8ei8.v" => parse_vloxseg8ei8_v(p, ctx),
        b"vlse16.v" => parse_vlse16_v(p, ctx),
        b"vlse32.v" => parse_vlse32_v(p, ctx),
        b"vlse64.v" => parse_vlse64_v(p, ctx),
        b"vlse8.v" => parse_vlse8_v(p, ctx),
        b"vlseg2e16.v" => parse_vlseg2e16_v(p, ctx),
        b"vlseg2e16ff.v" => parse_vlseg2e16ff_v(p, ctx),
        b"vlseg2e32.v" => parse_vlseg2e32_v(p, ctx),
        b"vlseg2e32ff.v" => parse_vlseg2e32ff_v(p, ctx),
        b"vlseg2e64.v" => parse_vlseg2e64_v(p, ctx),
        b"vlseg2e64ff.v" => parse_vlseg2e64ff_v(p, ctx),
        b"vlseg2e8.v" => parse_vlseg2e8_v(p, ctx),
        b"vlseg2e8ff.v" => parse_vlseg2e8ff_v(p, ctx),
        b"vlseg3e16.v" => parse_vlseg3e16_v(p, ctx),
        b"vlseg3e16ff.v" => parse_vlseg3e16ff_v(p, ctx),
        b"vlseg3e32.v" => parse_vlseg3e32_v(p, ctx),
        b"vlseg3e32ff.v" => parse_vlseg3e32ff_v(p, ctx),
        b"vlseg3e64.v" => parse_vlseg3e64_v(p, ctx),
        b"vlseg3e64ff.v" => parse_vlseg3e64ff_v(p, ctx),
        b"vlseg3e8.v" => parse_vlseg3e8_v(p, ctx),
        b"vlseg3e8ff.v" => parse_vlseg3e8ff_v(p, ctx),
        b"vlseg4e16.v" => parse_vlseg4e16_v(p, ctx),
        b"vlseg4e16ff.v" => parse_vlseg4e16ff_v(p, ctx),
        b"vlseg4e32.v" => parse_vlseg4e32_v(p, ctx),
        b"vlseg4e32ff.v" => parse_vlseg4e32ff_v(p, ctx),
        b"vlseg4e64.v" => parse_vlseg4e64_v(p, ctx),
        b"vlseg4e64ff.v" => parse_vlseg4e64ff_v(p, ctx),
        b"vlseg4e8.v" => parse_vlseg4e8_v(p, ctx),
        b"vlseg4e8ff.v" => parse_vlseg4e8ff_v(p, ctx),
        b"vlseg5e16.v" => parse_vlseg5e16_v(p, ctx),
        b"vlseg5e16ff.v" => parse_vlseg5e16ff_v(p, ctx),
        b"vlseg5e32.v" => parse_vlseg5e32_v(p, ctx),
        b"vlseg5e32ff.v" => parse_vlseg5e32ff_v(p, ctx),
        b"vlseg5e64.v" => parse_vlseg5e64_v(p, ctx),
        b"vlseg5e64ff.v" => parse_vlseg5e64ff_v(p, ctx),
        b"vlseg5e8.v" => parse_vlseg5e8_v(p, ctx),
        b"vlseg5e8ff.v" => parse_vlseg5e8ff_v(p, ctx),
        b"vlseg6e16.v" => parse_vlseg6e16_v(p, ctx),
        b"vlseg6e16ff.v" => parse_vlseg6e16ff_v(p, ctx),
        b"vlseg6e32.v" => parse_vlseg6e32_v(p, ctx),
        b"vlseg6e32ff.v" => parse_vlseg6e32ff_v(p, ctx),
        b"vlseg6e64.v" => parse_vlseg6e64_v(p, ctx),
        b"vlseg6e64ff.v" => parse_vlseg6e64ff_v(p, ctx),
        b"vlseg6e8.v" => parse_vlseg6e8_v(p, ctx),
        b"vlseg6e8ff.v" => parse_vlseg6e8ff_v(p, ctx),
        b"vlseg7e16.v" => parse_vlseg7e16_v(p, ctx),
        b"vlseg7e16ff.v" => parse_vlseg7e16ff_v(p, ctx),
        b"vlseg7e32.v" => parse_vlseg7e32_v(p, ctx),
        b"vlseg7e32ff.v" => parse_vlseg7e32ff_v(p, ctx),
        b"vlseg7e64.v" => parse_vlseg7e64_v(p, ctx),
        b"vlseg7e64ff.v" => parse_vlseg7e64ff_v(p, ctx),
        b"vlseg7e8.v" => parse_vlseg7e8_v(p, ctx),
        b"vlseg7e8ff.v" => parse_vlseg7e8ff_v(p, ctx),
        b"vlseg8e16.v" => parse_vlseg8e16_v(p, ctx),
        b"vlseg8e16ff.v" => parse_vlseg8e16ff_v(p, ctx),
        b"vlseg8e32.v" => parse_vlseg8e32_v(p, ctx),
        b"vlseg8e32ff.v" => parse_vlseg8e32ff_v(p, ctx),
        b"vlseg8e64.v" => parse_vlseg8e64_v(p, ctx),
        b"vlseg8e64ff.v" => parse_vlseg8e64ff_v(p, ctx),
        b"vlseg8e8.v" => parse_vlseg8e8_v(p, ctx),
        b"vlseg8e8ff.v" => parse_vlseg8e8ff_v(p, ctx),
        b"vlsseg2e16.v" => parse_vlsseg2e16_v(p, ctx),
        b"vlsseg2e32.v" => parse_vlsseg2e32_v(p, ctx),
        b"vlsseg2e64.v" => parse_vlsseg2e64_v(p, ctx),
        b"vlsseg2e8.v" => parse_vlsseg2e8_v(p, ctx),
        b"vlsseg3e16.v" => parse_vlsseg3e16_v(p, ctx),
        b"vlsseg3e32.v" => parse_vlsseg3e32_v(p, ctx),
        b"vlsseg3e64.v" => parse_vlsseg3e64_v(p, ctx),
        b"vlsseg3e8.v" => parse_vlsseg3e8_v(p, ctx),
        b"vlsseg4e16.v" => parse_vlsseg4e16_v(p, ctx),
        b"vlsseg4e32.v" => parse_vlsseg4e32_v(p, ctx),
        b"vlsseg4e64.v" => parse_vlsseg4e64_v(p, ctx),
        b"vlsseg4e8.v" => parse_vlsseg4e8_v(p, ctx),
        b"vlsseg5e16.v" => parse_vlsseg5e16_v(p, ctx),
        b"vlsseg5e32.v" => parse_vlsseg5e32_v(p, ctx),
        b"vlsseg5e64.v" => parse_vlsseg5e64_v(p, ctx),
        b"vlsseg5e8.v" => parse_vlsseg5e8_v(p, ctx),
        b"vlsseg6e16.v" => parse_vlsseg6e16_v(p, ctx),
        b"vlsseg6e32.v" => parse_vlsseg6e32_v(p, ctx),
        b"vlsseg6e64.v" => parse_vlsseg6e64_v(p, ctx),
        b"vlsseg6e8.v" => parse_vlsseg6e8_v(p, ctx),
        b"vlsseg7e16.v" => parse_vlsseg7e16_v(p, ctx),
        b"vlsseg7e32.v" => parse_vlsseg7e32_v(p, ctx),
        b"vlsseg7e64.v" => parse_vlsseg7e64_v(p, ctx),
        b"vlsseg7e8.v" => parse_vlsseg7e8_v(p, ctx),
        b"vlsseg8e16.v" => parse_vlsseg8e16_v(p, ctx),
        b"vlsseg8e32.v" => parse_vlsseg8e32_v(p, ctx),
        b"vlsseg8e64.v" => parse_vlsseg8e64_v(p, ctx),
        b"vlsseg8e8.v" => parse_vlsseg8e8_v(p, ctx),
        b"vluxei16.v" => parse_vluxei16_v(p, ctx),
        b"vluxei32.v" => parse_vluxei32_v(p, ctx),
        b"vluxei64.v" => parse_vluxei64_v(p, ctx),
        b"vluxei8.v" => parse_vluxei8_v(p, ctx),
        b"vluxseg2ei16.v" => parse_vluxseg2ei16_v(p, ctx),
        b"vluxseg2ei32.v" => parse_vluxseg2ei32_v(p, ctx),
        b"vluxseg2ei64.v" => parse_vluxseg2ei64_v(p, ctx),
        b"vluxseg2ei8.v" => parse_vluxseg2ei8_v(p, ctx),
        b"vluxseg3ei16.v" => parse_vluxseg3ei16_v(p, ctx),
        b"vluxseg3ei32.v" => parse_vluxseg3ei32_v(p, ctx),
        b"vluxseg3ei64.v" => parse_vluxseg3ei64_v(p, ctx),
        b"vluxseg3ei8.v" => parse_vluxseg3ei8_v(p, ctx),
        b"vluxseg4ei16.v" => parse_vluxseg4ei16_v(p, ctx),
        b"vluxseg4ei32.v" => parse_vluxseg4ei32_v(p, ctx),
        b"vluxseg4ei64.v" => parse_vluxseg4ei64_v(p, ctx),
        b"vluxseg4ei8.v" => parse_vluxseg4ei8_v(p, ctx),
        b"vluxseg5ei16.v" => parse_vluxseg5ei16_v(p, ctx),
        b"vluxseg5ei32.v" => parse_vluxseg5ei32_v(p, ctx),
        b"vluxseg5ei64.v" => parse_vluxseg5ei64_v(p, ctx),
        b"vluxseg5ei8.v" => parse_vluxseg5ei8_v(p, ctx),
        b"vluxseg6ei16.v" => parse_vluxseg6ei16_v(p, ctx),
        b"vluxseg6ei32.v" => parse_vluxseg6ei32_v(p, ctx),
        b"vluxseg6ei64.v" => parse_vluxseg6ei64_v(p, ctx),
        b"vluxseg6ei8.v" => parse_vluxseg6ei8_v(p, ctx),
        b"vluxseg7ei16.v" => parse_vluxseg7ei16_v(p, ctx),
        b"vluxseg7ei32.v" => parse_vluxseg7ei32_v(p, ctx),
        b"vluxseg7ei64.v" => parse_vluxseg7ei64_v(p, ctx),
        b"vluxseg7ei8.v" => parse_vluxseg7ei8_v(p, ctx),
        b"vluxseg8ei16.v" => parse_vluxseg8ei16_v(p, ctx),
        b"vluxseg8ei32.v" => parse_vluxseg8ei32_v(p, ctx),
        b"vluxseg8ei64.v" => parse_vluxseg8ei64_v(p, ctx),
        b"vluxseg8ei8.v" => parse_vluxseg8ei8_v(p, ctx),
        b"vmacc.vv" => parse_vmacc_vv(p, ctx),
        b"vmacc.vx" => parse_vmacc_vx(p, ctx),
        b"vmadc.vi" => parse_vmadc_vi(p, ctx),
        b"vmadc.vim" => parse_vmadc_vim(p, ctx),
        b"vmadc.vv" => parse_vmadc_vv(p, ctx),
        b"vmadc.vvm" => parse_vmadc_vvm(p, ctx),
        b"vmadc.vx" => parse_vmadc_vx(p, ctx),
        b"vmadc.vxm" => parse_vmadc_vxm(p, ctx),
        b"vmadd.vv" => parse_vmadd_vv(p, ctx),
        b"vmadd.vx" => parse_vmadd_vx(p, ctx),
        b"vmand.mm" => parse_vmand_mm(p, ctx),
        b"vmandn.mm" => parse_vmandn_mm(p, ctx),
        b"vmax.vv" => parse_vmax_vv(p, ctx),
        b"vmax.vx" => parse_vmax_vx(p, ctx),
        b"vmaxu.vv" => parse_vmaxu_vv(p, ctx),
        b"vmaxu.vx" => parse_vmaxu_vx(p, ctx),
        b"vmclr.m" => parse_vmclr_m(p, ctx),
        b"vmerge.vim" => parse_vmerge_vim(p, ctx),
        b"vmerge.vvm" => parse_vmerge_vvm(p, ctx),
        b"vmerge.vxm" => parse_vmerge_vxm(p, ctx),
        b"vmfeq.vf" => parse_vmfeq_vf(p, ctx),
        b"vmfeq.vv" => parse_vmfeq_vv(p, ctx),
        b"vmfge.vf" => parse_vmfge_vf(p, ctx),
        b"vmfge.vv" => parse_vmfge_vv(p, ctx),
        b"vmfgt.vf" => parse_vmfgt_vf(p, ctx),
        b"vmfgt.vv" => parse_vmfgt_vv(p, ctx),
        b"vmfle.vf" => parse_vmfle_vf(p, ctx),
        b"vmfle.vv" => parse_vmfle_vv(p, ctx),
        b"vmflt.vf" => parse_vmflt_vf(p, ctx),
        b"vmflt.vv" => parse_vmflt_vv(p, ctx),
        b"vmfne.vf" => parse_vmfne_vf(p, ctx),
        b"vmfne.vv" => parse_vmfne_vv(p, ctx),
        b"vmin.vv" => parse_vmin_vv(p, ctx),
        b"vmin.vx" => parse_vmin_vx(p, ctx),
        b"vminu.vv" => parse_vminu_vv(p, ctx),
        b"vminu.vx" => parse_vminu_vx(p, ctx),
        b"vmmv.m" => parse_vmmv_m(p, ctx),
        b"vmnand.mm" => parse_vmnand_mm(p, ctx),
        b"vmnor.mm" => parse_vmnor_mm(p, ctx),
        b"vmnot.m" => parse_vmnot_m(p, ctx),
        b"vmor.mm" => parse_vmor_mm(p, ctx),
        b"vmorn.mm" => parse_vmorn_mm(p, ctx),
        b"vmsbc.vv" => parse_vmsbc_vv(p, ctx),
        b"vmsbc.vvm" => parse_vmsbc_vvm(p, ctx),
        b"vmsbc.vx" => parse_vmsbc_vx(p, ctx),
        b"vmsbc.vxm" => parse_vmsbc_vxm(p, ctx),
        b"vmsbf.m" => parse_vmsbf_m(p, ctx),
        b"vmseq.vi" => parse_vmseq_vi(p, ctx),
        b"vmseq.vv" => parse_vmseq_vv(p, ctx),
        b"vmseq.vx" => parse_vmseq_vx(p, ctx),
        b"vmset.m" => parse_vmset_m(p, ctx),
        b"vmsge.vi" => parse_vmsge_vi(p, ctx),
        b"vmsge.vv" => parse_vmsge_vv(p, ctx),
        b"vmsgeu.vi" => parse_vmsgeu_vi(p, ctx),
        b"vmsgeu.vv" => parse_vmsgeu_vv(p, ctx),
        b"vmsgt.vi" => parse_vmsgt_vi(p, ctx),
        b"vmsgt.vv" => parse_vmsgt_vv(p, ctx),
        b"vmsgt.vx" => parse_vmsgt_vx(p, ctx),
        b"vmsgtu.vi" => parse_vmsgtu_vi(p, ctx),
        b"vmsgtu.vv" => parse_vmsgtu_vv(p, ctx),
        b"vmsgtu.vx" => parse_vmsgtu_vx(p, ctx),
        b"vmsif.m" => parse_vmsif_m(p, ctx),
        b"vmsle.vi" => parse_vmsle_vi(p, ctx),
        b"vmsle.vv" => parse_vmsle_vv(p, ctx),
        b"vmsle.vx" => parse_vmsle_vx(p, ctx),
        b"vmsleu.vi" => parse_vmsleu_vi(p, ctx),
        b"vmsleu.vv" => parse_vmsleu_vv(p, ctx),
        b"vmsleu.vx" => parse_vmsleu_vx(p, ctx),
        b"vmslt.vi" => parse_vmslt_vi(p, ctx),
        b"vmslt.vv" => parse_vmslt_vv(p, ctx),
        b"vmslt.vx" => parse_vmslt_vx(p, ctx),
        b"vmsltu.vi" => parse_vmsltu_vi(p, ctx),
        b"vmsltu.vv" => parse_vmsltu_vv(p, ctx),
        b"vmsltu.vx" => parse_vmsltu_vx(p, ctx),
        b"vmsne.vi" => parse_vmsne_vi(p, ctx),
        b"vmsne.vv" => parse_vmsne_vv(p, ctx),
        b"vmsne.vx" => parse_vmsne_vx(p, ctx),
        b"vmsof.m" => parse_vmsof_m(p, ctx),
        b"vmul.vv" => parse_vmul_vv(p, ctx),
        b"vmul.vx" => parse_vmul_vx(p, ctx),
        b"vmulh.vv" => parse_vmulh_vv(p, ctx),
        b"vmulh.vx" => parse_vmulh_vx(p, ctx),
        b"vmulhsu.vv" => parse_vmulhsu_vv(p, ctx),
        b"vmulhsu.vx" => parse_vmulhsu_vx(p, ctx),
        b"vmulhu.vv" => parse_vmulhu_vv(p, ctx),
        b"vmulhu.vx" => parse_vmulhu_vx(p, ctx),
        b"vmv.s.x" => parse_vmv_s_x(p, ctx),
        b"vmv.v.i" => parse_vmv_v_i(p, ctx),
        b"vmv.v.v" => parse_vmv_v_v(p, ctx),
        b"vmv.v.x" => parse_vmv_v_x(p, ctx),
        b"vmv.x.s" => parse_vmv_x_s(p, ctx),
        b"vmv1r.v" => parse_vmv1r_v(p, ctx),
        b"vmv2r.v" => parse_vmv2r_v(p, ctx),
        b"vmv4r.v" => parse_vmv4r_v(p, ctx),
        b"vmv8r.v" => parse_vmv8r_v(p, ctx),
        b"vmxnor.mm" => parse_vmxnor_mm(p, ctx),
        b"vmxor.mm" => parse_vmxor_mm(p, ctx),
        b"vnclip.wi" => parse_vnclip_wi(p, ctx),
        b"vnclip.wv" => parse_vnclip_wv(p, ctx),
        b"vnclip.wx" => parse_vnclip_wx(p, ctx),
        b"vnclipu.wi" => parse_vnclipu_wi(p, ctx),
        b"vnclipu.wv" => parse_vnclipu_wv(p, ctx),
        b"vnclipu.wx" => parse_vnclipu_wx(p, ctx),
        b"vncvt.x.x.w" => parse_vncvt_x_x_w(p, ctx),
        b"vneg.v" => parse_vneg_v(p, ctx),
        b"vnmsac.vv" => parse_vnmsac_vv(p, ctx),
        b"vnmsac.vx" => parse_vnmsac_vx(p, ctx),
        b"vnmsub.vv" => parse_vnmsub_vv(p, ctx),
        b"vnmsub.vx" => parse_vnmsub_vx(p, ctx),
        b"vnot.v" => parse_vnot_v(p, ctx),
        b"vnsra.wi" => parse_vnsra_wi(p, ctx),
        b"vnsra.wv" => parse_vnsra_wv(p, ctx),
        b"vnsra.wx" => parse_vnsra_wx(p, ctx),
        b"vnsrl.wi" => parse_vnsrl_wi(p, ctx),
        b"vnsrl.wv" => parse_vnsrl_wv(p, ctx),
        b"vnsrl.wx" => parse_vnsrl_wx(p, ctx),
        b"vor.vi" => parse_vor_vi(p, ctx),
        b"vor.vv" => parse_vor_vv(p, ctx),
        b"vor.vx" => parse_vor_vx(p, ctx),
        b"vredand.vs" => parse_vredand_vs(p, ctx),
        b"vredmax.vs" => parse_vredmax_vs(p, ctx),
        b"vredmaxu.vs" => parse_vredmaxu_vs(p, ctx),
        b"vredmin.vs" => parse_vredmin_vs(p, ctx),
        b"vredminu.vs" => parse_vredminu_vs(p, ctx),
        b"vredor.vs" => parse_vredor_vs(p, ctx),
        b"vredsum.vs" => parse_vredsum_vs(p, ctx),
        b"vredxor.vs" => parse_vredxor_vs(p, ctx),
        b"vrem.vv" => parse_vrem_vv(p, ctx),
        b"vrem.vx" => parse_vrem_vx(p, ctx),
        b"vremu.vv" => parse_vremu_vv(p, ctx),
        b"vremu.vx" => parse_vremu_vx(p, ctx),
        b"vrev8.v" => parse_vrev8_v(p, ctx),
        b"vrgather.vi" => parse_vrgather_vi(p, ctx),
        b"vrgather.vv" => parse_vrgather_vv(p, ctx),
        b"vrgather.vx" => parse_vrgather_vx(p, ctx),
        b"vrgatherei16.vv" => parse_vrgatherei16_vv(p, ctx),
        b"vrol.vv" => parse_vrol_vv(p, ctx),
        b"vrol.vx" => parse_vrol_vx(p, ctx),
        b"vror.vi" => parse_vror_vi(p, ctx),
        b"vror.vv" => parse_vror_vv(p, ctx),
        b"vror.vx" => parse_vror_vx(p, ctx),
        b"vrsub.vi" => parse_vrsub_vi(p, ctx),
        b"vrsub.vx" => parse_vrsub_vx(p, ctx),
        b"vs1r.v" => parse_vs1r_v(p, ctx),
        b"vs2r.v" => parse_vs2r_v(p, ctx),
        b"vs4r.v" => parse_vs4r_v(p, ctx),
        b"vs8r.v" => parse_vs8r_v(p, ctx),
        b"vsadd.vi" => parse_vsadd_vi(p, ctx),
        b"vsadd.vv" => parse_vsadd_vv(p, ctx),
        b"vsadd.vx" => parse_vsadd_vx(p, ctx),
        b"vsaddu.vi" => parse_vsaddu_vi(p, ctx),
        b"vsaddu.vv" => parse_vsaddu_vv(p, ctx),
        b"vsaddu.vx" => parse_vsaddu_vx(p, ctx),
        b"vsbc.vvm" => parse_vsbc_vvm(p, ctx),
        b"vsbc.vxm" => parse_vsbc_vxm(p, ctx),
        b"vse16.v" => parse_vse16_v(p, ctx),
        b"vse32.v" => parse_vse32_v(p, ctx),
        b"vse64.v" => parse_vse64_v(p, ctx),
        b"vse8.v" => parse_vse8_v(p, ctx),
        b"vsetivli" => parse_vsetivli(p, ctx),
        b"vsetvl" => parse_vsetvl(p, ctx),
        b"vsetvli" => parse_vsetvli(p, ctx),
        b"vsext.vf2" => parse_vsext_vf2(p, ctx),
        b"vsext.vf4" => parse_vsext_vf4(p, ctx),
        b"vsext.vf8" => parse_vsext_vf8(p, ctx),
        b"vsha2ch.vv" => parse_vsha2ch_vv(p, ctx),
        b"vsha2cl.vv" => parse_vsha2cl_vv(p, ctx),
        b"vsha2ms.vv" => parse_vsha2ms_vv(p, ctx),
        b"vslide1down.vx" => parse_vslide1down_vx(p, ctx),
        b"vslide1up.vx" => parse_vslide1up_vx(p, ctx),
        b"vslidedown.vi" => parse_vslidedown_vi(p, ctx),
        b"vslidedown.vx" => parse_vslidedown_vx(p, ctx),
        b"vslideup.vi" => parse_vslideup_vi(p, ctx),
        b"vslideup.vx" => parse_vslideup_vx(p, ctx),
        b"vsll.vi" => parse_vsll_vi(p, ctx),
        b"vsll.vv" => parse_vsll_vv(p, ctx),
        b"vsll.vx" => parse_vsll_vx(p, ctx),
        b"vsm.v" => parse_vsm_v(p, ctx),
        b"vsm3c.vi" => parse_vsm3c_vi(p, ctx),
        b"vsm3me.vv" => parse_vsm3me_vv(p, ctx),
        b"vsm4k.vi" => parse_vsm4k_vi(p, ctx),
        b"vsm4r.vs" => parse_vsm4r_vs(p, ctx),
        b"vsm4r.vv" => parse_vsm4r_vv(p, ctx),
        b"vsmul.vv" => parse_vsmul_vv(p, ctx),
        b"vsmul.vx" => parse_vsmul_vx(p, ctx),
        b"vsoxei16.v" => parse_vsoxei16_v(p, ctx),
        b"vsoxei32.v" => parse_vsoxei32_v(p, ctx),
        b"vsoxei64.v" => parse_vsoxei64_v(p, ctx),
        b"vsoxei8.v" => parse_vsoxei8_v(p, ctx),
        b"vsoxseg2ei16.v" => parse_vsoxseg2ei16_v(p, ctx),
        b"vsoxseg2ei32.v" => parse_vsoxseg2ei32_v(p, ctx),
        b"vsoxseg2ei64.v" => parse_vsoxseg2ei64_v(p, ctx),
        b"vsoxseg2ei8.v" => parse_vsoxseg2ei8_v(p, ctx),
        b"vsoxseg3ei16.v" => parse_vsoxseg3ei16_v(p, ctx),
        b"vsoxseg3ei32.v" => parse_vsoxseg3ei32_v(p, ctx),
        b"vsoxseg3ei64.v" => parse_vsoxseg3ei64_v(p, ctx),
        b"vsoxseg3ei8.v" => parse_vsoxseg3ei8_v(p, ctx),
        b"vsoxseg4ei16.v" => parse_vsoxseg4ei16_v(p, ctx),
        b"vsoxseg4ei32.v" => parse_vsoxseg4ei32_v(p, ctx),
        b"vsoxseg4ei64.v" => parse_vsoxseg4ei64_v(p, ctx),
        b"vsoxseg4ei8.v" => parse_vsoxseg4ei8_v(p, ctx),
        b"vsoxseg5ei16.v" => parse_vsoxseg5ei16_v(p, ctx),
        b"vsoxseg5ei32.v" => parse_vsoxseg5ei32_v(p, ctx),
        b"vsoxseg5ei64.v" => parse_vsoxseg5ei64_v(p, ctx),
        b"vsoxseg5ei8.v" => parse_vsoxseg5ei8_v(p, ctx),
        b"vsoxseg6ei16.v" => parse_vsoxseg6ei16_v(p, ctx),
        b"vsoxseg6ei32.v" => parse_vsoxseg6ei32_v(p, ctx),
        b"vsoxseg6ei64.v" => parse_vsoxseg6ei64_v(p, ctx),
        b"vsoxseg6ei8.v" => parse_vsoxseg6ei8_v(p, ctx),
        b"vsoxseg7ei16.v" => parse_vsoxseg7ei16_v(p, ctx),
        b"vsoxseg7ei32.v" => parse_vsoxseg7ei32_v(p, ctx),
        b"vsoxseg7ei64.v" => parse_vsoxseg7ei64_v(p, ctx),
        b"vsoxseg7ei8.v" => parse_vsoxseg7ei8_v(p, ctx),
        b"vsoxseg8ei16.v" => parse_vsoxseg8ei16_v(p, ctx),
        b"vsoxseg8ei32.v" => parse_vsoxseg8ei32_v(p, ctx),
        b"vsoxseg8ei64.v" => parse_vsoxseg8ei64_v(p, ctx),
        b"vsoxseg8ei8.v" => parse_vsoxseg8ei8_v(p, ctx),
        b"vsra.vi" => parse_vsra_vi(p, ctx),
        b"vsra.vv" => parse_vsra_vv(p, ctx),
        b"vsra.vx" => parse_vsra_vx(p, ctx),
        b"vsrl.vi" => parse_vsrl_vi(p, ctx),
        b"vsrl.vv" => parse_vsrl_vv(p, ctx),
        b"vsrl.vx" => parse_vsrl_vx(p, ctx),
        b"vsse16.v" => parse_vsse16_v(p, ctx),
        b"vsse32.v" => parse_vsse32_v(p, ctx),
        b"vsse64.v" => parse_vsse64_v(p, ctx),
        b"vsse8.v" => parse_vsse8_v(p, ctx),
        b"vsseg2e16.v" => parse_vsseg2e16_v(p, ctx),
        b"vsseg2e32.v" => parse_vsseg2e32_v(p, ctx),
        b"vsseg2e64.v" => parse_vsseg2e64_v(p, ctx),
        b"vsseg2e8.v" => parse_vsseg2e8_v(p, ctx),
        b"vsseg3e16.v" => parse_vsseg3e16_v(p, ctx),
        b"vsseg3e32.v" => parse_vsseg3e32_v(p, ctx),
        b"vsseg3e64.v" => parse_vsseg3e64_v(p, ctx),
        b"vsseg3e8.v" => parse_vsseg3e8_v(p, ctx),
        b"vsseg4e16.v" => parse_vsseg4e16_v(p, ctx),
        b"vsseg4e32.v" => parse_vsseg4e32_v(p, ctx),
        b"vsseg4e64.v" => parse_vsseg4e64_v(p, ctx),
        b"vsseg4e8.v" => parse_vsseg4e8_v(p, ctx),
        b"vsseg5e16.v" => parse_vsseg5e16_v(p, ctx),
        b"vsseg5e32.v" => parse_vsseg5e32_v(p, ctx),
        b"vsseg5e64.v" => parse_vsseg5e64_v(p, ctx),
        b"vsseg5e8.v" => parse_vsseg5e8_v(p, ctx),
        b"vsseg6e16.v" => parse_vsseg6e16_v(p, ctx),
        b"vsseg6e32.v" => parse_vsseg6e32_v(p, ctx),
        b"vsseg6e64.v" => parse_vsseg6e64_v(p, ctx),
        b"vsseg6e8.v" => parse_vsseg6e8_v(p, ctx),
        b"vsseg7e16.v" => parse_vsseg7e16_v(p, ctx),
        b"vsseg7e32.v" => parse_vsseg7e32_v(p, ctx),
        b"vsseg7e64.v" => parse_vsseg7e64_v(p, ctx),
        b"vsseg7e8.v" => parse_vsseg7e8_v(p, ctx),
        b"vsseg8e16.v" => parse_vsseg8e16_v(p, ctx),
        b"vsseg8e32.v" => parse_vsseg8e32_v(p, ctx),
        b"vsseg8e64.v" => parse_vsseg8e64_v(p, ctx),
        b"vsseg8e8.v" => parse_vsseg8e8_v(p, ctx),
        b"vssra.vi" => parse_vssra_vi(p, ctx),
        b"vssra.vv" => parse_vssra_vv(p, ctx),
        b"vssra.vx" => parse_vssra_vx(p, ctx),
        b"vssrl.vi" => parse_vssrl_vi(p, ctx),
        b"vssrl.vv" => parse_vssrl_vv(p, ctx),
        b"vssrl.vx" => parse_vssrl_vx(p, ctx),
        b"vssseg2e16.v" => parse_vssseg2e16_v(p, ctx),
        b"vssseg2e32.v" => parse_vssseg2e32_v(p, ctx),
        b"vssseg2e64.v" => parse_vssseg2e64_v(p, ctx),
        b"vssseg2e8.v" => parse_vssseg2e8_v(p, ctx),
        b"vssseg3e16.v" => parse_vssseg3e16_v(p, ctx),
        b"vssseg3e32.v" => parse_vssseg3e32_v(p, ctx),
        b"vssseg3e64.v" => parse_vssseg3e64_v(p, ctx),
        b"vssseg3e8.v" => parse_vssseg3e8_v(p, ctx),
        b"vssseg4e16.v" => parse_vssseg4e16_v(p, ctx),
        b"vssseg4e32.v" => parse_vssseg4e32_v(p, ctx),
        b"vssseg4e64.v" => parse_vssseg4e64_v(p, ctx),
        b"vssseg4e8.v" => parse_vssseg4e8_v(p, ctx),
        b"vssseg5e16.v" => parse_vssseg5e16_v(p, ctx),
        b"vssseg5e32.v" => parse_vssseg5e32_v(p, ctx),
        b"vssseg5e64.v" => parse_vssseg5e64_v(p, ctx),
        b"vssseg5e8.v" => parse_vssseg5e8_v(p, ctx),
        b"vssseg6e16.v" => parse_vssseg6e16_v(p, ctx),
        b"vssseg6e32.v" => parse_vssseg6e32_v(p, ctx),
        b"vssseg6e64.v" => parse_vssseg6e64_v(p, ctx),
        b"vssseg6e8.v" => parse_vssseg6e8_v(p, ctx),
        b"vssseg7e16.v" => parse_vssseg7e16_v(p, ctx),
        b"vssseg7e32.v" => parse_vssseg7e32_v(p, ctx),
        b"vssseg7e64.v" => parse_vssseg7e64_v(p, ctx),
        b"vssseg7e8.v" => parse_vssseg7e8_v(p, ctx),
        b"vssseg8e16.v" => parse_vssseg8e16_v(p, ctx),
        b"vssseg8e32.v" => parse_vssseg8e32_v(p, ctx),
        b"vssseg8e64.v" => parse_vssseg8e64_v(p, ctx),
        b"vssseg8e8.v" => parse_vssseg8e8_v(p, ctx),
        b"vssub.vv" => parse_vssub_vv(p, ctx),
        b"vssub.vx" => parse_vssub_vx(p, ctx),
        b"vssubu.vv" => parse_vssubu_vv(p, ctx),
        b"vssubu.vx" => parse_vssubu_vx(p, ctx),
        b"vsub.vv" => parse_vsub_vv(p, ctx),
        b"vsub.vx" => parse_vsub_vx(p, ctx),
        b"vsuxei16.v" => parse_vsuxei16_v(p, ctx),
        b"vsuxei32.v" => parse_vsuxei32_v(p, ctx),
        b"vsuxei64.v" => parse_vsuxei64_v(p, ctx),
        b"vsuxei8.v" => parse_vsuxei8_v(p, ctx),
        b"vsuxseg2ei16.v" => parse_vsuxseg2ei16_v(p, ctx),
        b"vsuxseg2ei32.v" => parse_vsuxseg2ei32_v(p, ctx),
        b"vsuxseg2ei64.v" => parse_vsuxseg2ei64_v(p, ctx),
        b"vsuxseg2ei8.v" => parse_vsuxseg2ei8_v(p, ctx),
        b"vsuxseg3ei16.v" => parse_vsuxseg3ei16_v(p, ctx),
        b"vsuxseg3ei32.v" => parse_vsuxseg3ei32_v(p, ctx),
        b"vsuxseg3ei64.v" => parse_vsuxseg3ei64_v(p, ctx),
        b"vsuxseg3ei8.v" => parse_vsuxseg3ei8_v(p, ctx),
        b"vsuxseg4ei16.v" => parse_vsuxseg4ei16_v(p, ctx),
        b"vsuxseg4ei32.v" => parse_vsuxseg4ei32_v(p, ctx),
        b"vsuxseg4ei64.v" => parse_vsuxseg4ei64_v(p, ctx),
        b"vsuxseg4ei8.v" => parse_vsuxseg4ei8_v(p, ctx),
        b"vsuxseg5ei16.v" => parse_vsuxseg5ei16_v(p, ctx),
        b"vsuxseg5ei32.v" => parse_vsuxseg5ei32_v(p, ctx),
        b"vsuxseg5ei64.v" => parse_vsuxseg5ei64_v(p, ctx),
        b"vsuxseg5ei8.v" => parse_vsuxseg5ei8_v(p, ctx),
        b"vsuxseg6ei16.v" => parse_vsuxseg6ei16_v(p, ctx),
        b"vsuxseg6ei32.v" => parse_vsuxseg6ei32_v(p, ctx),
        b"vsuxseg6ei64.v" => parse_vsuxseg6ei64_v(p, ctx),
        b"vsuxseg6ei8.v" => parse_vsuxseg6ei8_v(p, ctx),
        b"vsuxseg7ei16.v" => parse_vsuxseg7ei16_v(p, ctx),
        b"vsuxseg7ei32.v" => parse_vsuxseg7ei32_v(p, ctx),
        b"vsuxseg7ei64.v" => parse_vsuxseg7ei64_v(p, ctx),
        b"vsuxseg7ei8.v" => parse_vsuxseg7ei8_v(p, ctx),
        b"vsuxseg8ei16.v" => parse_vsuxseg8ei16_v(p, ctx),
        b"vsuxseg8ei32.v" => parse_vsuxseg8ei32_v(p, ctx),
        b"vsuxseg8ei64.v" => parse_vsuxseg8ei64_v(p, ctx),
        b"vsuxseg8ei8.v" => parse_vsuxseg8ei8_v(p, ctx),
        b"vwabda.vv" => parse_vwabda_vv(p, ctx),
        b"vwabda.vx" => parse_vwabda_vx(p, ctx),
        b"vwabdau.vv" => parse_vwabdau_vv(p, ctx),
        b"vwabdau.vx" => parse_vwabdau_vx(p, ctx),
        b"vwadd.vv" => parse_vwadd_vv(p, ctx),
        b"vwadd.vx" => parse_vwadd_vx(p, ctx),
        b"vwadd.wv" => parse_vwadd_wv(p, ctx),
        b"vwadd.wx" => parse_vwadd_wx(p, ctx),
        b"vwaddu.vv" => parse_vwaddu_vv(p, ctx),
        b"vwaddu.vx" => parse_vwaddu_vx(p, ctx),
        b"vwaddu.wv" => parse_vwaddu_wv(p, ctx),
        b"vwaddu.wx" => parse_vwaddu_wx(p, ctx),
        b"vwcvt.x.x.v" => parse_vwcvt_x_x_v(p, ctx),
        b"vwcvtu.x.x.v" => parse_vwcvtu_x_x_v(p, ctx),
        b"vwmacc.vv" => parse_vwmacc_vv(p, ctx),
        b"vwmacc.vx" => parse_vwmacc_vx(p, ctx),
        b"vwmaccsu.vv" => parse_vwmaccsu_vv(p, ctx),
        b"vwmaccsu.vx" => parse_vwmaccsu_vx(p, ctx),
        b"vwmaccu.vv" => parse_vwmaccu_vv(p, ctx),
        b"vwmaccu.vx" => parse_vwmaccu_vx(p, ctx),
        b"vwmaccus.vx" => parse_vwmaccus_vx(p, ctx),
        b"vwmul.vv" => parse_vwmul_vv(p, ctx),
        b"vwmul.vx" => parse_vwmul_vx(p, ctx),
        b"vwmulsu.vv" => parse_vwmulsu_vv(p, ctx),
        b"vwmulsu.vx" => parse_vwmulsu_vx(p, ctx),
        b"vwmulu.vv" => parse_vwmulu_vv(p, ctx),
        b"vwmulu.vx" => parse_vwmulu_vx(p, ctx),
        b"vwredsum.vs" => parse_vwredsum_vs(p, ctx),
        b"vwredsumu.vs" => parse_vwredsumu_vs(p, ctx),
        b"vwsll.vi" => parse_vwsll_vi(p, ctx),
        b"vwsll.vv" => parse_vwsll_vv(p, ctx),
        b"vwsll.vx" => parse_vwsll_vx(p, ctx),
        b"vwsub.vv" => parse_vwsub_vv(p, ctx),
        b"vwsub.vx" => parse_vwsub_vx(p, ctx),
        b"vwsub.wv" => parse_vwsub_wv(p, ctx),
        b"vwsub.wx" => parse_vwsub_wx(p, ctx),
        b"vwsubu.vv" => parse_vwsubu_vv(p, ctx),
        b"vwsubu.vx" => parse_vwsubu_vx(p, ctx),
        b"vwsubu.wv" => parse_vwsubu_wv(p, ctx),
        b"vwsubu.wx" => parse_vwsubu_wx(p, ctx),
        b"vxor.vi" => parse_vxor_vi(p, ctx),
        b"vxor.vv" => parse_vxor_vv(p, ctx),
        b"vxor.vx" => parse_vxor_vx(p, ctx),
        b"vzext.vf2" => parse_vzext_vf2(p, ctx),
        b"vzext.vf4" => parse_vzext_vf4(p, ctx),
        b"vzext.vf8" => parse_vzext_vf8(p, ctx),
        b"wfi" => parse_wfi(),
        b"wrs.nto" => parse_wrs_nto(ctx),
        b"wrs.sto" => parse_wrs_sto(ctx),
        b"xnor" => parse_xnor(p, ctx),
        b"xor" => parse_xor(p),
        b"xori" => parse_xori(p),
        b"xperm4" => parse_xperm4(p, ctx),
        b"xperm8" => parse_xperm8(p, ctx),
        b"zext.b" => parse_zext_b(p),
        b"zext.h" => parse_zext_h(p, ctx),
        b"zext.w" => parse_zext_w(p, ctx),
        b"zip" => parse_zip(p, ctx),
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
const cycle: csreg = csreg::new(0xc00);
#[allow(non_upper_case_globals)]
const cycleh: csreg = csreg::new(0xc80);
#[allow(non_upper_case_globals)]
const fcsr: csreg = csreg::new(0x3);
#[allow(non_upper_case_globals)]
const fflags: csreg = csreg::new(0x1);
#[allow(non_upper_case_globals)]
const frm: csreg = csreg::new(0x2);
#[allow(non_upper_case_globals)]
const instret: csreg = csreg::new(0xc02);
#[allow(non_upper_case_globals)]
const instreth: csreg = csreg::new(0xc82);
#[allow(non_upper_case_globals)]
const time: csreg = csreg::new(0xc01);
#[allow(non_upper_case_globals)]
const timeh: csreg = csreg::new(0xc81);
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Signedness {
    Signed,
    Unsigned,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum VectorHalf {
    High,
    Low,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum amoop {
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum biop {
    BEQI,
    BNEI,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum biop_zbs {
    BCLRI,
    BEXTI,
    BINVI,
    BSETI,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum bop {
    BEQ,
    BNE,
    BLT,
    BGE,
    BLTU,
    BGEU,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum brop_zbb {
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum brop_zbkb {
    PACK,
    PACKH,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum brop_zbs {
    BCLR,
    BEXT,
    BINV,
    BSET,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum bropw_zbb {
    ROLW,
    RORW,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum cbop_zicbom {
    CBO_CLEAN,
    CBO_FLUSH,
    CBO_INVAL,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum cbop_zicbop {
    PREFETCH_I,
    PREFETCH_R,
    PREFETCH_W,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum csrop {
    CSRRW,
    CSRRS,
    CSRRC,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum extop_zbb {
    SEXTB,
    SEXTH,
    ZEXTH,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_bin_f_op_D {
    FSGNJ_D,
    FSGNJN_D,
    FSGNJX_D,
    FMIN_D,
    FMAX_D,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_bin_f_op_H {
    FSGNJ_H,
    FSGNJN_H,
    FSGNJX_H,
    FMIN_H,
    FMAX_H,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_bin_op_f_S {
    FSGNJ_S,
    FSGNJN_S,
    FSGNJX_S,
    FMIN_S,
    FMAX_S,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_bin_op_x_S {
    FEQ_S,
    FLT_S,
    FLE_S,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_bin_rm_op_D {
    FADD_D,
    FSUB_D,
    FMUL_D,
    FDIV_D,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_bin_rm_op_H {
    FADD_H,
    FSUB_H,
    FMUL_H,
    FDIV_H,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_bin_rm_op_S {
    FADD_S,
    FSUB_S,
    FMUL_S,
    FDIV_S,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_bin_x_op_D {
    FEQ_D,
    FLT_D,
    FLE_D,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_bin_x_op_H {
    FEQ_H,
    FLT_H,
    FLE_H,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_madd_op_D {
    FMADD_D,
    FMSUB_D,
    FNMSUB_D,
    FNMADD_D,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_madd_op_H {
    FMADD_H,
    FMSUB_H,
    FNMSUB_H,
    FNMADD_H,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_madd_op_S {
    FMADD_S,
    FMSUB_S,
    FNMSUB_S,
    FNMADD_S,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_un_f_op_D {
    FMV_D_X,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_un_f_op_H {
    FMV_H_X,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_un_op_f_S {
    FMV_W_X,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_un_op_x_S {
    FCLASS_S,
    FMV_X_W,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_un_rm_ff_op_D {
    FSQRT_D,
    FCVT_S_D,
    FCVT_D_S,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_un_rm_ff_op_H {
    FSQRT_H,
    FCVT_H_S,
    FCVT_H_D,
    FCVT_S_H,
    FCVT_D_H,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_un_rm_ff_op_S {
    FSQRT_S,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_un_rm_fx_op_D {
    FCVT_W_D,
    FCVT_WU_D,
    FCVT_L_D,
    FCVT_LU_D,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_un_rm_fx_op_H {
    FCVT_W_H,
    FCVT_WU_H,
    FCVT_L_H,
    FCVT_LU_H,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_un_rm_fx_op_S {
    FCVT_W_S,
    FCVT_WU_S,
    FCVT_L_S,
    FCVT_LU_S,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_un_rm_xf_op_D {
    FCVT_D_W,
    FCVT_D_WU,
    FCVT_D_L,
    FCVT_D_LU,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_un_rm_xf_op_H {
    FCVT_H_W,
    FCVT_H_WU,
    FCVT_H_L,
    FCVT_H_LU,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_un_rm_xf_op_S {
    FCVT_S_W,
    FCVT_S_WU,
    FCVT_S_L,
    FCVT_S_LU,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_un_x_op_D {
    FCLASS_D,
    FMV_X_D,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum f_un_x_op_H {
    FCLASS_H,
    FMV_X_H,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum fvffunct6 {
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum fvfmafunct6 {
    VF_VMADD,
    VF_VNMADD,
    VF_VMSUB,
    VF_VNMSUB,
    VF_VMACC,
    VF_VNMACC,
    VF_VMSAC,
    VF_VNMSAC,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum fvfmfunct6 {
    VFM_VMFEQ,
    VFM_VMFLE,
    VFM_VMFLT,
    VFM_VMFNE,
    VFM_VMFGT,
    VFM_VMFGE,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum fvvfunct6 {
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum fvvmafunct6 {
    FVV_VMADD,
    FVV_VNMADD,
    FVV_VMSUB,
    FVV_VNMSUB,
    FVV_VMACC,
    FVV_VNMACC,
    FVV_VMSAC,
    FVV_VNMSAC,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum fvvmfunct6 {
    FVVM_VMFEQ,
    FVVM_VMFLE,
    FVVM_VMFLT,
    FVVM_VMFNE,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum fwffunct6 {
    FWF_VADD,
    FWF_VSUB,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum fwvffunct6 {
    FWVF_VADD,
    FWVF_VSUB,
    FWVF_VMUL,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum fwvfmafunct6 {
    FWVF_VMACC,
    FWVF_VNMACC,
    FWVF_VMSAC,
    FWVF_VNMSAC,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum fwvfunct6 {
    FWV_VADD,
    FWV_VSUB,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum fwvvfunct6 {
    FWVV_VADD,
    FWVV_VSUB,
    FWVV_VMUL,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum fwvvmafunct6 {
    FWVV_VMACC,
    FWVV_VNMACC,
    FWVV_VMSAC,
    FWVV_VNMSAC,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum hlvop {
    HLV,
    HLVX,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum indexed_mop {
    INDEXED_UNORDERED,
    INDEXED_ORDERED,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum iop {
    ADDI,
    SLTI,
    SLTIU,
    XORI,
    ORI,
    ANDI,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum mmfunct6 {
    MM_VMAND,
    MM_VMNAND,
    MM_VMANDN,
    MM_VMXOR,
    MM_VMOR,
    MM_VMNOR,
    MM_VMORN,
    MM_VMXNOR,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum mvvfunct6 {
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum mvvmafunct6 {
    MVV_VMACC,
    MVV_VNMSAC,
    MVV_VMADD,
    MVV_VNMSUB,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum mvxfunct6 {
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum mvxmafunct6 {
    MVX_VMACC,
    MVX_VNMSAC,
    MVX_VMADD,
    MVX_VNMSUB,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum nifunct6 {
    NI_VNCLIPU,
    NI_VNCLIP,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum nisfunct6 {
    NIS_VNSRL,
    NIS_VNSRA,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum ntl_type {
    NTL_P1,
    NTL_PALL,
    NTL_S1,
    NTL_ALL,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum nvfunct6 {
    NV_VNCLIPU,
    NV_VNCLIP,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum nvsfunct6 {
    NVS_VNSRL,
    NVS_VNSRA,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum nxfunct6 {
    NX_VNCLIPU,
    NX_VNCLIP,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum nxsfunct6 {
    NXS_VNSRL,
    NXS_VNSRA,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum rfvvfunct6 {
    FVV_VFREDOSUM,
    FVV_VFREDUSUM,
    FVV_VFREDMAX,
    FVV_VFREDMIN,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum rfwvvfunct6 {
    FVV_VFWREDOSUM,
    FVV_VFWREDUSUM,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum rivvfunct6 {
    IVV_VWREDSUMU,
    IVV_VWREDSUM,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum rmvvfunct6 {
    MVV_VREDSUM,
    MVV_VREDAND,
    MVV_VREDOR,
    MVV_VREDXOR,
    MVV_VREDMINU,
    MVV_VREDMIN,
    MVV_VREDMAXU,
    MVV_VREDMAX,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum rop {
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum ropw {
    ADDW,
    SUBW,
    SLLW,
    SRLW,
    SRAW,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum rounding_mode {
    RM_RNE,
    RM_RTZ,
    RM_RDN,
    RM_RUP,
    RM_RMM,
    RM_DYN,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum sop {
    SLLI,
    SRLI,
    SRAI,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum sopw {
    SLLIW,
    SRLIW,
    SRAIW,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum uop {
    LUI,
    AUIPC,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vextfunct6 {
    VEXT2_ZVF2,
    VEXT2_SVF2,
    VEXT4_ZVF4,
    VEXT4_SVF4,
    VEXT8_ZVF8,
    VEXT8_SVF8,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vfnunary0 {
    FNV_CVT_XU_F,
    FNV_CVT_X_F,
    FNV_CVT_F_XU,
    FNV_CVT_F_X,
    FNV_CVT_F_F,
    FNV_CVT_ROD_F_F,
    FNV_CVT_RTZ_XU_F,
    FNV_CVT_RTZ_X_F,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vfunary0 {
    FV_CVT_XU_F,
    FV_CVT_X_F,
    FV_CVT_F_XU,
    FV_CVT_F_X,
    FV_CVT_RTZ_XU_F,
    FV_CVT_RTZ_X_F,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vfunary1 {
    FVV_VSQRT,
    FVV_VRSQRT7,
    FVV_VREC7,
    FVV_VCLASS,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vfwunary0 {
    FWV_CVT_XU_F,
    FWV_CVT_X_F,
    FWV_CVT_F_XU,
    FWV_CVT_F_X,
    FWV_CVT_F_F,
    FWV_CVT_RTZ_XU_F,
    FWV_CVT_RTZ_X_F,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vicmpfunct6 {
    VICMP_VMSEQ,
    VICMP_VMSNE,
    VICMP_VMSLEU,
    VICMP_VMSLE,
    VICMP_VMSGTU,
    VICMP_VMSGT,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vifunct6 {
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vimcfunct6 {
    VIMC_VMADC,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vimfunct6 {
    VIM_VMADC,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vimsfunct6 {
    VIMS_VADC,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum visgfunct6 {
    VI_VSLIDEUP,
    VI_VSLIDEDOWN,
    VI_VRGATHER,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vlewidth {
    VLE8,
    VLE16,
    VLE32,
    VLE64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vmlsop {
    VLM,
    VSM,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vvcmpfunct6 {
    VVCMP_VMSEQ,
    VVCMP_VMSNE,
    VVCMP_VMSLTU,
    VVCMP_VMSLT,
    VVCMP_VMSLEU,
    VVCMP_VMSLE,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vvfunct6 {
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vvmcfunct6 {
    VVMC_VMADC,
    VVMC_VMSBC,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vvmfunct6 {
    VVM_VMADC,
    VVM_VMSBC,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vvmsfunct6 {
    VVMS_VADC,
    VVMS_VSBC,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vxcmpfunct6 {
    VXCMP_VMSEQ,
    VXCMP_VMSNE,
    VXCMP_VMSLTU,
    VXCMP_VMSLT,
    VXCMP_VMSLEU,
    VXCMP_VMSLE,
    VXCMP_VMSGTU,
    VXCMP_VMSGT,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vxfunct6 {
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vxmcfunct6 {
    VXMC_VMADC,
    VXMC_VMSBC,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vxmfunct6 {
    VXM_VMADC,
    VXM_VMSBC,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vxmsfunct6 {
    VXMS_VADC,
    VXMS_VSBC,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum vxsgfunct6 {
    VX_VSLIDEUP,
    VX_VSLIDEDOWN,
    VX_VRGATHER,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum wmvvfunct6 {
    WMVV_VWMACCU,
    WMVV_VWMACC,
    WMVV_VWMACCSU,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum wmvxfunct6 {
    WMVX_VWMACCU,
    WMVX_VWMACC,
    WMVX_VWMACCUS,
    WMVX_VWMACCSU,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum wrsop {
    WRS_STO,
    WRS_NTO,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum wvfunct6 {
    WV_VADD,
    WV_VSUB,
    WV_VADDU,
    WV_VSUBU,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum wvvfunct6 {
    WVV_VADD,
    WVV_VSUB,
    WVV_VADDU,
    WVV_VSUBU,
    WVV_VWMUL,
    WVV_VWMULU,
    WVV_VWMULSU,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum wvxfunct6 {
    WVX_VADD,
    WVX_VSUB,
    WVX_VADDU,
    WVX_VSUBU,
    WVX_VWMUL,
    WVX_VWMULU,
    WVX_VWMULSU,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum wxfunct6 {
    WX_VADD,
    WX_VSUB,
    WX_VADDU,
    WX_VSUBU,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum zicondop {
    CZERO_EQZ,
    CZERO_NEZ,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum zilx_mode {
    ZILX_UNSCALED,
    ZILX_SCALED,
    ZILX_SCALED_UW,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum zvabd_vabd_func6 {
    VABD,
    VABDU,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum zvabd_vwabda_func6 {
    VWABDA,
    VWABDAU,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum zvk_vaesdf_funct6 {
    ZVK_VAESDF_VV,
    ZVK_VAESDF_VS,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum zvk_vaesdm_funct6 {
    ZVK_VAESDM_VV,
    ZVK_VAESDM_VS,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum zvk_vaesef_funct6 {
    ZVK_VAESEF_VV,
    ZVK_VAESEF_VS,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum zvk_vaesem_funct6 {
    ZVK_VAESEM_VV,
    ZVK_VAESEM_VS,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum zvk_vsha2_funct6 {
    ZVK_VSHA2CH_VV,
    ZVK_VSHA2CL_VV,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum zvk_vsm4r_funct6 {
    ZVK_VSM4R_VV,
    ZVK_VSM4R_VS,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub struct mul_op {
    pub result_part: VectorHalf,
    pub signed_rs1: Signedness,
    pub signed_rs2: Signedness,
}
fn parse_args_204e9809(parser: &mut Parser) -> crate::Result<()> {
    parser.expect("t0")?;

    Ok(())
}
fn parse_args_25f640a8(parser: &mut Parser) -> crate::Result<()> {
    parser.expect("ra")?;

    Ok(())
}
fn parse_args_csr_imm_b547c2a4(
    parser: &mut Parser,
) -> crate::Result<(BitVector<12>, BitVector<5>)> {
    let csr = csr_name_map(parser)?;
    parser.expect_comma()?;
    let imm = parser.expect_unsigned_immediate::<5>()?;

    Ok((csr, imm))
}
fn parse_args_csr_rs_e918f372(parser: &mut Parser) -> crate::Result<(BitVector<12>, regidx)> {
    let csr = csr_name_map(parser)?;
    parser.expect_comma()?;
    let rs = reg_name(parser)?;

    Ok((csr, rs))
}
fn parse_args_imm_41cce37a(parser: &mut Parser) -> crate::Result<BitVector<6>> {
    let imm = parser.expect_signed_immediate::<6>()?;

    Ok(imm)
}
fn parse_args_imm_a73595bb(parser: &mut Parser) -> crate::Result<BitVector<5>> {
    let imm = parser.expect_unsigned_immediate::<5>()?;

    Ok(imm)
}
fn parse_args_imm_aceed4a0(
    parser: &mut Parser,
    l: &mut dyn LabelResolverTrait,
) -> crate::Result<BitVector<21>> {
    let imm = resolve_label::<21>(parser, l)?;

    Ok(imm)
}
fn parse_args_imm_be88090d(parser: &mut Parser) -> crate::Result<(BitVector<10>, BitVector<6>)> {
    sp_reg_name(parser)?;
    parser.expect_comma()?;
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

    Ok((tmp, imm))
}
fn parse_args_imm_f56be242(parser: &mut Parser) -> crate::Result<(BitVector<12>, BitVector<11>)> {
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

    Ok((tmp, imm))
}
fn parse_args_imm_rs1_c98db989(parser: &mut Parser) -> crate::Result<(BitVector<12>, regidx)> {
    let imm = parser.optional_signed::<12>()?;
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;

    Ok((imm, rs1))
}
fn parse_args_lpl_3aab3a89(parser: &mut Parser) -> crate::Result<BitVector<20>> {
    let lpl = parser.expect_unsigned_immediate::<20>()?;

    Ok(lpl)
}
fn parse_args_offset_rs1_60608d3a(parser: &mut Parser) -> crate::Result<(BitVector<12>, regidx)> {
    let offset = parser.expect_signed_immediate::<12>()?;
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;

    Ok((offset, rs1))
}
fn parse_args_pred_succ_540f0089(
    parser: &mut Parser,
) -> crate::Result<(BitVector<4>, BitVector<4>)> {
    let pred = fence_bits(parser)?;
    parser.expect_comma()?;
    let succ = fence_bits(parser)?;

    Ok((pred, succ))
}
fn parse_args_rd_ca79dd03(parser: &mut Parser) -> crate::Result<regidx> {
    let rd = reg_name(parser)?;

    Ok(rd)
}
fn parse_args_rd_constantidx_6f4aea1d(
    parser: &mut Parser,
) -> crate::Result<(fregidx, BitVector<5>)> {
    let rd = freg_name(parser)?;
    parser.expect_comma()?;
    let constantidx = parser.expect_unsigned_immediate::<5>()?;

    Ok((rd, constantidx))
}
fn parse_args_rd_csr_750750f0(parser: &mut Parser) -> crate::Result<(regidx, BitVector<12>)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let csr = csr_name_map(parser)?;

    Ok((rd, csr))
}
fn parse_args_rd_csr_imm_5ec70538(
    parser: &mut Parser,
) -> crate::Result<(regidx, BitVector<12>, BitVector<5>)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let csr = csr_name_map(parser)?;
    parser.expect_comma()?;
    let imm = parser.expect_unsigned_immediate::<5>()?;

    Ok((rd, csr, imm))
}
fn parse_args_rd_csr_rs1_3c628826(
    parser: &mut Parser,
) -> crate::Result<(regidx, BitVector<12>, regidx)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let csr = csr_name_map(parser)?;
    parser.expect_comma()?;
    let rs1 = reg_name(parser)?;

    Ok((rd, csr, rs1))
}
fn parse_args_rd_imm_3fb31d75(parser: &mut Parser) -> crate::Result<(regidx, BitVector<5>)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let imm = parser.expect_unsigned_immediate::<5>()?;

    Ok((rd, imm))
}
fn parse_args_rd_imm_50eace7a(parser: &mut Parser) -> crate::Result<(regidx, BitVector<6>)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let imm = parser.expect_signed_immediate::<6>()?;

    Ok((rd, imm))
}
fn parse_args_rd_imm_8a044d0a(parser: &mut Parser) -> crate::Result<(regidx, BitVector<21>)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let imm = parser.expect_signed_immediate::<21>()?;

    Ok((rd, imm))
}
fn parse_args_rd_imm_b91a2ed2(parser: &mut Parser) -> crate::Result<(regidx, BitVector<20>)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let imm = parser.expect_signed_or_unsigned_immediate::<20>()?;

    Ok((rd, imm))
}
fn parse_args_rd_imm_eed7f53b(
    parser: &mut Parser,
) -> crate::Result<(fregidx, BitVector<8>, BitVector<6>)> {
    let rd = freg_name(parser)?;
    parser.expect_comma()?;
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

    Ok((rd, tmp, imm))
}
fn parse_args_rd_imm_rs1_2414fcc1(
    parser: &mut Parser,
) -> crate::Result<(regidx, BitVector<12>, regidx)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let imm = parser.optional_signed::<12>()?;
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;

    Ok((rd, imm, rs1))
}
fn parse_args_rd_imm_rs1_4ee51f90(
    parser: &mut Parser,
) -> crate::Result<(fregidx, BitVector<12>, regidx)> {
    let rd = freg_name(parser)?;
    parser.expect_comma()?;
    let imm = parser.expect_signed_immediate::<12>()?;
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;

    Ok((rd, imm, rs1))
}
fn parse_args_rd_rs1_04133c6f(parser: &mut Parser) -> crate::Result<(regidx, fregidx)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = freg_name(parser)?;

    Ok((rd, rs1))
}
fn parse_args_rd_rs1_7483269e(parser: &mut Parser) -> crate::Result<(regidx, fregidx)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = freg_or_reg_name(parser)?;

    Ok((rd, rs1))
}
fn parse_args_rd_rs1_84977612(parser: &mut Parser) -> crate::Result<(regidx, regidx)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;

    Ok((rd, rs1))
}
fn parse_args_rd_rs1_984cfac3(parser: &mut Parser) -> crate::Result<(regidx, regidx)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = reg_name(parser)?;

    Ok((rd, rs1))
}
fn parse_args_rd_rs1_c25c4735(parser: &mut Parser) -> crate::Result<(regidx, fregidx)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = freg_name(parser)?;
    parser.expect_comma()?;
    parser.expect("rtz")?;

    Ok((rd, rs1))
}
fn parse_args_rd_rs1_f204398b(parser: &mut Parser) -> crate::Result<(fregidx, regidx)> {
    let rd = freg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = reg_name(parser)?;

    Ok((rd, rs1))
}
fn parse_args_rd_rs1_imm_1c80fe56(
    parser: &mut Parser,
) -> crate::Result<(regidx, regidx, BitVector<12>)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = reg_name(parser)?;
    parser.expect_comma()?;
    let imm = parser.expect_signed_immediate::<12>()?;

    Ok((rd, rs1, imm))
}
fn parse_args_rd_rs1_lmul_sew_ta_ma_vtr_1379185f(
    parser: &mut Parser,
) -> crate::Result<(
    regidx,
    regidx,
    BitVector<3>,
    BitVector<3>,
    BitVector<1>,
    BitVector<1>,
    BitVector<3>,
)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = reg_name(parser)?;
    parser.expect_comma()?;
    let tmp = vtype_assembly(parser)?;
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
fn parse_args_rd_rs1_rm_335d92d8(
    parser: &mut Parser,
) -> crate::Result<(fregidx, fregidx, rounding_mode)> {
    let rd = freg_or_reg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = freg_or_reg_name(parser)?;
    parser.expect_comma()?;
    let rm = frm_mnemonic(parser)?;

    Ok((rd, rs1, rm))
}
fn parse_args_rd_rs1_rm_3b23622c(
    parser: &mut Parser,
) -> crate::Result<(fregidx, fregidx, rounding_mode)> {
    let rd = freg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = freg_name(parser)?;
    parser.expect_comma()?;
    let rm = frm_mnemonic(parser)?;

    Ok((rd, rs1, rm))
}
fn parse_args_rd_rs1_rm_a031c5b9(
    parser: &mut Parser,
) -> crate::Result<(fregidx, regidx, rounding_mode)> {
    let rd = freg_or_reg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = reg_name(parser)?;
    parser.expect_comma()?;
    let rm = frm_mnemonic(parser)?;

    Ok((rd, rs1, rm))
}
fn parse_args_rd_rs1_rm_e7b3b911(
    parser: &mut Parser,
) -> crate::Result<(regidx, fregidx, rounding_mode)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = freg_or_reg_name(parser)?;
    parser.expect_comma()?;
    let rm = frm_mnemonic(parser)?;

    Ok((rd, rs1, rm))
}
fn parse_args_rd_rs1_rnum_71f61861(
    parser: &mut Parser,
) -> crate::Result<(regidx, regidx, BitVector<4>)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = reg_name(parser)?;
    parser.expect_comma()?;
    let rnum = parser.expect_unsigned_immediate::<4>()?;

    Ok((rd, rs1, rnum))
}
fn parse_args_rd_rs1_rs2_4f61ca95(
    parser: &mut Parser,
) -> crate::Result<(regidx, fregidx, fregidx)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = freg_or_reg_name(parser)?;
    parser.expect_comma()?;
    let rs2 = freg_or_reg_name(parser)?;

    Ok((rd, rs1, rs2))
}
fn parse_args_rd_rs1_rs2_51e2ff6f(
    parser: &mut Parser,
) -> crate::Result<(regidx, fregidx, fregidx)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = freg_name(parser)?;
    parser.expect_comma()?;
    let rs2 = freg_name(parser)?;

    Ok((rd, rs1, rs2))
}
fn parse_args_rd_rs1_rs2_5fa6234c(
    parser: &mut Parser,
) -> crate::Result<(fregidx, fregidx, fregidx)> {
    let rd = freg_or_reg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = freg_or_reg_name(parser)?;
    parser.expect_comma()?;
    let rs2 = freg_or_reg_name(parser)?;

    Ok((rd, rs1, rs2))
}
fn parse_args_rd_rs1_rs2_9cfcb551(
    parser: &mut Parser,
) -> crate::Result<(fregidx, fregidx, fregidx)> {
    let rd = freg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = freg_name(parser)?;
    parser.expect_comma()?;
    let rs2 = freg_name(parser)?;

    Ok((rd, rs1, rs2))
}
fn parse_args_rd_rs1_rs2_bs_84afafa3(
    parser: &mut Parser,
) -> crate::Result<(regidx, regidx, regidx, BitVector<2>)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = reg_name(parser)?;
    parser.expect_comma()?;
    let rs2 = reg_name(parser)?;
    parser.expect_comma()?;
    let bs = parser.expect_unsigned_immediate::<2>()?;

    Ok((rd, rs1, rs2, bs))
}
fn parse_args_rd_rs1_rs2_cd5dd5fd(parser: &mut Parser) -> crate::Result<(regidx, regidx, regidx)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = reg_name(parser)?;
    parser.expect_comma()?;
    let rs2 = reg_name(parser)?;

    Ok((rd, rs1, rs2))
}
fn parse_args_rd_rs1_rs2_dfbb2157(parser: &mut Parser) -> crate::Result<(fregidx, regidx, regidx)> {
    let rd = freg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = reg_name(parser)?;
    parser.expect_comma()?;
    let rs2 = reg_name(parser)?;

    Ok((rd, rs1, rs2))
}
fn parse_args_rd_rs1_rs2_rm_24c37419(
    parser: &mut Parser,
) -> crate::Result<(fregidx, fregidx, fregidx, rounding_mode)> {
    let rd = freg_or_reg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = freg_or_reg_name(parser)?;
    parser.expect_comma()?;
    let rs2 = freg_or_reg_name(parser)?;
    parser.expect_comma()?;
    let rm = frm_mnemonic(parser)?;

    Ok((rd, rs1, rs2, rm))
}
fn parse_args_rd_rs1_rs2_rs3_rm_b86a3bdc(
    parser: &mut Parser,
) -> crate::Result<(fregidx, fregidx, fregidx, fregidx, rounding_mode)> {
    let rd = freg_or_reg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = freg_or_reg_name(parser)?;
    parser.expect_comma()?;
    let rs2 = freg_or_reg_name(parser)?;
    parser.expect_comma()?;
    let rs3 = freg_or_reg_name(parser)?;
    parser.expect_comma()?;
    let rm = frm_mnemonic(parser)?;

    Ok((rd, rs1, rs2, rs3, rm))
}
fn parse_args_rd_rs1_shamt_79e330b7(
    parser: &mut Parser,
) -> crate::Result<(regidx, regidx, BitVector<6>)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = reg_name(parser)?;
    parser.expect_comma()?;
    let shamt = parser.expect_unsigned_immediate::<6>()?;

    Ok((rd, rs1, shamt))
}
fn parse_args_rd_rs1_shamt_c8f51dc1(
    parser: &mut Parser,
) -> crate::Result<(regidx, regidx, BitVector<5>)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = reg_name(parser)?;
    parser.expect_comma()?;
    let shamt = parser.expect_unsigned_immediate::<5>()?;

    Ok((rd, rs1, shamt))
}
fn parse_args_rd_rs2_965afe91(parser: &mut Parser) -> crate::Result<(regidx, regidx)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let rs2 = reg_name(parser)?;

    Ok((rd, rs2))
}
fn parse_args_rd_rs2_rs1_004f032e(parser: &mut Parser) -> crate::Result<(regidx, regidx, regidx)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    parser.expect("(")?;
    let rs2 = reg_name(parser)?;
    parser.expect(")")?;
    parser.expect_comma()?;
    let rs1 = reg_name(parser)?;

    Ok((rd, rs2, rs1))
}
fn parse_args_rd_rs2_rs1_f5f311ce(parser: &mut Parser) -> crate::Result<(regidx, regidx, regidx)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let rs2 = reg_name(parser)?;
    parser.expect_comma()?;
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;

    Ok((rd, rs2, rs1))
}
fn parse_args_rd_rs_6208a3e1(parser: &mut Parser) -> crate::Result<(regidx, regidx)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let rs = reg_name(parser)?;

    Ok((rd, rs))
}
fn parse_args_rd_rs_acbae58f(parser: &mut Parser) -> crate::Result<(fregidx, fregidx)> {
    let rd = freg_or_reg_name(parser)?;
    parser.expect_comma()?;
    let rs = freg_or_reg_name(parser)?;

    Ok((rd, rs))
}
fn parse_args_rd_uimm_94508120(
    parser: &mut Parser,
) -> crate::Result<(fregidx, BitVector<9>, BitVector<6>)> {
    let rd = freg_name(parser)?;
    parser.expect_comma()?;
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

    Ok((rd, tmp, uimm))
}
fn parse_args_rd_uimm_d6011b68(
    parser: &mut Parser,
) -> crate::Result<(regidx, BitVector<9>, BitVector<6>)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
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

    Ok((rd, tmp, uimm))
}
fn parse_args_rd_uimm_db94ca77(
    parser: &mut Parser,
) -> crate::Result<(regidx, BitVector<8>, BitVector<6>)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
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

    Ok((rd, tmp, uimm))
}
fn parse_args_rd_uimm_lmul_sew_ta_ma_vtr_50d8a503(
    parser: &mut Parser,
) -> crate::Result<(
    regidx,
    BitVector<5>,
    BitVector<3>,
    BitVector<3>,
    BitVector<1>,
    BitVector<1>,
    BitVector<3>,
)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let uimm = parser.expect_unsigned_immediate::<5>()?;
    parser.expect_comma()?;
    let tmp = vtype_assembly(parser)?;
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
fn parse_args_rd_vs2_9b7e63a7(parser: &mut Parser) -> crate::Result<(regidx, vregidx)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;

    Ok((rd, vs2))
}
fn parse_args_rd_vs2_a946be07(parser: &mut Parser) -> crate::Result<(fregidx, vregidx)> {
    let rd = freg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;

    Ok((rd, vs2))
}
fn parse_args_rd_vs2_vm_8faadf27(
    parser: &mut Parser,
) -> crate::Result<(regidx, vregidx, BitVector<1>)> {
    let rd = reg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    let vm = maybe_vmask(parser)?;

    Ok((rd, vs2, vm))
}
fn parse_args_rdc_nzimm_605428f5(
    parser: &mut Parser,
) -> crate::Result<(cregidx, BitVector<10>, BitVector<8>)> {
    let rdc = creg_name(parser)?;
    parser.expect_comma()?;
    sp_reg_name(parser)?;
    parser.expect_comma()?;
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

    Ok((rdc, tmp, nzimm))
}
fn parse_args_rdc_uimm_rsc1_1a0bb59f(
    parser: &mut Parser,
) -> crate::Result<(cregidx, BitVector<2>, cregidx)> {
    let rdc = creg_name(parser)?;
    parser.expect_comma()?;
    let uimm = parser.expect_unsigned_immediate::<2>()?;
    parser.expect("(")?;
    let rsc1 = creg_name(parser)?;
    parser.expect(")")?;

    Ok((rdc, uimm, rsc1))
}
fn parse_args_rdc_uimm_rsc_17613f9f(
    parser: &mut Parser,
) -> crate::Result<(cregidx, BitVector<8>, BitVector<5>, cregidx)> {
    let rdc = creg_name(parser)?;
    parser.expect_comma()?;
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

    Ok((rdc, tmp, uimm, rsc))
}
fn parse_args_rdc_uimm_rsc_4e2abb4b(
    parser: &mut Parser,
) -> crate::Result<(cfregidx, BitVector<8>, BitVector<5>, cregidx)> {
    let rdc = cfreg_name(parser)?;
    parser.expect_comma()?;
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

    Ok((rdc, tmp, uimm, rsc))
}
fn parse_args_rdc_uimm_rsc_a9b31802(
    parser: &mut Parser,
) -> crate::Result<(cregidx, BitVector<7>, BitVector<5>, cregidx)> {
    let rdc = creg_name(parser)?;
    parser.expect_comma()?;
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

    Ok((rdc, tmp, uimm, rsc))
}
fn parse_args_rdc_uimm_rsc_f5515c44(
    parser: &mut Parser,
) -> crate::Result<(cfregidx, BitVector<7>, BitVector<5>, cregidx)> {
    let rdc = cfreg_name(parser)?;
    parser.expect_comma()?;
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

    Ok((rdc, tmp, uimm, rsc))
}
fn parse_args_rs1_51bd10d0(parser: &mut Parser) -> crate::Result<regidx> {
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;

    Ok(rs1)
}
fn parse_args_rs1_cimm_imm_0c5971a6(
    parser: &mut Parser,
) -> crate::Result<(regidx, BitVector<5>, BitVector<13>)> {
    let rs1 = reg_name(parser)?;
    parser.expect_comma()?;
    let cimm = parser.expect_unsigned_immediate::<5>()?;
    parser.expect_comma()?;
    let imm = parser.expect_signed_immediate::<13>()?;

    Ok((rs1, cimm, imm))
}
fn parse_args_rs1_e7303f65(parser: &mut Parser) -> crate::Result<regidx> {
    let rs1 = reg_name(parser)?;

    Ok(rs1)
}
fn parse_args_rs1_imm_183acda4(parser: &mut Parser) -> crate::Result<(regidx, BitVector<13>)> {
    let rs1 = reg_name(parser)?;
    parser.expect_comma()?;
    parser.expect("-1")?;
    parser.expect_comma()?;
    let imm = parser.expect_signed_immediate::<13>()?;

    Ok((rs1, imm))
}
fn parse_args_rs1_imm_3500444a(
    parser: &mut Parser,
    l: &mut dyn LabelResolverTrait,
) -> crate::Result<(regidx, BitVector<13>)> {
    let rs1 = reg_name(parser)?;
    parser.expect_comma()?;
    let imm = resolve_label::<13>(parser, l)?;

    Ok((rs1, imm))
}
fn parse_args_rs1_rs2_46939d4f(parser: &mut Parser) -> crate::Result<(regidx, regidx)> {
    let rs1 = reg_name(parser)?;
    parser.expect_comma()?;
    let rs2 = reg_name(parser)?;

    Ok((rs1, rs2))
}
fn parse_args_rs1_rs2_imm_3c67471e(
    parser: &mut Parser,
    l: &mut dyn LabelResolverTrait,
) -> crate::Result<(regidx, regidx, BitVector<13>)> {
    let rs1 = reg_name(parser)?;
    parser.expect_comma()?;
    let rs2 = reg_name(parser)?;
    parser.expect_comma()?;
    let imm = resolve_label::<13>(parser, l)?;

    Ok((rs1, rs2, imm))
}
fn parse_args_rs1_rs2_imm_f064d3f0(
    parser: &mut Parser,
) -> crate::Result<(regidx, regidx, BitVector<13>)> {
    let rs1 = reg_name(parser)?;
    parser.expect_comma()?;
    let rs2 = reg_name(parser)?;
    parser.expect_comma()?;
    let imm = parser.expect_signed_immediate::<13>()?;

    Ok((rs1, rs2, imm))
}
fn parse_args_rs2_550f771d(parser: &mut Parser) -> crate::Result<regidx> {
    let rs2 = reg_name(parser)?;

    Ok(rs2)
}
fn parse_args_rs2_imm_rs1_7520656e(
    parser: &mut Parser,
) -> crate::Result<(fregidx, BitVector<12>, regidx)> {
    let rs2 = freg_name(parser)?;
    parser.expect_comma()?;
    let imm = parser.expect_signed_immediate::<12>()?;
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;

    Ok((rs2, imm, rs1))
}
fn parse_args_rs2_imm_rs1_fe6a55e6(
    parser: &mut Parser,
) -> crate::Result<(regidx, BitVector<12>, regidx)> {
    let rs2 = reg_name(parser)?;
    parser.expect_comma()?;
    let imm = parser.expect_signed_immediate::<12>()?;
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;

    Ok((rs2, imm, rs1))
}
fn parse_args_rs2_rs1_e89edcc4(parser: &mut Parser) -> crate::Result<(regidx, regidx)> {
    let rs2 = reg_name(parser)?;
    parser.expect_comma()?;
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;

    Ok((rs2, rs1))
}
fn parse_args_rs2_uimm_19b57c64(
    parser: &mut Parser,
) -> crate::Result<(fregidx, BitVector<9>, BitVector<6>)> {
    let rs2 = freg_name(parser)?;
    parser.expect_comma()?;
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

    Ok((rs2, tmp, uimm))
}
fn parse_args_rs2_uimm_20f95db6(
    parser: &mut Parser,
) -> crate::Result<(regidx, BitVector<9>, BitVector<6>)> {
    let rs2 = reg_name(parser)?;
    parser.expect_comma()?;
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

    Ok((rs2, tmp, uimm))
}
fn parse_args_rs2_uimm_29a55f09(
    parser: &mut Parser,
) -> crate::Result<(fregidx, BitVector<8>, BitVector<6>)> {
    let rs2 = freg_name(parser)?;
    parser.expect_comma()?;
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

    Ok((rs2, tmp, uimm))
}
fn parse_args_rs2_uimm_e88c3ac1(
    parser: &mut Parser,
) -> crate::Result<(regidx, BitVector<8>, BitVector<6>)> {
    let rs2 = reg_name(parser)?;
    parser.expect_comma()?;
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

    Ok((rs2, tmp, uimm))
}
fn parse_args_rs_3854e33d(parser: &mut Parser) -> crate::Result<regidx> {
    let rs = reg_name(parser)?;

    Ok(rs)
}
fn parse_args_rs_imm_51ff4d18(
    parser: &mut Parser,
) -> crate::Result<(cregidx, BitVector<9>, BitVector<8>)> {
    let rs = creg_name(parser)?;
    parser.expect_comma()?;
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

    Ok((rs, tmp, imm))
}
fn parse_args_rsc2_uimm_rsc1_1911897d(
    parser: &mut Parser,
) -> crate::Result<(cfregidx, BitVector<8>, BitVector<5>, cregidx)> {
    let rsc2 = cfreg_name(parser)?;
    parser.expect_comma()?;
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

    Ok((rsc2, tmp, uimm, rsc1))
}
fn parse_args_rsc2_uimm_rsc1_6e3185b5(
    parser: &mut Parser,
) -> crate::Result<(cregidx, BitVector<2>, cregidx)> {
    let rsc2 = creg_name(parser)?;
    parser.expect_comma()?;
    let uimm = parser.expect_unsigned_immediate::<2>()?;
    parser.expect("(")?;
    let rsc1 = creg_name(parser)?;
    parser.expect(")")?;

    Ok((rsc2, uimm, rsc1))
}
fn parse_args_rsc2_uimm_rsc1_958cbae7(
    parser: &mut Parser,
) -> crate::Result<(cregidx, BitVector<8>, BitVector<5>, cregidx)> {
    let rsc2 = creg_name(parser)?;
    parser.expect_comma()?;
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

    Ok((rsc2, tmp, uimm, rsc1))
}
fn parse_args_rsc2_uimm_rsc1_a3f75e72(
    parser: &mut Parser,
) -> crate::Result<(cregidx, BitVector<7>, BitVector<5>, cregidx)> {
    let rsc2 = creg_name(parser)?;
    parser.expect_comma()?;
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

    Ok((rsc2, tmp, uimm, rsc1))
}
fn parse_args_rsc2_uimm_rsc1_c229efbe(
    parser: &mut Parser,
) -> crate::Result<(cfregidx, BitVector<7>, BitVector<5>, cregidx)> {
    let rsc2 = cfreg_name(parser)?;
    parser.expect_comma()?;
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

    Ok((rsc2, tmp, uimm, rsc1))
}
fn parse_args_rsd_imm_0b425806(parser: &mut Parser) -> crate::Result<(regidx, BitVector<6>)> {
    let rsd = reg_name(parser)?;
    parser.expect_comma()?;
    let imm = parser.expect_signed_immediate::<6>()?;

    Ok((rsd, imm))
}
fn parse_args_rsd_imm_ebee7622(parser: &mut Parser) -> crate::Result<(cregidx, BitVector<6>)> {
    let rsd = creg_name(parser)?;
    parser.expect_comma()?;
    let imm = parser.expect_signed_immediate::<6>()?;

    Ok((rsd, imm))
}
fn parse_args_rsd_rs2_454927f3(parser: &mut Parser) -> crate::Result<(regidx, regidx)> {
    let rsd = reg_name(parser)?;
    parser.expect_comma()?;
    let rs2 = reg_name(parser)?;

    Ok((rsd, rs2))
}
fn parse_args_rsd_rs2_bd64bd6f(parser: &mut Parser) -> crate::Result<(cregidx, cregidx)> {
    let rsd = creg_name(parser)?;
    parser.expect_comma()?;
    let rs2 = creg_name(parser)?;

    Ok((rsd, rs2))
}
fn parse_args_rsd_shamt_1703cc57(parser: &mut Parser) -> crate::Result<(cregidx, BitVector<6>)> {
    let rsd = creg_name(parser)?;
    parser.expect_comma()?;
    let shamt = parser.expect_unsigned_immediate::<6>()?;

    Ok((rsd, shamt))
}
fn parse_args_rsd_shamt_63ba927b(parser: &mut Parser) -> crate::Result<(regidx, BitVector<6>)> {
    let rsd = reg_name(parser)?;
    parser.expect_comma()?;
    let shamt = parser.expect_unsigned_immediate::<6>()?;

    Ok((rsd, shamt))
}
fn parse_args_rsdc_2a19964f(parser: &mut Parser) -> crate::Result<cregidx> {
    let rsdc = creg_name(parser)?;

    Ok(rsdc)
}
fn parse_args_rsdc_rsc2_772e2769(parser: &mut Parser) -> crate::Result<(cregidx, cregidx)> {
    let rsdc = creg_name(parser)?;
    parser.expect_comma()?;
    let rsc2 = creg_name(parser)?;

    Ok((rsdc, rsc2))
}
fn parse_args_s_cab775bd(parser: &mut Parser) -> crate::Result<BitVector<16>> {
    let s = parser.expect_unsigned_immediate::<16>()?;

    Ok(s)
}
fn parse_args_s_fe5320e1(parser: &mut Parser) -> crate::Result<BitVector<32>> {
    let s = parser.expect_unsigned_immediate::<32>()?;

    Ok(s)
}
fn parse_args_vd_2c53eadb(parser: &mut Parser) -> crate::Result<vregidx> {
    let vd = vreg_name(parser)?;

    Ok(vd)
}
fn parse_args_vd_or_vs3_rs1_85cfb63e(parser: &mut Parser) -> crate::Result<(vregidx, regidx)> {
    let vd_or_vs3 = vreg_name(parser)?;
    parser.expect_comma()?;
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;

    Ok((vd_or_vs3, rs1))
}
fn parse_args_vd_rs1_5cfad8ca(parser: &mut Parser) -> crate::Result<(vregidx, regidx)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;

    Ok((vd, rs1))
}
fn parse_args_vd_rs1_a316f36f(parser: &mut Parser) -> crate::Result<(vregidx, fregidx)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = freg_name(parser)?;

    Ok((vd, rs1))
}
fn parse_args_vd_rs1_b453ba13(parser: &mut Parser) -> crate::Result<(vregidx, regidx)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = reg_name(parser)?;

    Ok((vd, rs1))
}
fn parse_args_vd_rs1_rs2_vm_f7692d14(
    parser: &mut Parser,
) -> crate::Result<(vregidx, regidx, regidx, BitVector<1>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;
    parser.expect_comma()?;
    let rs2 = reg_name(parser)?;
    let vm = maybe_vmask(parser)?;

    Ok((vd, rs1, rs2, vm))
}
fn parse_args_vd_rs1_vm_7b28efc2(
    parser: &mut Parser,
) -> crate::Result<(vregidx, regidx, BitVector<1>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;
    let vm = maybe_vmask(parser)?;

    Ok((vd, rs1, vm))
}
fn parse_args_vd_rs1_vs2_vm_22595415(
    parser: &mut Parser,
) -> crate::Result<(vregidx, fregidx, vregidx, BitVector<1>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = freg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    let vm = maybe_vmask(parser)?;

    Ok((vd, rs1, vs2, vm))
}
fn parse_args_vd_rs1_vs2_vm_4f263889(
    parser: &mut Parser,
) -> crate::Result<(vregidx, regidx, vregidx, BitVector<1>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = reg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    let vm = maybe_vmask(parser)?;

    Ok((vd, rs1, vs2, vm))
}
fn parse_args_vd_rs1_vs2_vm_83a18584(
    parser: &mut Parser,
) -> crate::Result<(vregidx, regidx, vregidx, BitVector<1>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    let vm = maybe_vmask(parser)?;

    Ok((vd, rs1, vs2, vm))
}
fn parse_args_vd_simm_c8b433ee(parser: &mut Parser) -> crate::Result<(vregidx, BitVector<5>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let simm = parser.expect_signed_immediate::<5>()?;

    Ok((vd, simm))
}
fn parse_args_vd_vm_2ea5624f(parser: &mut Parser) -> crate::Result<(vregidx, BitVector<1>)> {
    let vd = vreg_name(parser)?;
    let vm = maybe_vmask(parser)?;

    Ok((vd, vm))
}
fn parse_args_vd_vs1_7f41c887(parser: &mut Parser) -> crate::Result<(vregidx, vregidx)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs1 = vreg_name(parser)?;

    Ok((vd, vs1))
}
fn parse_args_vd_vs1_vs2_vm_3ab9f14d(
    parser: &mut Parser,
) -> crate::Result<(vregidx, vregidx, vregidx, BitVector<1>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs1 = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    let vm = maybe_vmask(parser)?;

    Ok((vd, vs1, vs2, vm))
}
fn parse_args_vd_vs1_vs2_vm_9dc2f72d(
    parser: &mut Parser,
) -> crate::Result<(vregidx, fregidx, vregidx, BitVector<1>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs1 = freg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    let vm = maybe_vmask(parser)?;

    Ok((vd, vs1, vs2, vm))
}
fn parse_args_vd_vs2_d682cb3f(parser: &mut Parser) -> crate::Result<(vregidx, vregidx)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;

    Ok((vd, vs2))
}
fn parse_args_vd_vs2_rnd_174e71b7(
    parser: &mut Parser,
) -> crate::Result<(vregidx, vregidx, BitVector<5>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    parser.expect_comma()?;
    let rnd = parser.expect_unsigned_immediate::<5>()?;

    Ok((vd, vs2, rnd))
}
fn parse_args_vd_vs2_rs1_50585687(
    parser: &mut Parser,
) -> crate::Result<(vregidx, vregidx, regidx)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = reg_name(parser)?;

    Ok((vd, vs2, rs1))
}
fn parse_args_vd_vs2_rs1_51e5dc29(
    parser: &mut Parser,
) -> crate::Result<(vregidx, vregidx, regidx)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = reg_name(parser)?;
    parser.expect_comma()?;
    parser.expect("v0")?;

    Ok((vd, vs2, rs1))
}
fn parse_args_vd_vs2_rs1_c9614039(
    parser: &mut Parser,
) -> crate::Result<(vregidx, vregidx, fregidx)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = freg_name(parser)?;
    parser.expect_comma()?;
    parser.expect("v0")?;

    Ok((vd, vs2, rs1))
}
fn parse_args_vd_vs2_rs1_vm_728a0987(
    parser: &mut Parser,
) -> crate::Result<(vregidx, vregidx, fregidx, BitVector<1>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = freg_name(parser)?;
    let vm = maybe_vmask(parser)?;

    Ok((vd, vs2, rs1, vm))
}
fn parse_args_vd_vs2_rs1_vm_85f1ac59(
    parser: &mut Parser,
) -> crate::Result<(vregidx, vregidx, regidx, BitVector<1>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    parser.expect_comma()?;
    let rs1 = reg_name(parser)?;
    let vm = maybe_vmask(parser)?;

    Ok((vd, vs2, rs1, vm))
}
fn parse_args_vd_vs2_simm_0379f2c0(
    parser: &mut Parser,
) -> crate::Result<(vregidx, vregidx, BitVector<5>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    parser.expect_comma()?;
    let simm = parser.expect_signed_immediate::<5>()?;

    Ok((vd, vs2, simm))
}
fn parse_args_vd_vs2_simm_979d819e(
    parser: &mut Parser,
) -> crate::Result<(vregidx, vregidx, BitVector<5>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    parser.expect_comma()?;
    let simm = parser.expect_signed_immediate::<5>()?;
    parser.expect_comma()?;
    parser.expect("v0")?;

    Ok((vd, vs2, simm))
}
fn parse_args_vd_vs2_simm_vm_7f3f291f(
    parser: &mut Parser,
) -> crate::Result<(vregidx, vregidx, BitVector<5>, BitVector<1>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    parser.expect_comma()?;
    let simm = parser.simm5_plus_1()?;
    let vm = maybe_vmask(parser)?;

    Ok((vd, vs2, simm, vm))
}
fn parse_args_vd_vs2_simm_vm_9f5b0b6a(
    parser: &mut Parser,
) -> crate::Result<(vregidx, vregidx, BitVector<5>, BitVector<1>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    parser.expect_comma()?;
    let simm = parser.expect_signed_immediate::<5>()?;
    let vm = maybe_vmask(parser)?;

    Ok((vd, vs2, simm, vm))
}
fn parse_args_vd_vs2_simm_vm_a299163f(
    parser: &mut Parser,
) -> crate::Result<(vregidx, vregidx, BitVector<5>, BitVector<1>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    parser.expect_comma()?;
    let simm = parser.expect_unsigned_immediate::<5>()?;
    let vm = maybe_vmask(parser)?;

    Ok((vd, vs2, simm, vm))
}
fn parse_args_vd_vs2_uimm_6b44fb9b(
    parser: &mut Parser,
) -> crate::Result<(vregidx, vregidx, BitVector<5>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    parser.expect_comma()?;
    let uimm = parser.expect_unsigned_immediate::<5>()?;

    Ok((vd, vs2, uimm))
}
fn parse_args_vd_vs2_uimm_vm_a78ec3c7(
    parser: &mut Parser,
) -> crate::Result<(vregidx, vregidx, BitVector<5>, BitVector<1>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    parser.expect_comma()?;
    let uimm = parser.expect_unsigned_immediate::<5>()?;
    let vm = maybe_vmask(parser)?;

    Ok((vd, vs2, uimm, vm))
}
fn parse_args_vd_vs2_uimm_vm_ecdca8cf(
    parser: &mut Parser,
) -> crate::Result<(vregidx, vregidx, BitVector<6>, BitVector<1>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    parser.expect_comma()?;
    let uimm = parser.expect_unsigned_immediate::<6>()?;
    let vm = maybe_vmask(parser)?;

    Ok((vd, vs2, uimm, vm))
}
fn parse_args_vd_vs2_vm_51aa35fc(
    parser: &mut Parser,
) -> crate::Result<(vregidx, vregidx, BitVector<1>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    parser.expect_comma()?;
    parser.expect_zero()?;
    let vm = maybe_vmask(parser)?;

    Ok((vd, vs2, vm))
}
fn parse_args_vd_vs2_vm_ed04b69d(
    parser: &mut Parser,
) -> crate::Result<(vregidx, vregidx, BitVector<1>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    let vm = maybe_vmask(parser)?;

    Ok((vd, vs2, vm))
}
fn parse_args_vd_vs2_vs1_2b7a91a7(
    parser: &mut Parser,
) -> crate::Result<(vregidx, vregidx, vregidx)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs1 = vreg_name(parser)?;

    Ok((vd, vs2, vs1))
}
fn parse_args_vd_vs2_vs1_5af518e9(
    parser: &mut Parser,
) -> crate::Result<(vregidx, vregidx, vregidx)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs1 = vreg_name(parser)?;
    parser.expect_comma()?;
    parser.expect("v0")?;

    Ok((vd, vs2, vs1))
}
fn parse_args_vd_vs2_vs1_vm_92cc597f(
    parser: &mut Parser,
) -> crate::Result<(vregidx, vregidx, vregidx, BitVector<1>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs1 = vreg_name(parser)?;
    let vm = maybe_vmask(parser)?;

    Ok((vd, vs2, vs1, vm))
}
fn parse_args_vd_vs_f9d1d59f(parser: &mut Parser) -> crate::Result<(vregidx, vregidx)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs = vreg_name(parser)?;

    Ok((vd, vs))
}
fn parse_args_vd_vs_vm_84d93fd5(
    parser: &mut Parser,
) -> crate::Result<(vregidx, vregidx, BitVector<1>)> {
    let vd = vreg_name(parser)?;
    parser.expect_comma()?;
    let vs = vreg_name(parser)?;
    let vm = maybe_vmask(parser)?;

    Ok((vd, vs, vm))
}
fn parse_args_vs3_rs1_7b0543f8(parser: &mut Parser) -> crate::Result<(vregidx, regidx)> {
    let vs3 = vreg_name(parser)?;
    parser.expect_comma()?;
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;

    Ok((vs3, rs1))
}
fn parse_args_vs3_rs1_rs2_vm_3ab2468e(
    parser: &mut Parser,
) -> crate::Result<(vregidx, regidx, regidx, BitVector<1>)> {
    let vs3 = vreg_name(parser)?;
    parser.expect_comma()?;
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;
    parser.expect_comma()?;
    let rs2 = reg_name(parser)?;
    let vm = maybe_vmask(parser)?;

    Ok((vs3, rs1, rs2, vm))
}
fn parse_args_vs3_rs1_vm_7dd4e828(
    parser: &mut Parser,
) -> crate::Result<(vregidx, regidx, BitVector<1>)> {
    let vs3 = vreg_name(parser)?;
    parser.expect_comma()?;
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;
    let vm = maybe_vmask(parser)?;

    Ok((vs3, rs1, vm))
}
fn parse_args_vs3_rs1_vs2_vm_c6a03b5e(
    parser: &mut Parser,
) -> crate::Result<(vregidx, regidx, vregidx, BitVector<1>)> {
    let vs3 = vreg_name(parser)?;
    parser.expect_comma()?;
    parser.expect("(")?;
    let rs1 = reg_name(parser)?;
    parser.expect(")")?;
    parser.expect_comma()?;
    let vs2 = vreg_name(parser)?;
    let vm = maybe_vmask(parser)?;

    Ok((vs3, rs1, vs2, vm))
}
fn parse_add(parser: &mut Parser) -> crate::Result<u32> {
    let op = rop::ADD;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_rtype(rs2, rs1, rd, op)
}
fn parse_add_uw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let shamt = BitVector::<2>::new(0b00);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zba_rtypeuw(rs2, rs1, rd, shamt, ctx)
}
fn parse_addi(parser: &mut Parser) -> crate::Result<u32> {
    let op = iop::ADDI;
    let (rd, rs1, imm) = parse_args_rd_rs1_imm_1c80fe56(parser)?;
    encode_itype(imm, rs1, rd, op)
}
fn parse_addiw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, imm) = parse_args_rd_rs1_imm_1c80fe56(parser)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_addiw(imm, rs1, rd, ctx)
}
fn parse_addw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = ropw::ADDW;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_rtypew(rs2, rs1, rd, op, ctx)
}
fn parse_aes32dsi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2, bs) = parse_args_rd_rs1_rs2_bs_84afafa3(parser)?;
    encode_aes32dsi(bs, rs2, rs1, rd, ctx)
}
fn parse_aes32dsmi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2, bs) = parse_args_rd_rs1_rs2_bs_84afafa3(parser)?;
    encode_aes32dsmi(bs, rs2, rs1, rd, ctx)
}
fn parse_aes32esi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2, bs) = parse_args_rd_rs1_rs2_bs_84afafa3(parser)?;
    encode_aes32esi(bs, rs2, rs1, rd, ctx)
}
fn parse_aes32esmi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2, bs) = parse_args_rd_rs1_rs2_bs_84afafa3(parser)?;
    encode_aes32esmi(bs, rs2, rs1, rd, ctx)
}
fn parse_aes64ds(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_aes64ds(rs2, rs1, rd, ctx)
}
fn parse_aes64dsm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_aes64dsm(rs2, rs1, rd, ctx)
}
fn parse_aes64es(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_aes64es(rs2, rs1, rd, ctx)
}
fn parse_aes64esm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_aes64esm(rs2, rs1, rd, ctx)
}
fn parse_aes64im(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_aes64im(rs1, rd, ctx)
}
fn parse_aes64ks1i(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rnum) = parse_args_rd_rs1_rnum_71f61861(parser)?;
    encode_aes64ks1i(rnum, rs1, rd, ctx)
}
fn parse_aes64ks2(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_aes64ks2(rs2, rs1, rd, ctx)
}
fn parse_amoadd_b(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOADD;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoadd_b_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOADD;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoadd_b_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOADD;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoadd_b_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOADD;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoadd_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOADD;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoadd_d_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOADD;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoadd_d_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOADD;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoadd_d_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOADD;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoadd_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOADD;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoadd_h_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOADD;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoadd_h_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOADD;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoadd_h_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOADD;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoadd_q(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOADD;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoadd_q_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOADD;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoadd_q_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOADD;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoadd_q_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOADD;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoadd_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOADD;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoadd_w_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOADD;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoadd_w_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOADD;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoadd_w_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOADD;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoand_b(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOAND;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoand_b_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOAND;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoand_b_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOAND;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoand_b_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOAND;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoand_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOAND;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoand_d_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOAND;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoand_d_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOAND;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoand_d_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOAND;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoand_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOAND;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoand_h_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOAND;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoand_h_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOAND;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoand_h_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOAND;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoand_q(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOAND;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoand_q_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOAND;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoand_q_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOAND;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoand_q_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOAND;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoand_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOAND;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoand_w_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOAND;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoand_w_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOAND;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoand_w_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOAND;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amocas_b(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOCAS;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amocas_b_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOCAS;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amocas_b_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOCAS;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amocas_b_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOCAS;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amocas_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOCAS;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amocas_d_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOCAS;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amocas_d_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOCAS;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amocas_d_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOCAS;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amocas_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOCAS;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amocas_h_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOCAS;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amocas_h_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOCAS;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amocas_h_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOCAS;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amocas_q(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOCAS;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amocas_q_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOCAS;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amocas_q_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOCAS;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amocas_q_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOCAS;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amocas_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOCAS;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amocas_w_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOCAS;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amocas_w_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOCAS;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amocas_w_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOCAS;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomax_b(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAX;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomax_b_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAX;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomax_b_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAX;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomax_b_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAX;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomax_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAX;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomax_d_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAX;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomax_d_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAX;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomax_d_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAX;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomax_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAX;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomax_h_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAX;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomax_h_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAX;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomax_h_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAX;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomax_q(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAX;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomax_q_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAX;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomax_q_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAX;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomax_q_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAX;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomax_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAX;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomax_w_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAX;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomax_w_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAX;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomax_w_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAX;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomaxu_b(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAXU;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomaxu_b_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAXU;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomaxu_b_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAXU;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomaxu_b_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAXU;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomaxu_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAXU;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomaxu_d_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAXU;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomaxu_d_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAXU;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomaxu_d_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAXU;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomaxu_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAXU;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomaxu_h_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAXU;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomaxu_h_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAXU;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomaxu_h_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAXU;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomaxu_q(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAXU;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomaxu_q_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAXU;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomaxu_q_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAXU;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomaxu_q_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAXU;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomaxu_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAXU;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomaxu_w_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAXU;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomaxu_w_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMAXU;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomaxu_w_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMAXU;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomin_b(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMIN;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomin_b_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMIN;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomin_b_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMIN;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomin_b_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMIN;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomin_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMIN;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomin_d_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMIN;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomin_d_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMIN;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomin_d_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMIN;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomin_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMIN;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomin_h_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMIN;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomin_h_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMIN;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomin_h_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMIN;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomin_q(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMIN;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomin_q_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMIN;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomin_q_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMIN;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomin_q_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMIN;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomin_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMIN;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomin_w_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMIN;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomin_w_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMIN;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amomin_w_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMIN;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amominu_b(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMINU;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amominu_b_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMINU;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amominu_b_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMINU;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amominu_b_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMINU;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amominu_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMINU;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amominu_d_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMINU;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amominu_d_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMINU;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amominu_d_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMINU;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amominu_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMINU;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amominu_h_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMINU;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amominu_h_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMINU;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amominu_h_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMINU;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amominu_q(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMINU;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amominu_q_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMINU;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amominu_q_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMINU;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amominu_q_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMINU;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amominu_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMINU;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amominu_w_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMINU;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amominu_w_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOMINU;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amominu_w_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOMINU;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoor_b(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOOR;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoor_b_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOOR;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoor_b_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOOR;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoor_b_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOOR;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoor_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOOR;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoor_d_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOOR;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoor_d_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOOR;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoor_d_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOOR;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoor_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOOR;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoor_h_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOOR;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoor_h_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOOR;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoor_h_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOOR;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoor_q(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOOR;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoor_q_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOOR;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoor_q_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOOR;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoor_q_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOOR;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoor_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOOR;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoor_w_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOOR;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoor_w_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOOR;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoor_w_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOOR;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoswap_b(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOSWAP;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoswap_b_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOSWAP;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoswap_b_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOSWAP;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoswap_b_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOSWAP;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoswap_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOSWAP;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoswap_d_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOSWAP;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoswap_d_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOSWAP;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoswap_d_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOSWAP;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoswap_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOSWAP;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoswap_h_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOSWAP;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoswap_h_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOSWAP;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoswap_h_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOSWAP;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoswap_q(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOSWAP;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoswap_q_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOSWAP;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoswap_q_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOSWAP;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoswap_q_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOSWAP;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoswap_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOSWAP;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoswap_w_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOSWAP;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoswap_w_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOSWAP;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoswap_w_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOSWAP;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoxor_b(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOXOR;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoxor_b_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOXOR;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoxor_b_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOXOR;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoxor_b_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOXOR;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoxor_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOXOR;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoxor_d_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOXOR;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoxor_d_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOXOR;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoxor_d_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOXOR;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoxor_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOXOR;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoxor_h_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOXOR;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoxor_h_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOXOR;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoxor_h_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOXOR;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoxor_q(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOXOR;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoxor_q_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOXOR;
    let rl = false;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoxor_q_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOXOR;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoxor_q_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOXOR;
    let rl = true;
    let width = 16;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoxor_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOXOR;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoxor_w_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOXOR;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoxor_w_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let op = amoop::AMOXOR;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_amoxor_w_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let op = amoop::AMOXOR;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_amo(op, aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_and(parser: &mut Parser) -> crate::Result<u32> {
    let op = rop::AND;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_rtype(rs2, rs1, rd, op)
}
fn parse_andi(parser: &mut Parser) -> crate::Result<u32> {
    let op = iop::ANDI;
    let (rd, rs1, imm) = parse_args_rd_rs1_imm_1c80fe56(parser)?;
    encode_itype(imm, rs1, rd, op)
}
fn parse_andn(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbb::ANDN;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zbb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_auipc(parser: &mut Parser) -> crate::Result<u32> {
    let op = uop::AUIPC;
    let (rd, imm) = parse_args_rd_imm_b91a2ed2(parser)?;
    encode_utype(imm, rd, op)
}
fn parse_bclr(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbs::BCLR;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zbs_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_bclri(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = biop_zbs::BCLRI;
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_79e330b7(parser)?;
    encode_zbs_iop(shamt, rs1, rd, op, ctx)
}
fn parse_beq(parser: &mut Parser) -> crate::Result<u32> {
    let op = bop::BEQ;
    let (rs1, rs2, imm) = parse_args_rs1_rs2_imm_f064d3f0(parser)?;
    encode_btype(imm, rs2, rs1, op)
}
fn parse_beqi_case0(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = biop::BEQI;
    let (rs1, imm) = parse_args_rs1_imm_183acda4(parser)?;
    encode_bitype(imm, BitVector::<5>::new(0b00000), rs1, op, ctx)
}
fn parse_beqi_case1(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = biop::BEQI;
    let (rs1, cimm, imm) = parse_args_rs1_cimm_imm_0c5971a6(parser)?;
    if !(cimm != BitVector::<5>::new(0b00000)) {
        return err!("argument `cimm` must not be zero");
    }

    encode_bitype(imm, cimm, rs1, op, ctx)
}
fn parse_beqi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mut alternatives = Alternatives::default();
    if let Some(code) = alternatives.attempt(parser, |parser| parse_beqi_case0(parser, ctx)) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(parser, |parser| parse_beqi_case1(parser, ctx)) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_beqz(parser: &mut Parser, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let (rs1, imm) = parse_args_rs1_imm_3500444a(parser, l)?;
    encode_btype(imm, x0, rs1, bop::BEQ)
}
fn parse_bext(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbs::BEXT;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zbs_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_bexti(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = biop_zbs::BEXTI;
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_79e330b7(parser)?;
    encode_zbs_iop(shamt, rs1, rd, op, ctx)
}
fn parse_bge(parser: &mut Parser) -> crate::Result<u32> {
    let op = bop::BGE;
    let (rs1, rs2, imm) = parse_args_rs1_rs2_imm_f064d3f0(parser)?;
    encode_btype(imm, rs2, rs1, op)
}
fn parse_bgeu(parser: &mut Parser) -> crate::Result<u32> {
    let op = bop::BGEU;
    let (rs1, rs2, imm) = parse_args_rs1_rs2_imm_f064d3f0(parser)?;
    encode_btype(imm, rs2, rs1, op)
}
fn parse_bgez(parser: &mut Parser, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let (rs1, imm) = parse_args_rs1_imm_3500444a(parser, l)?;
    encode_btype(imm, x0, rs1, bop::BGE)
}
fn parse_bgt(parser: &mut Parser, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let (rs1, rs2, imm) = parse_args_rs1_rs2_imm_3c67471e(parser, l)?;
    encode_btype(imm, rs1, rs2, bop::BLT)
}
fn parse_bgtu(parser: &mut Parser, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let (rs1, rs2, imm) = parse_args_rs1_rs2_imm_3c67471e(parser, l)?;
    encode_btype(imm, rs1, rs2, bop::BLTU)
}
fn parse_bgtz(parser: &mut Parser, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let (rs1, imm) = parse_args_rs1_imm_3500444a(parser, l)?;
    encode_btype(imm, rs1, x0, bop::BLT)
}
fn parse_binv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbs::BINV;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zbs_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_binvi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = biop_zbs::BINVI;
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_79e330b7(parser)?;
    encode_zbs_iop(shamt, rs1, rd, op, ctx)
}
fn parse_ble(parser: &mut Parser, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let (rs1, rs2, imm) = parse_args_rs1_rs2_imm_3c67471e(parser, l)?;
    encode_btype(imm, rs1, rs2, bop::BGE)
}
fn parse_bleu(parser: &mut Parser, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let (rs1, rs2, imm) = parse_args_rs1_rs2_imm_3c67471e(parser, l)?;
    encode_btype(imm, rs1, rs2, bop::BGEU)
}
fn parse_blez(parser: &mut Parser, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let (rs1, imm) = parse_args_rs1_imm_3500444a(parser, l)?;
    encode_btype(imm, rs1, x0, bop::BGE)
}
fn parse_blt(parser: &mut Parser) -> crate::Result<u32> {
    let op = bop::BLT;
    let (rs1, rs2, imm) = parse_args_rs1_rs2_imm_f064d3f0(parser)?;
    encode_btype(imm, rs2, rs1, op)
}
fn parse_bltu(parser: &mut Parser) -> crate::Result<u32> {
    let op = bop::BLTU;
    let (rs1, rs2, imm) = parse_args_rs1_rs2_imm_f064d3f0(parser)?;
    encode_btype(imm, rs2, rs1, op)
}
fn parse_bltz(parser: &mut Parser, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let (rs1, imm) = parse_args_rs1_imm_3500444a(parser, l)?;
    encode_btype(imm, x0, rs1, bop::BLT)
}
fn parse_bne(parser: &mut Parser) -> crate::Result<u32> {
    let op = bop::BNE;
    let (rs1, rs2, imm) = parse_args_rs1_rs2_imm_f064d3f0(parser)?;
    encode_btype(imm, rs2, rs1, op)
}
fn parse_bnei_case0(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = biop::BNEI;
    let (rs1, imm) = parse_args_rs1_imm_183acda4(parser)?;
    encode_bitype(imm, BitVector::<5>::new(0b00000), rs1, op, ctx)
}
fn parse_bnei_case1(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = biop::BNEI;
    let (rs1, cimm, imm) = parse_args_rs1_cimm_imm_0c5971a6(parser)?;
    if !(cimm != BitVector::<5>::new(0b00000)) {
        return err!("argument `cimm` must not be zero");
    }

    encode_bitype(imm, cimm, rs1, op, ctx)
}
fn parse_bnei(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mut alternatives = Alternatives::default();
    if let Some(code) = alternatives.attempt(parser, |parser| parse_bnei_case0(parser, ctx)) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(parser, |parser| parse_bnei_case1(parser, ctx)) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_bnez(parser: &mut Parser, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let (rs1, imm) = parse_args_rs1_imm_3500444a(parser, l)?;
    encode_btype(imm, x0, rs1, bop::BNE)
}
fn parse_brev8(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_brev8(rs1, rd, ctx)
}
fn parse_bset(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbs::BSET;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zbs_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_bseti(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = biop_zbs::BSETI;
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_79e330b7(parser)?;
    encode_zbs_iop(shamt, rs1, rd, op, ctx)
}
fn parse_c_add(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rsd, rs2) = parse_args_rsd_rs2_454927f3(parser)?;
    if !(rs2 != zreg) {
        return err!("argument `rs2` must not be x0");
    }

    encode_c_add(rsd, rs2, ctx)
}
fn parse_c_addi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rsd, imm) = parse_args_rsd_imm_0b425806(parser)?;
    if !(rsd != zreg) {
        return err!("argument `rsd` must not be x0");
    }

    encode_c_addi(imm, rsd, ctx)
}
fn parse_c_addi16sp(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (_, imm) = parse_args_imm_be88090d(parser)?;
    if !(imm != BitVector::<6>::new(0b000000)) {
        return err!("argument `imm` must not be zero");
    }

    encode_c_addi16sp(imm, ctx)
}
fn parse_c_addi4spn(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rdc, _, nzimm) = parse_args_rdc_nzimm_605428f5(parser)?;
    if !(nzimm != BitVector::<8>::new(0b00000000)) {
        return err!("argument `nzimm` must not be zero");
    }

    encode_c_addi4spn(rdc, nzimm, ctx)
}
fn parse_c_addiw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rsd, imm) = parse_args_rsd_imm_0b425806(parser)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_c_addiw(imm, rsd, ctx)
}
fn parse_c_addw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rsd, rs2) = parse_args_rsd_rs2_bd64bd6f(parser)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_c_addw(rsd, rs2, ctx)
}
fn parse_c_and(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rsd, rs2) = parse_args_rsd_rs2_bd64bd6f(parser)?;
    encode_c_and(rsd, rs2, ctx)
}
fn parse_c_andi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rsd, imm) = parse_args_rsd_imm_ebee7622(parser)?;
    encode_c_andi(imm, rsd, ctx)
}
fn parse_c_beqz(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rs, _, imm) = parse_args_rs_imm_51ff4d18(parser)?;
    encode_c_beqz(imm, rs, ctx)
}
fn parse_c_bnez(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rs, _, imm) = parse_args_rs_imm_51ff4d18(parser)?;
    encode_c_bnez(imm, rs, ctx)
}
fn parse_c_ebreak(ctx: &Context) -> crate::Result<u32> {
    encode_c_ebreak(ctx)
}
fn parse_c_fld(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rdc, _, uimm, rsc) = parse_args_rdc_uimm_rsc_4e2abb4b(parser)?;
    encode_c_fld(uimm, rsc, rdc, ctx)
}
fn parse_c_fldsp(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, _, uimm) = parse_args_rd_uimm_94508120(parser)?;
    encode_c_fldsp(uimm, rd, ctx)
}
fn parse_c_flw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rdc, _, uimm, rsc) = parse_args_rdc_uimm_rsc_f5515c44(parser)?;
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }

    encode_c_flw(uimm, rsc, rdc, ctx)
}
fn parse_c_flwsp(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, _, imm) = parse_args_rd_imm_eed7f53b(parser)?;
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }

    encode_c_flwsp(imm, rd, ctx)
}
fn parse_c_fsd(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rsc2, _, uimm, rsc1) = parse_args_rsc2_uimm_rsc1_1911897d(parser)?;
    encode_c_fsd(uimm, rsc1, rsc2, ctx)
}
fn parse_c_fsdsp(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rs2, _, uimm) = parse_args_rs2_uimm_19b57c64(parser)?;
    encode_c_fsdsp(uimm, rs2, ctx)
}
fn parse_c_fsw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rsc2, _, uimm, rsc1) = parse_args_rsc2_uimm_rsc1_c229efbe(parser)?;
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }

    encode_c_fsw(uimm, rsc1, rsc2, ctx)
}
fn parse_c_fswsp(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rs2, _, uimm) = parse_args_rs2_uimm_29a55f09(parser)?;
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }

    encode_c_fswsp(uimm, rs2, ctx)
}
fn parse_c_illegal(parser: &mut Parser) -> crate::Result<u32> {
    let s = parse_args_s_cab775bd(parser)?;
    encode_c_illegal(s)
}
fn parse_c_j(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (_, imm) = parse_args_imm_f56be242(parser)?;
    encode_c_j(imm, ctx)
}
fn parse_c_jal(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (_, imm) = parse_args_imm_f56be242(parser)?;
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }

    encode_c_jal(imm, ctx)
}
fn parse_c_jalr(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rs1 = parse_args_rs1_e7303f65(parser)?;
    if !(rs1 != zreg) {
        return err!("argument `rs1` must not be x0");
    }

    encode_c_jalr(rs1, ctx)
}
fn parse_c_jr(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rs1 = parse_args_rs1_e7303f65(parser)?;
    if !(rs1 != zreg) {
        return err!("argument `rs1` must not be x0");
    }

    encode_c_jr(rs1, ctx)
}
fn parse_c_lbu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rdc, uimm, rsc1) = parse_args_rdc_uimm_rsc1_1a0bb59f(parser)?;
    encode_c_lbu(uimm, rdc, rsc1, ctx)
}
fn parse_c_ld(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rdc, _, uimm, rsc) = parse_args_rdc_uimm_rsc_17613f9f(parser)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_c_ld(uimm, rsc, rdc, ctx)
}
fn parse_c_ldsp(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, _, uimm) = parse_args_rd_uimm_d6011b68(parser)?;
    if !(rd != zreg) {
        return err!("argument `rd` must not be x0");
    }
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_c_ldsp(uimm, rd, ctx)
}
fn parse_c_lh(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rdc, uimm, rsc1) = parse_args_rdc_uimm_rsc1_1a0bb59f(parser)?;
    encode_c_lh(uimm, rdc, rsc1, ctx)
}
fn parse_c_lhu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rdc, uimm, rsc1) = parse_args_rdc_uimm_rsc1_1a0bb59f(parser)?;
    encode_c_lhu(uimm, rdc, rsc1, ctx)
}
fn parse_c_li(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, imm) = parse_args_rd_imm_50eace7a(parser)?;
    encode_c_li(imm, rd, ctx)
}
fn parse_c_lui(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, imm) = parse_args_rd_imm_50eace7a(parser)?;
    if !(rd != sp) {
        return err!("argument `rd` must not be sp");
    }
    if !(imm != BitVector::<6>::new(0b000000)) {
        return err!("argument `imm` must not be zero");
    }

    encode_c_lui(imm, rd, ctx)
}
fn parse_c_lw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rdc, _, uimm, rsc) = parse_args_rdc_uimm_rsc_a9b31802(parser)?;
    encode_c_lw(uimm, rsc, rdc, ctx)
}
fn parse_c_lwsp(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, _, uimm) = parse_args_rd_uimm_db94ca77(parser)?;
    if !(rd != zreg) {
        return err!("argument `rd` must not be x0");
    }

    encode_c_lwsp(uimm, rd, ctx)
}
fn parse_c_mop_1(ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b000);
    encode_zcmop(mop, ctx)
}
fn parse_c_mop_11(ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b101);
    encode_zcmop(mop, ctx)
}
fn parse_c_mop_13(ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b110);
    encode_zcmop(mop, ctx)
}
fn parse_c_mop_15(ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b111);
    encode_zcmop(mop, ctx)
}
fn parse_c_mop_3(ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b001);
    encode_zcmop(mop, ctx)
}
fn parse_c_mop_5(ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b010);
    encode_zcmop(mop, ctx)
}
fn parse_c_mop_7(ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b011);
    encode_zcmop(mop, ctx)
}
fn parse_c_mop_9(ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b100);
    encode_zcmop(mop, ctx)
}
fn parse_c_mul(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rsdc, rsc2) = parse_args_rsdc_rsc2_772e2769(parser)?;
    encode_c_mul(rsdc, rsc2, ctx)
}
fn parse_c_mv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs2) = parse_args_rd_rs2_965afe91(parser)?;
    if !(rs2 != zreg) {
        return err!("argument `rs2` must not be x0");
    }

    encode_c_mv(rd, rs2, ctx)
}
fn parse_c_nop_case0(ctx: &Context) -> crate::Result<u32> {
    encode_c_nop(BitVector::<6>::new(0b000000), ctx)
}
fn parse_c_nop_case1(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let imm = parse_args_imm_41cce37a(parser)?;
    if !(imm != BitVector::<6>::new(0b000000)) {
        return err!("argument `imm` must not be zero");
    }

    encode_c_nop(imm, ctx)
}
fn parse_c_nop(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mut alternatives = Alternatives::default();
    if let Some(code) = alternatives.attempt(parser, |_| parse_c_nop_case0(ctx)) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(parser, |parser| parse_c_nop_case1(parser, ctx)) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_c_not(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rsdc = parse_args_rsdc_2a19964f(parser)?;
    encode_c_not(rsdc, ctx)
}
fn parse_c_ntl_all(ctx: &Context) -> crate::Result<u32> {
    let op = ntl_type::NTL_ALL;
    encode_c_ntl(op, ctx)
}
fn parse_c_ntl_p1(ctx: &Context) -> crate::Result<u32> {
    let op = ntl_type::NTL_P1;
    encode_c_ntl(op, ctx)
}
fn parse_c_ntl_pall(ctx: &Context) -> crate::Result<u32> {
    let op = ntl_type::NTL_PALL;
    encode_c_ntl(op, ctx)
}
fn parse_c_ntl_s1(ctx: &Context) -> crate::Result<u32> {
    let op = ntl_type::NTL_S1;
    encode_c_ntl(op, ctx)
}
fn parse_c_or(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rsd, rs2) = parse_args_rsd_rs2_bd64bd6f(parser)?;
    encode_c_or(rsd, rs2, ctx)
}
fn parse_c_sb(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rsc2, uimm, rsc1) = parse_args_rsc2_uimm_rsc1_6e3185b5(parser)?;
    encode_c_sb(uimm, rsc1, rsc2, ctx)
}
fn parse_c_sd(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rsc2, _, uimm, rsc1) = parse_args_rsc2_uimm_rsc1_958cbae7(parser)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_c_sd(uimm, rsc1, rsc2, ctx)
}
fn parse_c_sdsp(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rs2, _, uimm) = parse_args_rs2_uimm_20f95db6(parser)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_c_sdsp(uimm, rs2, ctx)
}
fn parse_c_sext_b(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rsdc = parse_args_rsdc_2a19964f(parser)?;
    encode_c_sext_b(rsdc, ctx)
}
fn parse_c_sext_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rsdc = parse_args_rsdc_2a19964f(parser)?;
    encode_c_sext_h(rsdc, ctx)
}
fn parse_c_sh(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rsc2, uimm, rsc1) = parse_args_rsc2_uimm_rsc1_6e3185b5(parser)?;
    encode_c_sh(uimm, rsc1, rsc2, ctx)
}
fn parse_c_slli(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rsd, shamt) = parse_args_rsd_shamt_63ba927b(parser)?;
    encode_c_slli(shamt, rsd, ctx)
}
fn parse_c_srai(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rsd, shamt) = parse_args_rsd_shamt_1703cc57(parser)?;
    encode_c_srai(shamt, rsd, ctx)
}
fn parse_c_srli(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rsd, shamt) = parse_args_rsd_shamt_1703cc57(parser)?;
    encode_c_srli(shamt, rsd, ctx)
}
fn parse_c_sspopchk(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let () = parse_args_204e9809(parser)?;
    encode_c_sspopchk(ctx)
}
fn parse_c_sspush(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let () = parse_args_25f640a8(parser)?;
    encode_c_sspush(ctx)
}
fn parse_c_sub(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rsd, rs2) = parse_args_rsd_rs2_bd64bd6f(parser)?;
    encode_c_sub(rsd, rs2, ctx)
}
fn parse_c_subw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rsd, rs2) = parse_args_rsd_rs2_bd64bd6f(parser)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_c_subw(rsd, rs2, ctx)
}
fn parse_c_sw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rsc2, _, uimm, rsc1) = parse_args_rsc2_uimm_rsc1_a3f75e72(parser)?;
    encode_c_sw(uimm, rsc1, rsc2, ctx)
}
fn parse_c_swsp(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rs2, _, uimm) = parse_args_rs2_uimm_e88c3ac1(parser)?;
    encode_c_swsp(uimm, rs2, ctx)
}
fn parse_c_xor(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rsd, rs2) = parse_args_rsd_rs2_bd64bd6f(parser)?;
    encode_c_xor(rsd, rs2, ctx)
}
fn parse_c_zext_b(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rsdc = parse_args_rsdc_2a19964f(parser)?;
    encode_c_zext_b(rsdc, ctx)
}
fn parse_c_zext_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rsdc = parse_args_rsdc_2a19964f(parser)?;
    encode_c_zext_h(rsdc, ctx)
}
fn parse_c_zext_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rsdc = parse_args_rsdc_2a19964f(parser)?;
    encode_c_zext_w(rsdc, ctx)
}
fn parse_cbo_clean(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let cbop = cbop_zicbom::CBO_CLEAN;
    let rs1 = parse_args_rs1_51bd10d0(parser)?;
    encode_zicbom(cbop, rs1, ctx)
}
fn parse_cbo_flush(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let cbop = cbop_zicbom::CBO_FLUSH;
    let rs1 = parse_args_rs1_51bd10d0(parser)?;
    encode_zicbom(cbop, rs1, ctx)
}
fn parse_cbo_inval(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let cbop = cbop_zicbom::CBO_INVAL;
    let rs1 = parse_args_rs1_51bd10d0(parser)?;
    encode_zicbom(cbop, rs1, ctx)
}
fn parse_cbo_zero(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rs1 = parse_args_rs1_51bd10d0(parser)?;
    encode_zicboz(rs1, ctx)
}
fn parse_clmul(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_clmul(rs2, rs1, rd, ctx)
}
fn parse_clmulh(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_clmulh(rs2, rs1, rd, ctx)
}
fn parse_clmulr(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_clmulr(rs2, rs1, rd, ctx)
}
fn parse_clz(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_clz(rs1, rd, ctx)
}
fn parse_clzw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_clzw(rs1, rd, ctx)
}
fn parse_cpop(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_cpop(rs1, rd, ctx)
}
fn parse_cpopw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_cpopw(rs1, rd, ctx)
}
fn parse_csrc(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (csr, rs) = parse_args_csr_rs_e918f372(parser)?;
    encode_csrreg(csr, rs, x0, csrop::CSRRC, ctx)
}
fn parse_csrci(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (csr, imm) = parse_args_csr_imm_b547c2a4(parser)?;
    encode_csrimm(csr, imm, x0, csrop::CSRRC, ctx)
}
fn parse_csrr(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, csr) = parse_args_rd_csr_750750f0(parser)?;
    encode_csrreg(csr, x0, rd, csrop::CSRRS, ctx)
}
fn parse_csrrc(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = csrop::CSRRC;
    let (rd, csr, rs1) = parse_args_rd_csr_rs1_3c628826(parser)?;
    encode_csrreg(csr, rs1, rd, op, ctx)
}
fn parse_csrrci(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = csrop::CSRRC;
    let (rd, csr, imm) = parse_args_rd_csr_imm_5ec70538(parser)?;
    encode_csrimm(csr, imm, rd, op, ctx)
}
fn parse_csrrs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = csrop::CSRRS;
    let (rd, csr, rs1) = parse_args_rd_csr_rs1_3c628826(parser)?;
    encode_csrreg(csr, rs1, rd, op, ctx)
}
fn parse_csrrsi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = csrop::CSRRS;
    let (rd, csr, imm) = parse_args_rd_csr_imm_5ec70538(parser)?;
    encode_csrimm(csr, imm, rd, op, ctx)
}
fn parse_csrrw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = csrop::CSRRW;
    let (rd, csr, rs1) = parse_args_rd_csr_rs1_3c628826(parser)?;
    encode_csrreg(csr, rs1, rd, op, ctx)
}
fn parse_csrrwi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = csrop::CSRRW;
    let (rd, csr, imm) = parse_args_rd_csr_imm_5ec70538(parser)?;
    encode_csrimm(csr, imm, rd, op, ctx)
}
fn parse_csrs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (csr, rs) = parse_args_csr_rs_e918f372(parser)?;
    encode_csrreg(csr, rs, x0, csrop::CSRRS, ctx)
}
fn parse_csrsi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (csr, imm) = parse_args_csr_imm_b547c2a4(parser)?;
    encode_csrimm(csr, imm, x0, csrop::CSRRS, ctx)
}
fn parse_csrw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (csr, rs) = parse_args_csr_rs_e918f372(parser)?;
    encode_csrreg(csr, rs, x0, csrop::CSRRW, ctx)
}
fn parse_csrwi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (csr, imm) = parse_args_csr_imm_b547c2a4(parser)?;
    encode_csrimm(csr, imm, x0, csrop::CSRRW, ctx)
}
fn parse_ctz(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_ctz(rs1, rd, ctx)
}
fn parse_ctzw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_ctzw(rs1, rd, ctx)
}
fn parse_czero_eqz(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = zicondop::CZERO_EQZ;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zicond_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_czero_nez(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = zicondop::CZERO_NEZ;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zicond_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_div(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_div(rs2, rs1, rd, is_unsigned, ctx)
}
fn parse_divu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_div(rs2, rs1, rd, is_unsigned, ctx)
}
fn parse_divuw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_divw(rs2, rs1, rd, is_unsigned, ctx)
}
fn parse_divw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_divw(rs2, rs1, rd, is_unsigned, ctx)
}
fn parse_ebreak() -> crate::Result<u32> {
    encode_ebreak()
}
fn parse_ecall() -> crate::Result<u32> {
    encode_ecall()
}
fn parse_fabs_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_acbae58f(parser)?;
    encode_f_bin_f_type_d(rs, rs, rd, f_bin_f_op_D::FSGNJX_D, ctx)
}
fn parse_fabs_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_acbae58f(parser)?;
    encode_f_bin_f_type_h(rs, rs, rd, f_bin_f_op_H::FSGNJX_H, ctx)
}
fn parse_fabs_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_acbae58f(parser)?;
    encode_f_bin_type_f_s(rs, rs, rd, f_bin_op_f_S::FSGNJX_S, ctx)
}
fn parse_fadd_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_D::FADD_D;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_24c37419(parser)?;
    encode_f_bin_rm_type_d(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fadd_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_H::FADD_H;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_24c37419(parser)?;
    encode_f_bin_rm_type_h(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fadd_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_S::FADD_S;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_24c37419(parser)?;
    encode_f_bin_rm_type_s(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fclass_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_x_op_D::FCLASS_D;
    let (rd, rs1) = parse_args_rd_rs1_7483269e(parser)?;
    encode_f_un_x_type_d(rs1, rd, op, ctx)
}
fn parse_fclass_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_x_op_H::FCLASS_H;
    let (rd, rs1) = parse_args_rd_rs1_7483269e(parser)?;
    encode_f_un_x_type_h(rs1, rd, op, ctx)
}
fn parse_fclass_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_op_x_S::FCLASS_S;
    let (rd, rs1) = parse_args_rd_rs1_7483269e(parser)?;
    encode_f_un_type_x_s(rs1, rd, op, ctx)
}
fn parse_fcvt_bf16_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_3b23622c(parser)?;
    encode_fcvt_bf16_s(rs1, rm, rd, ctx)
}
fn parse_fcvt_d_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_ff_op_H::FCVT_D_H;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_335d92d8(parser)?;
    encode_f_un_rm_ff_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_d_l(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_D::FCVT_D_L;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_a031c5b9(parser)?;
    encode_f_un_rm_xf_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_d_lu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_D::FCVT_D_LU;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_a031c5b9(parser)?;
    encode_f_un_rm_xf_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_d_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_ff_op_D::FCVT_D_S;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_335d92d8(parser)?;
    encode_f_un_rm_ff_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_d_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_D::FCVT_D_W;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_a031c5b9(parser)?;
    encode_f_un_rm_xf_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_d_wu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_D::FCVT_D_WU;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_a031c5b9(parser)?;
    encode_f_un_rm_xf_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_h_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_ff_op_H::FCVT_H_D;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_335d92d8(parser)?;
    encode_f_un_rm_ff_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_h_l(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_H::FCVT_H_L;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_a031c5b9(parser)?;
    encode_f_un_rm_xf_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_h_lu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_H::FCVT_H_LU;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_a031c5b9(parser)?;
    encode_f_un_rm_xf_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_h_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_ff_op_H::FCVT_H_S;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_335d92d8(parser)?;
    encode_f_un_rm_ff_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_h_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_H::FCVT_H_W;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_a031c5b9(parser)?;
    encode_f_un_rm_xf_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_h_wu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_H::FCVT_H_WU;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_a031c5b9(parser)?;
    encode_f_un_rm_xf_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_l_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_D::FCVT_L_D;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_e7b3b911(parser)?;
    encode_f_un_rm_fx_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_l_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_H::FCVT_L_H;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_e7b3b911(parser)?;
    encode_f_un_rm_fx_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_l_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_S::FCVT_L_S;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_e7b3b911(parser)?;
    encode_f_un_rm_fx_type_s(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_lu_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_D::FCVT_LU_D;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_e7b3b911(parser)?;
    encode_f_un_rm_fx_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_lu_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_H::FCVT_LU_H;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_e7b3b911(parser)?;
    encode_f_un_rm_fx_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_lu_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_S::FCVT_LU_S;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_e7b3b911(parser)?;
    encode_f_un_rm_fx_type_s(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_s_bf16(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_3b23622c(parser)?;
    encode_fcvt_s_bf16(rs1, rm, rd, ctx)
}
fn parse_fcvt_s_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_ff_op_D::FCVT_S_D;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_335d92d8(parser)?;
    encode_f_un_rm_ff_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_s_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_ff_op_H::FCVT_S_H;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_335d92d8(parser)?;
    encode_f_un_rm_ff_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_s_l(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_S::FCVT_S_L;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_a031c5b9(parser)?;
    encode_f_un_rm_xf_type_s(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_s_lu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_S::FCVT_S_LU;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_a031c5b9(parser)?;
    encode_f_un_rm_xf_type_s(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_s_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_S::FCVT_S_W;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_a031c5b9(parser)?;
    encode_f_un_rm_xf_type_s(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_s_wu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_xf_op_S::FCVT_S_WU;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_a031c5b9(parser)?;
    encode_f_un_rm_xf_type_s(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_w_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_D::FCVT_W_D;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_e7b3b911(parser)?;
    encode_f_un_rm_fx_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_w_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_H::FCVT_W_H;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_e7b3b911(parser)?;
    encode_f_un_rm_fx_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_w_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_S::FCVT_W_S;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_e7b3b911(parser)?;
    encode_f_un_rm_fx_type_s(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_wu_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_D::FCVT_WU_D;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_e7b3b911(parser)?;
    encode_f_un_rm_fx_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_wu_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_H::FCVT_WU_H;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_e7b3b911(parser)?;
    encode_f_un_rm_fx_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fcvt_wu_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_fx_op_S::FCVT_WU_S;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_e7b3b911(parser)?;
    encode_f_un_rm_fx_type_s(rs1, rm, rd, op, ctx)
}
fn parse_fcvtmod_w_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_c25c4735(parser)?;
    encode_fcvtmod_w_d(rs1, rd, ctx)
}
fn parse_fdiv_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_D::FDIV_D;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_24c37419(parser)?;
    encode_f_bin_rm_type_d(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fdiv_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_H::FDIV_H;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_24c37419(parser)?;
    encode_f_bin_rm_type_h(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fdiv_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_S::FDIV_S;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_24c37419(parser)?;
    encode_f_bin_rm_type_s(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fence_case0(parser: &mut Parser) -> crate::Result<u32> {
    let (pred, succ) = parse_args_pred_succ_540f0089(parser)?;
    encode_fence(BitVector::<4>::new_safe(0b0000), pred, succ, x0, x0)
}
fn parse_fence_case1() -> crate::Result<u32> {
    encode_fence(
        BitVector::<4>::new_safe(0b0000),
        BitVector::<4>::new_safe(0b1111),
        BitVector::<4>::new_safe(0b1111),
        x0,
        x0,
    )
}
fn parse_fence(parser: &mut Parser) -> crate::Result<u32> {
    let mut alternatives = Alternatives::default();
    if let Some(code) = alternatives.attempt(parser, parse_fence_case0) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(parser, |_| parse_fence_case1()) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_fence_i(ctx: &Context) -> crate::Result<u32> {
    encode_fencei(BitVector::<12>::new(0b000000000000), zreg, zreg, ctx)
}
fn parse_fence_tso() -> crate::Result<u32> {
    encode_fence_tso()
}
fn parse_feq_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_x_op_D::FEQ_D;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_4f61ca95(parser)?;
    encode_f_bin_x_type_d(rs2, rs1, rd, op, ctx)
}
fn parse_feq_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_x_op_H::FEQ_H;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_4f61ca95(parser)?;
    encode_f_bin_x_type_h(rs2, rs1, rd, op, ctx)
}
fn parse_feq_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_op_x_S::FEQ_S;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_4f61ca95(parser)?;
    encode_f_bin_type_x_s(rs2, rs1, rd, op, ctx)
}
fn parse_fge_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_4f61ca95(parser)?;
    encode_f_bin_x_type_d(rs1, rs2, rd, f_bin_x_op_D::FLE_D, ctx)
}
fn parse_fge_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_4f61ca95(parser)?;
    encode_f_bin_x_type_h(rs1, rs2, rd, f_bin_x_op_H::FLE_H, ctx)
}
fn parse_fge_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_4f61ca95(parser)?;
    encode_f_bin_type_x_s(rs1, rs2, rd, f_bin_op_x_S::FLE_S, ctx)
}
fn parse_fgt_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_4f61ca95(parser)?;
    encode_f_bin_x_type_d(rs1, rs2, rd, f_bin_x_op_D::FLT_D, ctx)
}
fn parse_fgt_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_4f61ca95(parser)?;
    encode_f_bin_x_type_h(rs1, rs2, rd, f_bin_x_op_H::FLT_H, ctx)
}
fn parse_fgt_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_4f61ca95(parser)?;
    encode_f_bin_type_x_s(rs1, rs2, rd, f_bin_op_x_S::FLT_S, ctx)
}
fn parse_flb(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let width = 1;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_4ee51f90(parser)?;
    encode_load_fp(imm, rs1, rd, width, ctx)
}
fn parse_fld(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let width = 8;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_4ee51f90(parser)?;
    encode_load_fp(imm, rs1, rd, width, ctx)
}
fn parse_fle_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_x_op_D::FLE_D;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_4f61ca95(parser)?;
    encode_f_bin_x_type_d(rs2, rs1, rd, op, ctx)
}
fn parse_fle_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_x_op_H::FLE_H;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_4f61ca95(parser)?;
    encode_f_bin_x_type_h(rs2, rs1, rd, op, ctx)
}
fn parse_fle_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_op_x_S::FLE_S;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_4f61ca95(parser)?;
    encode_f_bin_type_x_s(rs2, rs1, rd, op, ctx)
}
fn parse_fleq_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_51e2ff6f(parser)?;
    encode_fleq_d(rs2, rs1, rd, ctx)
}
fn parse_fleq_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_51e2ff6f(parser)?;
    encode_fleq_h(rs2, rs1, rd, ctx)
}
fn parse_fleq_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_51e2ff6f(parser)?;
    encode_fleq_s(rs2, rs1, rd, ctx)
}
fn parse_flh(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let width = 2;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_4ee51f90(parser)?;
    encode_load_fp(imm, rs1, rd, width, ctx)
}
fn parse_fli_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, constantidx) = parse_args_rd_constantidx_6f4aea1d(parser)?;
    encode_fli_d(constantidx, rd, ctx)
}
fn parse_fli_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, constantidx) = parse_args_rd_constantidx_6f4aea1d(parser)?;
    encode_fli_h(constantidx, rd, ctx)
}
fn parse_fli_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, constantidx) = parse_args_rd_constantidx_6f4aea1d(parser)?;
    encode_fli_s(constantidx, rd, ctx)
}
fn parse_flt_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_x_op_D::FLT_D;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_4f61ca95(parser)?;
    encode_f_bin_x_type_d(rs2, rs1, rd, op, ctx)
}
fn parse_flt_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_x_op_H::FLT_H;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_4f61ca95(parser)?;
    encode_f_bin_x_type_h(rs2, rs1, rd, op, ctx)
}
fn parse_flt_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_op_x_S::FLT_S;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_4f61ca95(parser)?;
    encode_f_bin_type_x_s(rs2, rs1, rd, op, ctx)
}
fn parse_fltq_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_51e2ff6f(parser)?;
    encode_fltq_d(rs2, rs1, rd, ctx)
}
fn parse_fltq_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_51e2ff6f(parser)?;
    encode_fltq_h(rs2, rs1, rd, ctx)
}
fn parse_fltq_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_51e2ff6f(parser)?;
    encode_fltq_s(rs2, rs1, rd, ctx)
}
fn parse_flw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let width = 4;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_4ee51f90(parser)?;
    encode_load_fp(imm, rs1, rd, width, ctx)
}
fn parse_fmadd_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_D::FMADD_D;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_b86a3bdc(parser)?;
    encode_f_madd_type_d(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fmadd_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_H::FMADD_H;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_b86a3bdc(parser)?;
    encode_f_madd_type_h(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fmadd_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_S::FMADD_S;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_b86a3bdc(parser)?;
    encode_f_madd_type_s(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fmax_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_f_op_D::FMAX_D;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_5fa6234c(parser)?;
    encode_f_bin_f_type_d(rs2, rs1, rd, op, ctx)
}
fn parse_fmax_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_f_op_H::FMAX_H;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_5fa6234c(parser)?;
    encode_f_bin_f_type_h(rs2, rs1, rd, op, ctx)
}
fn parse_fmax_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_op_f_S::FMAX_S;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_5fa6234c(parser)?;
    encode_f_bin_type_f_s(rs2, rs1, rd, op, ctx)
}
fn parse_fmaxm_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_9cfcb551(parser)?;
    encode_fmaxm_d(rs2, rs1, rd, ctx)
}
fn parse_fmaxm_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_9cfcb551(parser)?;
    encode_fmaxm_h(rs2, rs1, rd, ctx)
}
fn parse_fmaxm_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_9cfcb551(parser)?;
    encode_fmaxm_s(rs2, rs1, rd, ctx)
}
fn parse_fmin_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_f_op_D::FMIN_D;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_5fa6234c(parser)?;
    encode_f_bin_f_type_d(rs2, rs1, rd, op, ctx)
}
fn parse_fmin_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_f_op_H::FMIN_H;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_5fa6234c(parser)?;
    encode_f_bin_f_type_h(rs2, rs1, rd, op, ctx)
}
fn parse_fmin_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_op_f_S::FMIN_S;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_5fa6234c(parser)?;
    encode_f_bin_type_f_s(rs2, rs1, rd, op, ctx)
}
fn parse_fminm_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_9cfcb551(parser)?;
    encode_fminm_d(rs2, rs1, rd, ctx)
}
fn parse_fminm_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_9cfcb551(parser)?;
    encode_fminm_h(rs2, rs1, rd, ctx)
}
fn parse_fminm_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_9cfcb551(parser)?;
    encode_fminm_s(rs2, rs1, rd, ctx)
}
fn parse_fmsub_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_D::FMSUB_D;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_b86a3bdc(parser)?;
    encode_f_madd_type_d(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fmsub_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_H::FMSUB_H;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_b86a3bdc(parser)?;
    encode_f_madd_type_h(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fmsub_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_S::FMSUB_S;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_b86a3bdc(parser)?;
    encode_f_madd_type_s(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fmul_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_D::FMUL_D;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_24c37419(parser)?;
    encode_f_bin_rm_type_d(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fmul_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_H::FMUL_H;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_24c37419(parser)?;
    encode_f_bin_rm_type_h(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fmul_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_S::FMUL_S;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_24c37419(parser)?;
    encode_f_bin_rm_type_s(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fmv_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_acbae58f(parser)?;
    encode_f_bin_f_type_d(rs, rs, rd, f_bin_f_op_D::FSGNJ_D, ctx)
}
fn parse_fmv_d_x(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_f_op_D::FMV_D_X;
    let (rd, rs1) = parse_args_rd_rs1_f204398b(parser)?;
    encode_f_un_f_type_d(rs1, rd, op, ctx)
}
fn parse_fmv_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_acbae58f(parser)?;
    encode_f_bin_f_type_h(rs, rs, rd, f_bin_f_op_H::FSGNJ_H, ctx)
}
fn parse_fmv_h_x(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_f_op_H::FMV_H_X;
    let (rd, rs1) = parse_args_rd_rs1_f204398b(parser)?;
    encode_f_un_f_type_h(rs1, rd, op, ctx)
}
fn parse_fmv_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_acbae58f(parser)?;
    encode_f_bin_type_f_s(rs, rs, rd, f_bin_op_f_S::FSGNJ_S, ctx)
}
fn parse_fmv_w_x(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_op_f_S::FMV_W_X;
    let (rd, rs1) = parse_args_rd_rs1_f204398b(parser)?;
    encode_f_un_type_f_s(rs1, rd, op, ctx)
}
fn parse_fmv_x_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_x_op_D::FMV_X_D;
    let (rd, rs1) = parse_args_rd_rs1_7483269e(parser)?;
    encode_f_un_x_type_d(rs1, rd, op, ctx)
}
fn parse_fmv_x_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_x_op_H::FMV_X_H;
    let (rd, rs1) = parse_args_rd_rs1_7483269e(parser)?;
    encode_f_un_x_type_h(rs1, rd, op, ctx)
}
fn parse_fmv_x_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_op_x_S::FMV_X_W;
    let (rd, rs1) = parse_args_rd_rs1_7483269e(parser)?;
    encode_f_un_type_x_s(rs1, rd, op, ctx)
}
fn parse_fmvh_x_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_04133c6f(parser)?;
    encode_fmvh_x_d(rs1, rd, ctx)
}
fn parse_fmvp_d_x(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_dfbb2157(parser)?;
    encode_fmvp_d_x(rs2, rs1, rd, ctx)
}
fn parse_fneg_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_acbae58f(parser)?;
    encode_f_bin_f_type_d(rs, rs, rd, f_bin_f_op_D::FSGNJN_D, ctx)
}
fn parse_fneg_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_acbae58f(parser)?;
    encode_f_bin_f_type_h(rs, rs, rd, f_bin_f_op_H::FSGNJN_H, ctx)
}
fn parse_fneg_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_acbae58f(parser)?;
    encode_f_bin_type_f_s(rs, rs, rd, f_bin_op_f_S::FSGNJN_S, ctx)
}
fn parse_fnmadd_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_D::FNMADD_D;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_b86a3bdc(parser)?;
    encode_f_madd_type_d(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fnmadd_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_H::FNMADD_H;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_b86a3bdc(parser)?;
    encode_f_madd_type_h(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fnmadd_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_S::FNMADD_S;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_b86a3bdc(parser)?;
    encode_f_madd_type_s(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fnmsub_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_D::FNMSUB_D;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_b86a3bdc(parser)?;
    encode_f_madd_type_d(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fnmsub_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_H::FNMSUB_H;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_b86a3bdc(parser)?;
    encode_f_madd_type_h(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_fnmsub_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_madd_op_S::FNMSUB_S;
    let (rd, rs1, rs2, rs3, rm) = parse_args_rd_rs1_rs2_rs3_rm_b86a3bdc(parser)?;
    encode_f_madd_type_s(rs3, rs2, rs1, rm, rd, op, ctx)
}
fn parse_frcsr(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rd = parse_args_rd_ca79dd03(parser)?;
    encode_csrreg(fcsr, x0, rd, csrop::CSRRS, ctx)
}
fn parse_frflags(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rd = parse_args_rd_ca79dd03(parser)?;
    encode_csrreg(fflags, x0, rd, csrop::CSRRS, ctx)
}
fn parse_fround_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_3b23622c(parser)?;
    encode_fround_d(rs1, rm, rd, ctx)
}
fn parse_fround_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_3b23622c(parser)?;
    encode_fround_h(rs1, rm, rd, ctx)
}
fn parse_fround_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_3b23622c(parser)?;
    encode_fround_s(rs1, rm, rd, ctx)
}
fn parse_froundnx_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_3b23622c(parser)?;
    encode_froundnx_d(rs1, rm, rd, ctx)
}
fn parse_froundnx_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_3b23622c(parser)?;
    encode_froundnx_h(rs1, rm, rd, ctx)
}
fn parse_froundnx_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_3b23622c(parser)?;
    encode_froundnx_s(rs1, rm, rd, ctx)
}
fn parse_frrm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rd = parse_args_rd_ca79dd03(parser)?;
    encode_csrreg(frm, x0, rd, csrop::CSRRS, ctx)
}
fn parse_fsb(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let width = 1;
    let (rs2, imm, rs1) = parse_args_rs2_imm_rs1_7520656e(parser)?;
    encode_store_fp(imm, rs2, rs1, width, ctx)
}
fn parse_fscsr_case0(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_6208a3e1(parser)?;
    encode_csrreg(fcsr, rs, rd, csrop::CSRRW, ctx)
}
fn parse_fscsr_case1(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rs = parse_args_rs_3854e33d(parser)?;
    encode_csrreg(fcsr, rs, x0, csrop::CSRRW, ctx)
}
fn parse_fscsr(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mut alternatives = Alternatives::default();
    if let Some(code) = alternatives.attempt(parser, |parser| parse_fscsr_case0(parser, ctx)) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(parser, |parser| parse_fscsr_case1(parser, ctx)) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_fsd(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let width = 8;
    let (rs2, imm, rs1) = parse_args_rs2_imm_rs1_7520656e(parser)?;
    encode_store_fp(imm, rs2, rs1, width, ctx)
}
fn parse_fsflags_case0(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_6208a3e1(parser)?;
    encode_csrreg(fflags, rs, rd, csrop::CSRRW, ctx)
}
fn parse_fsflags_case1(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rs = parse_args_rs_3854e33d(parser)?;
    encode_csrreg(fflags, rs, x0, csrop::CSRRW, ctx)
}
fn parse_fsflags(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mut alternatives = Alternatives::default();
    if let Some(code) = alternatives.attempt(parser, |parser| parse_fsflags_case0(parser, ctx)) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(parser, |parser| parse_fsflags_case1(parser, ctx)) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_fsflagsi_case0(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, imm) = parse_args_rd_imm_3fb31d75(parser)?;
    encode_csrimm(fflags, imm, rd, csrop::CSRRW, ctx)
}
fn parse_fsflagsi_case1(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let imm = parse_args_imm_a73595bb(parser)?;
    encode_csrimm(fflags, imm, x0, csrop::CSRRW, ctx)
}
fn parse_fsflagsi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mut alternatives = Alternatives::default();
    if let Some(code) = alternatives.attempt(parser, |parser| parse_fsflagsi_case0(parser, ctx)) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(parser, |parser| parse_fsflagsi_case1(parser, ctx)) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_fsgnj_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_f_op_D::FSGNJ_D;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_5fa6234c(parser)?;
    encode_f_bin_f_type_d(rs2, rs1, rd, op, ctx)
}
fn parse_fsgnj_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_f_op_H::FSGNJ_H;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_5fa6234c(parser)?;
    encode_f_bin_f_type_h(rs2, rs1, rd, op, ctx)
}
fn parse_fsgnj_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_op_f_S::FSGNJ_S;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_5fa6234c(parser)?;
    encode_f_bin_type_f_s(rs2, rs1, rd, op, ctx)
}
fn parse_fsgnjn_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_f_op_D::FSGNJN_D;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_5fa6234c(parser)?;
    encode_f_bin_f_type_d(rs2, rs1, rd, op, ctx)
}
fn parse_fsgnjn_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_f_op_H::FSGNJN_H;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_5fa6234c(parser)?;
    encode_f_bin_f_type_h(rs2, rs1, rd, op, ctx)
}
fn parse_fsgnjn_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_op_f_S::FSGNJN_S;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_5fa6234c(parser)?;
    encode_f_bin_type_f_s(rs2, rs1, rd, op, ctx)
}
fn parse_fsgnjx_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_f_op_D::FSGNJX_D;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_5fa6234c(parser)?;
    encode_f_bin_f_type_d(rs2, rs1, rd, op, ctx)
}
fn parse_fsgnjx_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_f_op_H::FSGNJX_H;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_5fa6234c(parser)?;
    encode_f_bin_f_type_h(rs2, rs1, rd, op, ctx)
}
fn parse_fsgnjx_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_op_f_S::FSGNJX_S;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_5fa6234c(parser)?;
    encode_f_bin_type_f_s(rs2, rs1, rd, op, ctx)
}
fn parse_fsh(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let width = 2;
    let (rs2, imm, rs1) = parse_args_rs2_imm_rs1_7520656e(parser)?;
    encode_store_fp(imm, rs2, rs1, width, ctx)
}
fn parse_fsqrt_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_ff_op_D::FSQRT_D;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_335d92d8(parser)?;
    encode_f_un_rm_ff_type_d(rs1, rm, rd, op, ctx)
}
fn parse_fsqrt_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_un_rm_ff_op_H::FSQRT_H;
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_335d92d8(parser)?;
    encode_f_un_rm_ff_type_h(rs1, rm, rd, op, ctx)
}
fn parse_fsqrt_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rm) = parse_args_rd_rs1_rm_335d92d8(parser)?;
    encode_f_un_rm_ff_type_s(rs1, rm, rd, f_un_rm_ff_op_S::FSQRT_S, ctx)
}
fn parse_fsrm_case0(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_6208a3e1(parser)?;
    encode_csrreg(frm, rs, rd, csrop::CSRRW, ctx)
}
fn parse_fsrm_case1(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rs = parse_args_rs_3854e33d(parser)?;
    encode_csrreg(frm, rs, x0, csrop::CSRRW, ctx)
}
fn parse_fsrm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mut alternatives = Alternatives::default();
    if let Some(code) = alternatives.attempt(parser, |parser| parse_fsrm_case0(parser, ctx)) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(parser, |parser| parse_fsrm_case1(parser, ctx)) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_fsrmi_case0(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, imm) = parse_args_rd_imm_3fb31d75(parser)?;
    encode_csrimm(frm, imm, rd, csrop::CSRRW, ctx)
}
fn parse_fsrmi_case1(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let imm = parse_args_imm_a73595bb(parser)?;
    encode_csrimm(frm, imm, x0, csrop::CSRRW, ctx)
}
fn parse_fsrmi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mut alternatives = Alternatives::default();
    if let Some(code) = alternatives.attempt(parser, |parser| parse_fsrmi_case0(parser, ctx)) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(parser, |parser| parse_fsrmi_case1(parser, ctx)) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_fsub_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_D::FSUB_D;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_24c37419(parser)?;
    encode_f_bin_rm_type_d(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fsub_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_H::FSUB_H;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_24c37419(parser)?;
    encode_f_bin_rm_type_h(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fsub_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = f_bin_rm_op_S::FSUB_S;
    let (rd, rs1, rs2, rm) = parse_args_rd_rs1_rs2_rm_24c37419(parser)?;
    encode_f_bin_rm_type_s(rs2, rs1, rm, rd, op, ctx)
}
fn parse_fsw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let width = 4;
    let (rs2, imm, rs1) = parse_args_rs2_imm_rs1_7520656e(parser)?;
    encode_store_fp(imm, rs2, rs1, width, ctx)
}
fn parse_hfence_gvma(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rs1, rs2) = parse_args_rs1_rs2_46939d4f(parser)?;
    encode_hfence_gvma(rs1, rs2, ctx)
}
fn parse_hfence_vvma(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rs1, rs2) = parse_args_rs1_rs2_46939d4f(parser)?;
    encode_hfence_vvma(rs1, rs2, ctx)
}
fn parse_hinval_gvma(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rs1, rs2) = parse_args_rs1_rs2_46939d4f(parser)?;
    encode_hinval_gvma(rs1, rs2, ctx)
}
fn parse_hinval_vvma(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rs1, rs2) = parse_args_rs1_rs2_46939d4f(parser)?;
    encode_hinval_vvma(rs1, rs2, ctx)
}
fn parse_hlv_b(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let op = hlvop::HLV;
    let width = 1;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlv_bu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let op = hlvop::HLV;
    let width = 1;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlv_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let op = hlvop::HLV;
    let width = 8;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlv_du(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let op = hlvop::HLV;
    let width = 8;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlv_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let op = hlvop::HLV;
    let width = 2;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlv_hu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let op = hlvop::HLV;
    let width = 2;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlv_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let op = hlvop::HLV;
    let width = 4;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlv_wu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let op = hlvop::HLV;
    let width = 4;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlvx_b(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let op = hlvop::HLVX;
    let width = 1;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlvx_bu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let op = hlvop::HLVX;
    let width = 1;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlvx_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let op = hlvop::HLVX;
    let width = 8;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlvx_du(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let op = hlvop::HLVX;
    let width = 8;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlvx_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let op = hlvop::HLVX;
    let width = 2;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlvx_hu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let op = hlvop::HLVX;
    let width = 2;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlvx_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let op = hlvop::HLVX;
    let width = 4;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hlvx_wu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let op = hlvop::HLVX;
    let width = 4;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_hlvtype(width, op, is_unsigned, rs1, rd, ctx)
}
fn parse_hsv_b(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let width = 1;
    let (rs2, rs1) = parse_args_rs2_rs1_e89edcc4(parser)?;
    encode_hsv(width, rs1, rs2, ctx)
}
fn parse_hsv_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let width = 8;
    let (rs2, rs1) = parse_args_rs2_rs1_e89edcc4(parser)?;
    encode_hsv(width, rs1, rs2, ctx)
}
fn parse_hsv_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let width = 2;
    let (rs2, rs1) = parse_args_rs2_rs1_e89edcc4(parser)?;
    encode_hsv(width, rs1, rs2, ctx)
}
fn parse_hsv_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let width = 4;
    let (rs2, rs1) = parse_args_rs2_rs1_e89edcc4(parser)?;
    encode_hsv(width, rs1, rs2, ctx)
}
fn parse_illegal(parser: &mut Parser) -> crate::Result<u32> {
    let s = parse_args_s_fe5320e1(parser)?;
    encode_illegal(s)
}
fn parse_j(parser: &mut Parser, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let imm = parse_args_imm_aceed4a0(parser, l)?;
    encode_jal(imm, x0)
}
fn parse_jal_case0(parser: &mut Parser) -> crate::Result<u32> {
    let (rd, imm) = parse_args_rd_imm_8a044d0a(parser)?;
    encode_jal(imm, rd)
}
fn parse_jal_case1(parser: &mut Parser, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let imm = parse_args_imm_aceed4a0(parser, l)?;
    encode_jal(imm, x1)
}
fn parse_jal(parser: &mut Parser, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {
    let mut alternatives = Alternatives::default();
    if let Some(code) = alternatives.attempt(parser, parse_jal_case0) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(parser, |parser| parse_jal_case1(parser, l)) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_jalr_case0(parser: &mut Parser) -> crate::Result<u32> {
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_2414fcc1(parser)?;
    encode_jalr(imm, rs1, rd)
}
fn parse_jalr_case1(parser: &mut Parser) -> crate::Result<u32> {
    let rs1 = parse_args_rs1_e7303f65(parser)?;
    encode_jalr(BitVector::<12>::new_safe(0b000000000000), rs1, x1)
}
fn parse_jalr_case2(parser: &mut Parser) -> crate::Result<u32> {
    let (imm, rs1) = parse_args_imm_rs1_c98db989(parser)?;
    encode_jalr(imm, rs1, x1)
}
fn parse_jalr_case3(parser: &mut Parser) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_jalr(BitVector::<12>::new_safe(0b000000000000), rs1, rd)
}
fn parse_jalr(parser: &mut Parser) -> crate::Result<u32> {
    let mut alternatives = Alternatives::default();
    if let Some(code) = alternatives.attempt(parser, parse_jalr_case0) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(parser, parse_jalr_case1) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(parser, parse_jalr_case2) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(parser, parse_jalr_case3) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_jr_case0(parser: &mut Parser) -> crate::Result<u32> {
    let (imm, rs1) = parse_args_imm_rs1_c98db989(parser)?;
    encode_jalr(imm, rs1, x0)
}
fn parse_jr_case1(parser: &mut Parser) -> crate::Result<u32> {
    let rs1 = parse_args_rs1_e7303f65(parser)?;
    encode_jalr(BitVector::<12>::new_safe(0b000000000000), rs1, x0)
}
fn parse_jr(parser: &mut Parser) -> crate::Result<u32> {
    let mut alternatives = Alternatives::default();
    if let Some(code) = alternatives.attempt(parser, parse_jr_case0) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(parser, parse_jr_case1) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_lb(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let width = 1;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_2414fcc1(parser)?;
    encode_load(imm, rs1, rd, is_unsigned, width, ctx)
}
fn parse_lbu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let width = 1;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_2414fcc1(parser)?;
    encode_load(imm, rs1, rd, is_unsigned, width, ctx)
}
fn parse_ld(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let width = 8;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_2414fcc1(parser)?;
    encode_load(imm, rs1, rd, is_unsigned, width, ctx)
}
fn parse_ldu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let width = 8;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_2414fcc1(parser)?;
    encode_load(imm, rs1, rd, is_unsigned, width, ctx)
}
fn parse_lh(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let width = 2;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_2414fcc1(parser)?;
    encode_load(imm, rs1, rd, is_unsigned, width, ctx)
}
fn parse_lhu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let width = 2;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_2414fcc1(parser)?;
    encode_load(imm, rs1, rd, is_unsigned, width, ctx)
}
fn parse_lpad(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let lpl = parse_args_lpl_3aab3a89(parser)?;
    encode_lpad(lpl, ctx)
}
fn parse_lr_b(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 1;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_b_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 1;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_b_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 1;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_b_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 1;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 8;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_d_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 8;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_d_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 8;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_d_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 8;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 2;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_h_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 2;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_h_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 2;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_h_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 2;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 4;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_w_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 4;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_w_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 4;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lr_w_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 4;
    let (rd, rs1) = parse_args_rd_rs1_84977612(parser)?;
    encode_loadres(aq, rl, rs1, width, rd, ctx)
}
fn parse_lui(parser: &mut Parser) -> crate::Result<u32> {
    let op = uop::LUI;
    let (rd, imm) = parse_args_rd_imm_b91a2ed2(parser)?;
    encode_utype(imm, rd, op)
}
fn parse_lw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let width = 4;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_2414fcc1(parser)?;
    encode_load(imm, rs1, rd, is_unsigned, width, ctx)
}
fn parse_lwu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let width = 4;
    let (rd, imm, rs1) = parse_args_rd_imm_rs1_2414fcc1(parser)?;
    encode_load(imm, rs1, rd, is_unsigned, width, ctx)
}
fn parse_lxb(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_UNSCALED;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxbu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_UNSCALED;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxd(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_UNSCALED;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxdu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_UNSCALED;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxh(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_UNSCALED;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxhu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_UNSCALED;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxsb(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_SCALED;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxsbu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_SCALED;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxsd(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_SCALED;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxsdu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_SCALED;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxsh(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_SCALED;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxshu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_SCALED;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxsuwb(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_SCALED_UW;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxsuwbu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_SCALED_UW;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxsuwd(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_SCALED_UW;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxsuwdu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_SCALED_UW;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxsuwh(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_SCALED_UW;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxsuwhu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_SCALED_UW;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxsuww(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_SCALED_UW;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxsuwwu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_SCALED_UW;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxsw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_SCALED;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxswu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_SCALED;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let mode = zilx_mode::ZILX_UNSCALED;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_lxwu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let mode = zilx_mode::ZILX_UNSCALED;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_004f032e(parser)?;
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
fn parse_max(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbb::MAX;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zbb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_maxu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbb::MAXU;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zbb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_min(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbb::MIN;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zbb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_minu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbb::MINU;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zbb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_mop_r_0(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b00000);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_1(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b00001);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_10(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b01010);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_11(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b01011);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_12(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b01100);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_13(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b01101);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_14(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b01110);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_15(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b01111);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_16(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b10000);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_17(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b10001);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_18(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b10010);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_19(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b10011);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_2(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b00010);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_20(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b10100);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_21(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b10101);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_22(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b10110);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_23(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b10111);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_24(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b11000);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_25(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b11001);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_26(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b11010);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_27(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b11011);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_28(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b11100);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_29(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b11101);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_3(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b00011);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_30(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b11110);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_31(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b11111);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_4(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b00100);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_5(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b00101);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_6(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b00110);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_7(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b00111);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_8(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b01000);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_r_9(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<5>::new(0b01001);
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zimop_mop_r(mop, rs1, rd, ctx)
}
fn parse_mop_rr_0(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b000);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zimop_mop_rr(mop, rs2, rs1, rd, ctx)
}
fn parse_mop_rr_1(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b001);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zimop_mop_rr(mop, rs2, rs1, rd, ctx)
}
fn parse_mop_rr_2(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b010);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zimop_mop_rr(mop, rs2, rs1, rd, ctx)
}
fn parse_mop_rr_3(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b011);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zimop_mop_rr(mop, rs2, rs1, rd, ctx)
}
fn parse_mop_rr_4(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b100);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zimop_mop_rr(mop, rs2, rs1, rd, ctx)
}
fn parse_mop_rr_5(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b101);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zimop_mop_rr(mop, rs2, rs1, rd, ctx)
}
fn parse_mop_rr_6(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b110);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zimop_mop_rr(mop, rs2, rs1, rd, ctx)
}
fn parse_mop_rr_7(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = BitVector::<3>::new(0b111);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zimop_mop_rr(mop, rs2, rs1, rd, ctx)
}
fn parse_mret() -> crate::Result<u32> {
    encode_mret()
}
fn parse_mul(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mul_op = mul_op {
        result_part: VectorHalf::Low,
        signed_rs1: Signedness::Signed,
        signed_rs2: Signedness::Signed,
    };
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_mul(rs2, rs1, rd, mul_op, ctx)
}
fn parse_mulh(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mul_op = mul_op {
        result_part: VectorHalf::High,
        signed_rs1: Signedness::Signed,
        signed_rs2: Signedness::Signed,
    };
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_mul(rs2, rs1, rd, mul_op, ctx)
}
fn parse_mulhsu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mul_op = mul_op {
        result_part: VectorHalf::High,
        signed_rs1: Signedness::Signed,
        signed_rs2: Signedness::Unsigned,
    };
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_mul(rs2, rs1, rd, mul_op, ctx)
}
fn parse_mulhu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mul_op = mul_op {
        result_part: VectorHalf::High,
        signed_rs1: Signedness::Unsigned,
        signed_rs2: Signedness::Unsigned,
    };
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_mul(rs2, rs1, rd, mul_op, ctx)
}
fn parse_mulw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_mulw(rs2, rs1, rd, ctx)
}
fn parse_mv(parser: &mut Parser) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_6208a3e1(parser)?;
    encode_itype(BitVector::<12>::new_safe(0b000000000000), rs, rd, iop::ADDI)
}
fn parse_neg(parser: &mut Parser) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_6208a3e1(parser)?;
    encode_rtype(rs, x0, rd, rop::SUB)
}
fn parse_negw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_6208a3e1(parser)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_rtypew(rs, x0, rd, ropw::SUBW, ctx)
}
fn parse_nop() -> crate::Result<u32> {
    encode_itype(BitVector::<12>::new_safe(0b000000000000), x0, x0, iop::ADDI)
}
fn parse_not(parser: &mut Parser) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_6208a3e1(parser)?;
    encode_itype(BitVector::<12>::new_safe(0b111111111111), rs, rd, iop::XORI)
}
fn parse_ntl_all(ctx: &Context) -> crate::Result<u32> {
    let op = ntl_type::NTL_ALL;
    encode_ntl(op, ctx)
}
fn parse_ntl_p1(ctx: &Context) -> crate::Result<u32> {
    let op = ntl_type::NTL_P1;
    encode_ntl(op, ctx)
}
fn parse_ntl_pall(ctx: &Context) -> crate::Result<u32> {
    let op = ntl_type::NTL_PALL;
    encode_ntl(op, ctx)
}
fn parse_ntl_s1(ctx: &Context) -> crate::Result<u32> {
    let op = ntl_type::NTL_S1;
    encode_ntl(op, ctx)
}
fn parse_or(parser: &mut Parser) -> crate::Result<u32> {
    let op = rop::OR;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_rtype(rs2, rs1, rd, op)
}
fn parse_orc_b(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_orcb(rs1, rd, ctx)
}
fn parse_ori(parser: &mut Parser) -> crate::Result<u32> {
    let op = iop::ORI;
    let (rd, rs1, imm) = parse_args_rd_rs1_imm_1c80fe56(parser)?;
    encode_itype(imm, rs1, rd, op)
}
fn parse_orn(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbb::ORN;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zbb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_pack(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbkb::PACK;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zbkb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_packh(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbkb::PACKH;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zbkb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_packw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zbkb_packw(rs2, rs1, rd, ctx)
}
fn parse_pause(ctx: &Context) -> crate::Result<u32> {
    encode_pause(ctx)
}
fn parse_prefetch_i(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let cbop = cbop_zicbop::PREFETCH_I;
    let (offset, rs1) = parse_args_offset_rs1_60608d3a(parser)?;
    encode_zicbop(cbop, rs1, offset, ctx)
}
fn parse_prefetch_r(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let cbop = cbop_zicbop::PREFETCH_R;
    let (offset, rs1) = parse_args_offset_rs1_60608d3a(parser)?;
    encode_zicbop(cbop, rs1, offset, ctx)
}
fn parse_prefetch_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let cbop = cbop_zicbop::PREFETCH_W;
    let (offset, rs1) = parse_args_offset_rs1_60608d3a(parser)?;
    encode_zicbop(cbop, rs1, offset, ctx)
}
fn parse_rdcycle(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rd = parse_args_rd_ca79dd03(parser)?;
    encode_csrreg(cycle, x0, rd, csrop::CSRRS, ctx)
}
fn parse_rdcycleh(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rd = parse_args_rd_ca79dd03(parser)?;
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }

    encode_csrreg(cycleh, x0, rd, csrop::CSRRS, ctx)
}
fn parse_rdinstret(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rd = parse_args_rd_ca79dd03(parser)?;
    encode_csrreg(instret, x0, rd, csrop::CSRRS, ctx)
}
fn parse_rdinstreth(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rd = parse_args_rd_ca79dd03(parser)?;
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }

    encode_csrreg(instreth, x0, rd, csrop::CSRRS, ctx)
}
fn parse_rdtime(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rd = parse_args_rd_ca79dd03(parser)?;
    encode_csrreg(time, x0, rd, csrop::CSRRS, ctx)
}
fn parse_rdtimeh(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rd = parse_args_rd_ca79dd03(parser)?;
    if !(ctx.is_32bit()) {
        return err!("requires 32-bit mode (the context is 64-bit)");
    }

    encode_csrreg(timeh, x0, rd, csrop::CSRRS, ctx)
}
fn parse_rem(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_rem(rs2, rs1, rd, is_unsigned, ctx)
}
fn parse_remu(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_rem(rs2, rs1, rd, is_unsigned, ctx)
}
fn parse_remuw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = true;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_remw(rs2, rs1, rd, is_unsigned, ctx)
}
fn parse_remw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let is_unsigned = false;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_remw(rs2, rs1, rd, is_unsigned, ctx)
}
fn parse_ret() -> crate::Result<u32> {
    encode_jalr(BitVector::<12>::new_safe(0b000000000000), x1, x0)
}
fn parse_rev8(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_rev8(rs1, rd, ctx)
}
fn parse_rol(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbb::ROL;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zbb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_rolw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = bropw_zbb::ROLW;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zbb_rtypew(rs2, rs1, rd, op, ctx)
}
fn parse_ror(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbb::ROR;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zbb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_rori(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_79e330b7(parser)?;
    encode_rori(shamt, rs1, rd, ctx)
}
fn parse_roriw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_c8f51dc1(parser)?;
    encode_roriw(shamt, rs1, rd, ctx)
}
fn parse_rorw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = bropw_zbb::RORW;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zbb_rtypew(rs2, rs1, rd, op, ctx)
}
fn parse_sb(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let width = 1;
    let (rs2, imm, rs1) = parse_args_rs2_imm_rs1_fe6a55e6(parser)?;
    encode_store(imm, rs2, rs1, width, ctx)
}
fn parse_sc_b(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_b_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_b_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_b_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_d_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_d_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_d_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_h_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_h_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_h_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_w_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_w_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sc_w_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    encode_storecon(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sd(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let width = 8;
    let (rs2, imm, rs1) = parse_args_rs2_imm_rs1_fe6a55e6(parser)?;
    encode_store(imm, rs2, rs1, width, ctx)
}
fn parse_seqz(parser: &mut Parser) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_6208a3e1(parser)?;
    encode_itype(
        BitVector::<12>::new_safe(0b000000000001),
        rs,
        rd,
        iop::SLTIU,
    )
}
fn parse_sext_b(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = extop_zbb::SEXTB;
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zbb_extop(rs1, rd, op, ctx)
}
fn parse_sext_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = extop_zbb::SEXTH;
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zbb_extop(rs1, rd, op, ctx)
}
fn parse_sext_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_addiw(BitVector::<12>::new_safe(0b000000000000), rs1, rd, ctx)
}
fn parse_sfence_inval_ir(ctx: &Context) -> crate::Result<u32> {
    encode_sfence_inval_ir(ctx)
}
fn parse_sfence_vma(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rs1, rs2) = parse_args_rs1_rs2_46939d4f(parser)?;
    encode_sfence_vma(rs1, rs2, ctx)
}
fn parse_sfence_w_inval(ctx: &Context) -> crate::Result<u32> {
    encode_sfence_w_inval(ctx)
}
fn parse_sgt(parser: &mut Parser) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_rtype(rs1, rs2, rd, rop::SLT)
}
fn parse_sgtu(parser: &mut Parser) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_rtype(rs1, rs2, rd, rop::SLTU)
}
fn parse_sgtz(parser: &mut Parser) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_6208a3e1(parser)?;
    encode_rtype(rs, x0, rd, rop::SLT)
}
fn parse_sh(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let width = 2;
    let (rs2, imm, rs1) = parse_args_rs2_imm_rs1_fe6a55e6(parser)?;
    encode_store(imm, rs2, rs1, width, ctx)
}
fn parse_sh1add(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let shamt = BitVector::<2>::new(0b01);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zba_rtype(rs2, rs1, rd, shamt, ctx)
}
fn parse_sh1add_uw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let shamt = BitVector::<2>::new(0b01);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zba_rtypeuw(rs2, rs1, rd, shamt, ctx)
}
fn parse_sh2add(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let shamt = BitVector::<2>::new(0b10);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zba_rtype(rs2, rs1, rd, shamt, ctx)
}
fn parse_sh2add_uw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let shamt = BitVector::<2>::new(0b10);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zba_rtypeuw(rs2, rs1, rd, shamt, ctx)
}
fn parse_sh3add(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let shamt = BitVector::<2>::new(0b11);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zba_rtype(rs2, rs1, rd, shamt, ctx)
}
fn parse_sh3add_uw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let shamt = BitVector::<2>::new(0b11);
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zba_rtypeuw(rs2, rs1, rd, shamt, ctx)
}
fn parse_sha256sig0(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_sha256sig0(rs1, rd, ctx)
}
fn parse_sha256sig1(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_sha256sig1(rs1, rd, ctx)
}
fn parse_sha256sum0(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_sha256sum0(rs1, rd, ctx)
}
fn parse_sha256sum1(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_sha256sum1(rs1, rd, ctx)
}
fn parse_sha512sig0(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_sha512sig0(rs1, rd, ctx)
}
fn parse_sha512sig0h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_sha512sig0h(rs2, rs1, rd, ctx)
}
fn parse_sha512sig0l(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_sha512sig0l(rs2, rs1, rd, ctx)
}
fn parse_sha512sig1(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_sha512sig1(rs1, rd, ctx)
}
fn parse_sha512sig1h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_sha512sig1h(rs2, rs1, rd, ctx)
}
fn parse_sha512sig1l(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_sha512sig1l(rs2, rs1, rd, ctx)
}
fn parse_sha512sum0(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_sha512sum0(rs1, rd, ctx)
}
fn parse_sha512sum0r(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_sha512sum0r(rs2, rs1, rd, ctx)
}
fn parse_sha512sum1(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_sha512sum1(rs1, rd, ctx)
}
fn parse_sha512sum1r(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_sha512sum1r(rs2, rs1, rd, ctx)
}
fn parse_sinval_vma(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rs1, rs2) = parse_args_rs1_rs2_46939d4f(parser)?;
    encode_sinval_vma(rs1, rs2, ctx)
}
fn parse_sll(parser: &mut Parser) -> crate::Result<u32> {
    let op = rop::SLL;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_rtype(rs2, rs1, rd, op)
}
fn parse_slli(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = sop::SLLI;
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_79e330b7(parser)?;
    encode_shiftiop(shamt, rs1, rd, op, ctx)
}
fn parse_slli_uw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_79e330b7(parser)?;
    encode_slliuw(shamt, rs1, rd, ctx)
}
fn parse_slliw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = sopw::SLLIW;
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_c8f51dc1(parser)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_shiftiwop(shamt, rs1, rd, op, ctx)
}
fn parse_sllw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = ropw::SLLW;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_rtypew(rs2, rs1, rd, op, ctx)
}
fn parse_slt(parser: &mut Parser) -> crate::Result<u32> {
    let op = rop::SLT;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_rtype(rs2, rs1, rd, op)
}
fn parse_slti(parser: &mut Parser) -> crate::Result<u32> {
    let op = iop::SLTI;
    let (rd, rs1, imm) = parse_args_rd_rs1_imm_1c80fe56(parser)?;
    encode_itype(imm, rs1, rd, op)
}
fn parse_sltiu(parser: &mut Parser) -> crate::Result<u32> {
    let op = iop::SLTIU;
    let (rd, rs1, imm) = parse_args_rd_rs1_imm_1c80fe56(parser)?;
    encode_itype(imm, rs1, rd, op)
}
fn parse_sltu(parser: &mut Parser) -> crate::Result<u32> {
    let op = rop::SLTU;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_rtype(rs2, rs1, rd, op)
}
fn parse_sltz(parser: &mut Parser) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_6208a3e1(parser)?;
    encode_rtype(x0, rs, rd, rop::SLT)
}
fn parse_sm3p0(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_sm3p0(rs1, rd, ctx)
}
fn parse_sm3p1(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_sm3p1(rs1, rd, ctx)
}
fn parse_sm4ed(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2, bs) = parse_args_rd_rs1_rs2_bs_84afafa3(parser)?;
    encode_sm4ed(bs, rs2, rs1, rd, ctx)
}
fn parse_sm4ks(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2, bs) = parse_args_rd_rs1_rs2_bs_84afafa3(parser)?;
    encode_sm4ks(bs, rs2, rs1, rd, ctx)
}
fn parse_snez(parser: &mut Parser) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_6208a3e1(parser)?;
    encode_rtype(rs, x0, rd, rop::SLTU)
}
fn parse_sra(parser: &mut Parser) -> crate::Result<u32> {
    let op = rop::SRA;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_rtype(rs2, rs1, rd, op)
}
fn parse_srai(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = sop::SRAI;
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_79e330b7(parser)?;
    encode_shiftiop(shamt, rs1, rd, op, ctx)
}
fn parse_sraiw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = sopw::SRAIW;
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_c8f51dc1(parser)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_shiftiwop(shamt, rs1, rd, op, ctx)
}
fn parse_sraw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = ropw::SRAW;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_rtypew(rs2, rs1, rd, op, ctx)
}
fn parse_sret() -> crate::Result<u32> {
    encode_sret()
}
fn parse_srl(parser: &mut Parser) -> crate::Result<u32> {
    let op = rop::SRL;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_rtype(rs2, rs1, rd, op)
}
fn parse_srli(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = sop::SRLI;
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_79e330b7(parser)?;
    encode_shiftiop(shamt, rs1, rd, op, ctx)
}
fn parse_srliw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = sopw::SRLIW;
    let (rd, rs1, shamt) = parse_args_rd_rs1_shamt_c8f51dc1(parser)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_shiftiwop(shamt, rs1, rd, op, ctx)
}
fn parse_srlw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = ropw::SRLW;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_rtypew(rs2, rs1, rd, op, ctx)
}
fn parse_ssamoswap_b(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_b_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_b_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_b_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 1;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_d(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_d_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_d_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_d_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 8;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_h_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_h_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_h_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 2;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_w_aq(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = false;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_w_aqrl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = true;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_ssamoswap_w_rl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let aq = false;
    let rl = true;
    let width = 4;
    let (rd, rs2, rs1) = parse_args_rd_rs2_rs1_f5f311ce(parser)?;
    if !((width == 4) || (width == 8)) {
        return err!("argument `width` must be 4 or 8");
    }

    encode_ssamoswap(aq, rl, rs2, rs1, width, rd, ctx)
}
fn parse_sspopchk(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rs1 = parse_args_rs1_e7303f65(parser)?;
    encode_sspopchk(rs1, ctx)
}
fn parse_sspush(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rs2 = parse_args_rs2_550f771d(parser)?;
    encode_sspush(rs2, ctx)
}
fn parse_ssrdp(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let rd = parse_args_rd_ca79dd03(parser)?;
    encode_ssrdp(rd, ctx)
}
fn parse_sub(parser: &mut Parser) -> crate::Result<u32> {
    let op = rop::SUB;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_rtype(rs2, rs1, rd, op)
}
fn parse_subw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = ropw::SUBW;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }

    encode_rtypew(rs2, rs1, rd, op, ctx)
}
fn parse_sw(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let width = 4;
    let (rs2, imm, rs1) = parse_args_rs2_imm_rs1_fe6a55e6(parser)?;
    encode_store(imm, rs2, rs1, width, ctx)
}
fn parse_unimp(ctx: &Context) -> crate::Result<u32> {
    encode_csrreg(cycle, x0, x0, csrop::CSRRW, ctx)
}
fn parse_unzip(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_unzip(rs1, rd, ctx)
}
fn parse_vaadd_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VAADD;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vaadd_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VAADD;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vaaddu_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VAADDU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vaaddu_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VAADDU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vabd_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvabd_vabd_func6::VABD;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_zvabd_vv(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vabd_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvabd_vabd_func6::VABD;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_zvabd_vx(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vabdu_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvabd_vabd_func6::VABDU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_zvabd_vv(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vabdu_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvabd_vabd_func6::VABDU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_zvabd_vx(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vabs_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_zvabd_vx(zvabd_vabd_func6::VABD, vm, vs2, x0, vd, ctx)
}
fn parse_vadc_vim(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vimsfunct6::VIMS_VADC;
    let (vd, vs2, simm) = parse_args_vd_vs2_simm_979d819e(parser)?;
    encode_vimstype(funct6, vs2, simm, vd, ctx)
}
fn parse_vadc_vvm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvmsfunct6::VVMS_VADC;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_5af518e9(parser)?;
    encode_vvmstype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vadc_vxm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxmsfunct6::VXMS_VADC;
    let (vd, vs2, rs1) = parse_args_vd_vs2_rs1_51e5dc29(parser)?;
    encode_vxmstype(funct6, vs2, rs1, vd, ctx)
}
fn parse_vadd_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VADD;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_9f5b0b6a(parser)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vadd_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VADD;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vadd_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VADD;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vaesdf_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vaesdf_funct6::ZVK_VAESDF_VS;
    let (vd, vs2) = parse_args_vd_vs2_d682cb3f(parser)?;
    encode_vaesdf(funct6, vs2, vd, ctx)
}
fn parse_vaesdf_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vaesdf_funct6::ZVK_VAESDF_VV;
    let (vd, vs2) = parse_args_vd_vs2_d682cb3f(parser)?;
    encode_vaesdf(funct6, vs2, vd, ctx)
}
fn parse_vaesdm_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vaesdm_funct6::ZVK_VAESDM_VS;
    let (vd, vs2) = parse_args_vd_vs2_d682cb3f(parser)?;
    encode_vaesdm(funct6, vs2, vd, ctx)
}
fn parse_vaesdm_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vaesdm_funct6::ZVK_VAESDM_VV;
    let (vd, vs2) = parse_args_vd_vs2_d682cb3f(parser)?;
    encode_vaesdm(funct6, vs2, vd, ctx)
}
fn parse_vaesef_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vaesef_funct6::ZVK_VAESEF_VS;
    let (vd, vs2) = parse_args_vd_vs2_d682cb3f(parser)?;
    encode_vaesef(funct6, vs2, vd, ctx)
}
fn parse_vaesef_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vaesef_funct6::ZVK_VAESEF_VV;
    let (vd, vs2) = parse_args_vd_vs2_d682cb3f(parser)?;
    encode_vaesef(funct6, vs2, vd, ctx)
}
fn parse_vaesem_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vaesem_funct6::ZVK_VAESEM_VS;
    let (vd, vs2) = parse_args_vd_vs2_d682cb3f(parser)?;
    encode_vaesem(funct6, vs2, vd, ctx)
}
fn parse_vaesem_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vaesem_funct6::ZVK_VAESEM_VV;
    let (vd, vs2) = parse_args_vd_vs2_d682cb3f(parser)?;
    encode_vaesem(funct6, vs2, vd, ctx)
}
fn parse_vaeskf1_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, rnd) = parse_args_vd_vs2_rnd_174e71b7(parser)?;
    encode_vaeskf1_vi(vs2, rnd, vd, ctx)
}
fn parse_vaeskf2_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, rnd) = parse_args_vd_vs2_rnd_174e71b7(parser)?;
    encode_vaeskf2_vi(vs2, rnd, vd, ctx)
}
fn parse_vaesz_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2) = parse_args_vd_vs2_d682cb3f(parser)?;
    encode_vaesz_vs(vs2, vd, ctx)
}
fn parse_vand_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VAND;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_9f5b0b6a(parser)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vand_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VAND;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vand_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VAND;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vandn_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vandn_vv(vm, vs1, vs2, vd, ctx)
}
fn parse_vandn_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vandn_vx(vm, vs2, rs1, vd, ctx)
}
fn parse_vasub_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VASUB;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vasub_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VASUB;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vasubu_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VASUBU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vasubu_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VASUBU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vbrev_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vbrev_v(vm, vs2, vd, ctx)
}
fn parse_vbrev8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vbrev8_v(vm, vs2, vd, ctx)
}
fn parse_vclmul_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vclmul_vv(vm, vs2, vs1, vd, ctx)
}
fn parse_vclmul_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vclmul_vx(vm, vs2, rs1, vd, ctx)
}
fn parse_vclmulh_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vclmulh_vv(vm, vs2, vs1, vd, ctx)
}
fn parse_vclmulh_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vclmulh_vx(vm, vs2, rs1, vd, ctx)
}
fn parse_vclz_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vclz_v(vm, vs2, vd, ctx)
}
fn parse_vcompress_vm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2b7a91a7(parser)?;
    encode_mvvcompress(vs2, vs1, vd, ctx)
}
fn parse_vcpop_m(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, vs2, vm) = parse_args_rd_vs2_vm_8faadf27(parser)?;
    encode_vcpop_m(vm, vs2, rd, ctx)
}
fn parse_vcpop_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vcpop_v(vm, vs2, vd, ctx)
}
fn parse_vctz_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vctz_v(vm, vs2, vd, ctx)
}
fn parse_vdiv_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VDIV;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vdiv_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VDIV;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vdivu_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VDIVU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vdivu_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VDIVU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfabs_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs, vm) = parse_args_vd_vs_vm_84d93fd5(parser)?;
    encode_fvvtype(fvvfunct6::FVV_VSGNJX, vm, vs, vs, vd, ctx)
}
fn parse_vfadd_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VADD;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfadd_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvfunct6::FVV_VADD;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfclass_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfunary1 = vfunary1::FVV_VCLASS;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfunary1(vm, vs2, vfunary1, vd, ctx)
}
fn parse_vfcvt_f_x_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfunary0 = vfunary0::FV_CVT_F_X;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfunary0(vm, vs2, vfunary0, vd, ctx)
}
fn parse_vfcvt_f_xu_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfunary0 = vfunary0::FV_CVT_F_XU;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfunary0(vm, vs2, vfunary0, vd, ctx)
}
fn parse_vfcvt_rtz_x_f_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfunary0 = vfunary0::FV_CVT_RTZ_X_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfunary0(vm, vs2, vfunary0, vd, ctx)
}
fn parse_vfcvt_rtz_xu_f_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfunary0 = vfunary0::FV_CVT_RTZ_XU_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfunary0(vm, vs2, vfunary0, vd, ctx)
}
fn parse_vfcvt_x_f_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfunary0 = vfunary0::FV_CVT_X_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfunary0(vm, vs2, vfunary0, vd, ctx)
}
fn parse_vfcvt_xu_f_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfunary0 = vfunary0::FV_CVT_XU_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfunary0(vm, vs2, vfunary0, vd, ctx)
}
fn parse_vfdiv_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VDIV;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfdiv_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvfunct6::FVV_VDIV;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfirst_m(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, vs2, vm) = parse_args_rd_vs2_vm_8faadf27(parser)?;
    encode_vfirst_m(vm, vs2, rd, ctx)
}
fn parse_vfmacc_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmafunct6::VF_VMACC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_22595415(parser)?;
    encode_fvfmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfmacc_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmafunct6::FVV_VMACC;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_3ab9f14d(parser)?;
    encode_fvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfmadd_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmafunct6::VF_VMADD;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_22595415(parser)?;
    encode_fvfmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfmadd_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmafunct6::FVV_VMADD;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_3ab9f14d(parser)?;
    encode_fvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfmax_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VMAX;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfmax_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvfunct6::FVV_VMAX;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfmerge_vfm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, rs1) = parse_args_vd_vs2_rs1_c9614039(parser)?;
    encode_vfmerge(vs2, rs1, vd, ctx)
}
fn parse_vfmin_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VMIN;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfmin_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvfunct6::FVV_VMIN;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfmsac_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmafunct6::VF_VMSAC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_22595415(parser)?;
    encode_fvfmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfmsac_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmafunct6::FVV_VMSAC;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_3ab9f14d(parser)?;
    encode_fvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfmsub_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmafunct6::VF_VMSUB;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_22595415(parser)?;
    encode_fvfmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfmsub_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmafunct6::FVV_VMSUB;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_3ab9f14d(parser)?;
    encode_fvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfmul_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VMUL;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfmul_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvfunct6::FVV_VMUL;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfmv_f_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, vs2) = parse_args_rd_vs2_a946be07(parser)?;
    encode_vfmvfs(vs2, rd, ctx)
}
fn parse_vfmv_s_f(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, rs1) = parse_args_vd_rs1_a316f36f(parser)?;
    encode_vfmvsf(rs1, vd, ctx)
}
fn parse_vfmv_v_f(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, rs1) = parse_args_vd_rs1_a316f36f(parser)?;
    encode_vfmv(rs1, vd, ctx)
}
fn parse_vfncvt_f_f_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfnunary0 = vfnunary0::FNV_CVT_F_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfnunary0(vm, vs2, vfnunary0, vd, ctx)
}
fn parse_vfncvt_f_x_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfnunary0 = vfnunary0::FNV_CVT_F_X;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfnunary0(vm, vs2, vfnunary0, vd, ctx)
}
fn parse_vfncvt_f_xu_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfnunary0 = vfnunary0::FNV_CVT_F_XU;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfnunary0(vm, vs2, vfnunary0, vd, ctx)
}
fn parse_vfncvt_rod_f_f_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfnunary0 = vfnunary0::FNV_CVT_ROD_F_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfnunary0(vm, vs2, vfnunary0, vd, ctx)
}
fn parse_vfncvt_rtz_x_f_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfnunary0 = vfnunary0::FNV_CVT_RTZ_X_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfnunary0(vm, vs2, vfnunary0, vd, ctx)
}
fn parse_vfncvt_rtz_xu_f_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfnunary0 = vfnunary0::FNV_CVT_RTZ_XU_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfnunary0(vm, vs2, vfnunary0, vd, ctx)
}
fn parse_vfncvt_x_f_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfnunary0 = vfnunary0::FNV_CVT_X_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfnunary0(vm, vs2, vfnunary0, vd, ctx)
}
fn parse_vfncvt_xu_f_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfnunary0 = vfnunary0::FNV_CVT_XU_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfnunary0(vm, vs2, vfnunary0, vd, ctx)
}
fn parse_vfncvtbf16_f_f_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfncvtbf16_f_f_w(vm, vs2, vd, ctx)
}
fn parse_vfneg_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs, vm) = parse_args_vd_vs_vm_84d93fd5(parser)?;
    encode_fvvtype(fvvfunct6::FVV_VSGNJN, vm, vs, vs, vd, ctx)
}
fn parse_vfnmacc_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmafunct6::VF_VNMACC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_22595415(parser)?;
    encode_fvfmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfnmacc_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmafunct6::FVV_VNMACC;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_3ab9f14d(parser)?;
    encode_fvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfnmadd_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmafunct6::VF_VNMADD;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_22595415(parser)?;
    encode_fvfmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfnmadd_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmafunct6::FVV_VNMADD;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_3ab9f14d(parser)?;
    encode_fvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfnmsac_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmafunct6::VF_VNMSAC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_22595415(parser)?;
    encode_fvfmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfnmsac_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmafunct6::FVV_VNMSAC;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_3ab9f14d(parser)?;
    encode_fvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfnmsub_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmafunct6::VF_VNMSUB;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_22595415(parser)?;
    encode_fvfmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfnmsub_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmafunct6::FVV_VNMSUB;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_3ab9f14d(parser)?;
    encode_fvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfrdiv_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VRDIV;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfrec7_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfunary1 = vfunary1::FVV_VREC7;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfunary1(vm, vs2, vfunary1, vd, ctx)
}
fn parse_vfredmax_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rfvvfunct6::FVV_VFREDMAX;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_rfvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfredmin_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rfvvfunct6::FVV_VFREDMIN;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_rfvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfredosum_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rfvvfunct6::FVV_VFREDOSUM;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_rfvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfredusum_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rfvvfunct6::FVV_VFREDUSUM;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_rfvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfrsqrt7_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfunary1 = vfunary1::FVV_VRSQRT7;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfunary1(vm, vs2, vfunary1, vd, ctx)
}
fn parse_vfrsub_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VRSUB;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfsgnj_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VSGNJ;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfsgnj_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvfunct6::FVV_VSGNJ;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfsgnjn_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VSGNJN;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfsgnjn_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvfunct6::FVV_VSGNJN;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfsgnjx_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VSGNJX;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfsgnjx_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvfunct6::FVV_VSGNJX;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfslide1down_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VSLIDE1DOWN;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfslide1up_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VSLIDE1UP;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfsqrt_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfunary1 = vfunary1::FVV_VSQRT;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfunary1(vm, vs2, vfunary1, vd, ctx)
}
fn parse_vfsub_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvffunct6::VF_VSUB;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfsub_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvfunct6::FVV_VSUB;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfwadd_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvffunct6::FWVF_VADD;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fwvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfwadd_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvvfunct6::FWVV_VADD;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fwvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfwadd_wf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwffunct6::FWF_VADD;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fwftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfwadd_wv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvfunct6::FWV_VADD;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fwvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfwcvt_f_f_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfwunary0 = vfwunary0::FWV_CVT_F_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfwunary0(vm, vs2, vfwunary0, vd, ctx)
}
fn parse_vfwcvt_f_x_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfwunary0 = vfwunary0::FWV_CVT_F_X;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfwunary0(vm, vs2, vfwunary0, vd, ctx)
}
fn parse_vfwcvt_f_xu_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfwunary0 = vfwunary0::FWV_CVT_F_XU;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfwunary0(vm, vs2, vfwunary0, vd, ctx)
}
fn parse_vfwcvt_rtz_x_f_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfwunary0 = vfwunary0::FWV_CVT_RTZ_X_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfwunary0(vm, vs2, vfwunary0, vd, ctx)
}
fn parse_vfwcvt_rtz_xu_f_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfwunary0 = vfwunary0::FWV_CVT_RTZ_XU_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfwunary0(vm, vs2, vfwunary0, vd, ctx)
}
fn parse_vfwcvt_x_f_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfwunary0 = vfwunary0::FWV_CVT_X_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfwunary0(vm, vs2, vfwunary0, vd, ctx)
}
fn parse_vfwcvt_xu_f_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vfwunary0 = vfwunary0::FWV_CVT_XU_F;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfwunary0(vm, vs2, vfwunary0, vd, ctx)
}
fn parse_vfwcvtbf16_f_f_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vfwcvtbf16_f_f_v(vm, vs2, vd, ctx)
}
fn parse_vfwmacc_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvfmafunct6::FWVF_VMACC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_22595415(parser)?;
    encode_fwvfmatype(funct6, vm, rs1, vs2, vd, ctx)
}
fn parse_vfwmacc_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvvmafunct6::FWVV_VMACC;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fwvvmatype(funct6, vm, vs1, vs2, vd, ctx)
}
fn parse_vfwmaccbf16_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_9dc2f72d(parser)?;
    encode_vfwmaccbf16_vf(vm, vs2, vs1, vd, ctx)
}
fn parse_vfwmaccbf16_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_3ab9f14d(parser)?;
    encode_vfwmaccbf16_vv(vm, vs2, vs1, vd, ctx)
}
fn parse_vfwmsac_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvfmafunct6::FWVF_VMSAC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_22595415(parser)?;
    encode_fwvfmatype(funct6, vm, rs1, vs2, vd, ctx)
}
fn parse_vfwmsac_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvvmafunct6::FWVV_VMSAC;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fwvvmatype(funct6, vm, vs1, vs2, vd, ctx)
}
fn parse_vfwmul_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvffunct6::FWVF_VMUL;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fwvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfwmul_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvvfunct6::FWVV_VMUL;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fwvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfwnmacc_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvfmafunct6::FWVF_VNMACC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_22595415(parser)?;
    encode_fwvfmatype(funct6, vm, rs1, vs2, vd, ctx)
}
fn parse_vfwnmacc_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvvmafunct6::FWVV_VNMACC;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fwvvmatype(funct6, vm, vs1, vs2, vd, ctx)
}
fn parse_vfwnmsac_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvfmafunct6::FWVF_VNMSAC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_22595415(parser)?;
    encode_fwvfmatype(funct6, vm, rs1, vs2, vd, ctx)
}
fn parse_vfwnmsac_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvvmafunct6::FWVV_VNMSAC;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fwvvmatype(funct6, vm, vs1, vs2, vd, ctx)
}
fn parse_vfwredosum_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rfwvvfunct6::FVV_VFWREDOSUM;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_rfwvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfwredusum_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rfwvvfunct6::FVV_VFWREDUSUM;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_rfwvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfwsub_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvffunct6::FWVF_VSUB;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fwvftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfwsub_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvvfunct6::FWVV_VSUB;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fwvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vfwsub_wf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwffunct6::FWF_VSUB;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fwftype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vfwsub_wv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fwvfunct6::FWV_VSUB;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fwvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vghsh_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2b7a91a7(parser)?;
    encode_vghsh_vv(vs2, vs1, vd, ctx)
}
fn parse_vgmul_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2) = parse_args_vd_vs2_d682cb3f(parser)?;
    encode_vgmul_vv(vs2, vd, ctx)
}
fn parse_vid_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vm) = parse_args_vd_vm_2ea5624f(parser)?;
    encode_vid_v(vm, vd, ctx)
}
fn parse_viota_m(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_viota_m(vm, vs2, vd, ctx)
}
fn parse_vl1r_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let (vd, rs1) = parse_args_vd_rs1_5cfad8ca(parser)?;
    encode_vlretype(nf, rs1, vlewidth::VLE8, vd, ctx)
}
fn parse_vl1re16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE16;
    let (vd, rs1) = parse_args_vd_rs1_5cfad8ca(parser)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl1re32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE32;
    let (vd, rs1) = parse_args_vd_rs1_5cfad8ca(parser)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl1re64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE64;
    let (vd, rs1) = parse_args_vd_rs1_5cfad8ca(parser)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl1re8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE8;
    let (vd, rs1) = parse_args_vd_rs1_5cfad8ca(parser)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl2r_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let (vd, rs1) = parse_args_vd_rs1_5cfad8ca(parser)?;
    encode_vlretype(nf, rs1, vlewidth::VLE8, vd, ctx)
}
fn parse_vl2re16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE16;
    let (vd, rs1) = parse_args_vd_rs1_5cfad8ca(parser)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl2re32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE32;
    let (vd, rs1) = parse_args_vd_rs1_5cfad8ca(parser)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl2re64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE64;
    let (vd, rs1) = parse_args_vd_rs1_5cfad8ca(parser)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl2re8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE8;
    let (vd, rs1) = parse_args_vd_rs1_5cfad8ca(parser)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl4r_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let (vd, rs1) = parse_args_vd_rs1_5cfad8ca(parser)?;
    encode_vlretype(nf, rs1, vlewidth::VLE8, vd, ctx)
}
fn parse_vl4re16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE16;
    let (vd, rs1) = parse_args_vd_rs1_5cfad8ca(parser)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl4re32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE32;
    let (vd, rs1) = parse_args_vd_rs1_5cfad8ca(parser)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl4re64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE64;
    let (vd, rs1) = parse_args_vd_rs1_5cfad8ca(parser)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl4re8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE8;
    let (vd, rs1) = parse_args_vd_rs1_5cfad8ca(parser)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl8r_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let (vd, rs1) = parse_args_vd_rs1_5cfad8ca(parser)?;
    encode_vlretype(nf, rs1, vlewidth::VLE8, vd, ctx)
}
fn parse_vl8re16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE16;
    let (vd, rs1) = parse_args_vd_rs1_5cfad8ca(parser)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl8re32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE32;
    let (vd, rs1) = parse_args_vd_rs1_5cfad8ca(parser)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl8re64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE64;
    let (vd, rs1) = parse_args_vd_rs1_5cfad8ca(parser)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vl8re8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE8;
    let (vd, rs1) = parse_args_vd_rs1_5cfad8ca(parser)?;
    encode_vlretype(nf, rs1, width, vd, ctx)
}
fn parse_vle16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vle16ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vle32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vle32ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vle64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vle64ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vle8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vle8ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlm_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = vmlsop::VLM;
    let (vd_or_vs3, rs1) = parse_args_vd_or_vs3_rs1_85cfb63e(parser)?;
    encode_vmtype(rs1, vd_or_vs3, op, ctx)
}
fn parse_vloxei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 1;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 1;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 1;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 1;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg2ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 2;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg2ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 2;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg2ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 2;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg2ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 2;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg3ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 3;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg3ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 3;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg3ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 3;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg3ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 3;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg4ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 4;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg4ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 4;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg4ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 4;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg4ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 4;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg5ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 5;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg5ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 5;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg5ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 5;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg5ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 5;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg6ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 6;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg6ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 6;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg6ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 6;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg6ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 6;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg7ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 7;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg7ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 7;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg7ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 7;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg7ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 7;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg8ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 8;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg8ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 8;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg8ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 8;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vloxseg8ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 8;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vlse16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE16;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlse32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE32;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlse64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE64;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlse8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE8;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlseg2e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg2e16ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg2e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg2e32ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg2e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg2e64ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg2e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg2e8ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg3e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg3e16ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg3e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg3e32ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg3e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg3e64ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg3e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg3e8ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg4e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg4e16ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg4e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg4e32ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg4e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg4e64ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg4e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg4e8ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg5e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg5e16ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg5e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg5e32ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg5e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg5e64ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg5e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg5e8ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg6e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg6e16ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg6e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg6e32ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg6e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg6e64ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg6e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg6e8ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg7e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg7e16ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg7e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg7e32ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg7e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg7e64ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg7e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg7e8ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg8e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg8e16ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE16;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg8e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg8e32ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE32;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg8e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg8e64ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE64;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg8e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegtype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlseg8e8ff_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE8;
    let (vd, rs1, vm) = parse_args_vd_rs1_vm_7b28efc2(parser)?;
    encode_vlsegfftype(nf, vm, rs1, width, vd, ctx)
}
fn parse_vlsseg2e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE16;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg2e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE32;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg2e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE64;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg2e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE8;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg3e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE16;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg3e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE32;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg3e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE64;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg3e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE8;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg4e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE16;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg4e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE32;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg4e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE64;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg4e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE8;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg5e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE16;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg5e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE32;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg5e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE64;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg5e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE8;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg6e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE16;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg6e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE32;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg6e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE64;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg6e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE8;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg7e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE16;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg7e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE32;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg7e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE64;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg7e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE8;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg8e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE16;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg8e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE32;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg8e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE64;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vlsseg8e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE8;
    let (vd, rs1, rs2, vm) = parse_args_vd_rs1_rs2_vm_f7692d14(parser)?;
    encode_vlssegtype(nf, vm, rs2, rs1, width, vd, ctx)
}
fn parse_vluxei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 1;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 1;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 1;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 1;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg2ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 2;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg2ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 2;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg2ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 2;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg2ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 2;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg3ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 3;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg3ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 3;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg3ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 3;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg3ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 3;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg4ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 4;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg4ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 4;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg4ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 4;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg4ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 4;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg5ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 5;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg5ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 5;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg5ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 5;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg5ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 5;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg6ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 6;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg6ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 6;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg6ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 6;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg6ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 6;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg7ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 7;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg7ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 7;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg7ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 7;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg7ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 7;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg8ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 8;
    let width = vlewidth::VLE16;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg8ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 8;
    let width = vlewidth::VLE32;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg8ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 8;
    let width = vlewidth::VLE64;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vluxseg8ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 8;
    let width = vlewidth::VLE8;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_83a18584(parser)?;
    encode_vlxsegtype(nf, vm, vs2, rs1, width, vd, mop, ctx)
}
fn parse_vmacc_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvmafunct6::MVV_VMACC;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_3ab9f14d(parser)?;
    encode_mvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmacc_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxmafunct6::MVX_VMACC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_4f263889(parser)?;
    encode_mvxmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmadc_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vimcfunct6::VIMC_VMADC;
    let (vd, vs2, simm) = parse_args_vd_vs2_simm_0379f2c0(parser)?;
    encode_vimctype(funct6, vs2, simm, vd, ctx)
}
fn parse_vmadc_vim(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vimfunct6::VIM_VMADC;
    let (vd, vs2, simm) = parse_args_vd_vs2_simm_979d819e(parser)?;
    encode_vimtype(funct6, vs2, simm, vd, ctx)
}
fn parse_vmadc_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvmcfunct6::VVMC_VMADC;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2b7a91a7(parser)?;
    encode_vvmctype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmadc_vvm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvmfunct6::VVM_VMADC;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_5af518e9(parser)?;
    encode_vvmtype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmadc_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxmcfunct6::VXMC_VMADC;
    let (vd, vs2, rs1) = parse_args_vd_vs2_rs1_50585687(parser)?;
    encode_vxmctype(funct6, vs2, rs1, vd, ctx)
}
fn parse_vmadc_vxm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxmfunct6::VXM_VMADC;
    let (vd, vs2, rs1) = parse_args_vd_vs2_rs1_51e5dc29(parser)?;
    encode_vxmtype(funct6, vs2, rs1, vd, ctx)
}
fn parse_vmadd_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvmafunct6::MVV_VMADD;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_3ab9f14d(parser)?;
    encode_mvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmadd_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxmafunct6::MVX_VMADD;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_4f263889(parser)?;
    encode_mvxmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmand_mm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mmfunct6::MM_VMAND;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2b7a91a7(parser)?;
    encode_mmtype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmandn_mm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mmfunct6::MM_VMANDN;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2b7a91a7(parser)?;
    encode_mmtype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmax_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VMAX;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmax_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VMAX;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmaxu_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VMAXU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmaxu_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VMAXU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmclr_m(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vd = parse_args_vd_2c53eadb(parser)?;
    encode_mmtype(mmfunct6::MM_VMXOR, vd, vd, vd, ctx)
}
fn parse_vmerge_vim(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, simm) = parse_args_vd_vs2_simm_979d819e(parser)?;
    encode_masktypei(vs2, simm, vd, ctx)
}
fn parse_vmerge_vvm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_5af518e9(parser)?;
    encode_masktypev(vs2, vs1, vd, ctx)
}
fn parse_vmerge_vxm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, rs1) = parse_args_vd_vs2_rs1_51e5dc29(parser)?;
    encode_masktypex(vs2, rs1, vd, ctx)
}
fn parse_vmfeq_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmfunct6::VFM_VMFEQ;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fvfmtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmfeq_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmfunct6::FVVM_VMFEQ;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fvvmtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmfge_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmfunct6::VFM_VMFGE;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fvfmtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmfge_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fvvmtype(fvvmfunct6::FVVM_VMFLE, vm, vs1, vs2, vd, ctx)
}
fn parse_vmfgt_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmfunct6::VFM_VMFGT;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fvfmtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmfgt_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fvvmtype(fvvmfunct6::FVVM_VMFLT, vm, vs1, vs2, vd, ctx)
}
fn parse_vmfle_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmfunct6::VFM_VMFLE;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fvfmtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmfle_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmfunct6::FVVM_VMFLE;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fvvmtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmflt_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmfunct6::VFM_VMFLT;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fvfmtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmflt_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmfunct6::FVVM_VMFLT;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fvvmtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmfne_vf(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvfmfunct6::VFM_VMFNE;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_728a0987(parser)?;
    encode_fvfmtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmfne_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = fvvmfunct6::FVVM_VMFNE;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_fvvmtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmin_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VMIN;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmin_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VMIN;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vminu_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VMINU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vminu_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VMINU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmmv_m(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs) = parse_args_vd_vs_f9d1d59f(parser)?;
    encode_mmtype(mmfunct6::MM_VMAND, vs, vs, vd, ctx)
}
fn parse_vmnand_mm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mmfunct6::MM_VMNAND;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2b7a91a7(parser)?;
    encode_mmtype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmnor_mm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mmfunct6::MM_VMNOR;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2b7a91a7(parser)?;
    encode_mmtype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmnot_m(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs) = parse_args_vd_vs_f9d1d59f(parser)?;
    encode_mmtype(mmfunct6::MM_VMNAND, vs, vs, vd, ctx)
}
fn parse_vmor_mm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mmfunct6::MM_VMOR;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2b7a91a7(parser)?;
    encode_mmtype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmorn_mm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mmfunct6::MM_VMORN;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2b7a91a7(parser)?;
    encode_mmtype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmsbc_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvmcfunct6::VVMC_VMSBC;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2b7a91a7(parser)?;
    encode_vvmctype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmsbc_vvm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvmfunct6::VVM_VMSBC;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_5af518e9(parser)?;
    encode_vvmtype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmsbc_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxmcfunct6::VXMC_VMSBC;
    let (vd, vs2, rs1) = parse_args_vd_vs2_rs1_50585687(parser)?;
    encode_vxmctype(funct6, vs2, rs1, vd, ctx)
}
fn parse_vmsbc_vxm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxmfunct6::VXM_VMSBC;
    let (vd, vs2, rs1) = parse_args_vd_vs2_rs1_51e5dc29(parser)?;
    encode_vxmtype(funct6, vs2, rs1, vd, ctx)
}
fn parse_vmsbf_m(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vmsbf_m(vm, vs2, vd, ctx)
}
fn parse_vmseq_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vicmpfunct6::VICMP_VMSEQ;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_9f5b0b6a(parser)?;
    encode_vicmptype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vmseq_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvcmpfunct6::VVCMP_VMSEQ;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvcmptype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmseq_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxcmpfunct6::VXCMP_VMSEQ;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxcmptype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmset_m(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let vd = parse_args_vd_2c53eadb(parser)?;
    encode_mmtype(mmfunct6::MM_VMXNOR, vd, vd, vd, ctx)
}
fn parse_vmsge_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_7f3f291f(parser)?;
    encode_vicmptype(vicmpfunct6::VICMP_VMSGT, vm, vs2, simm, vd, ctx)
}
fn parse_vmsge_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvcmptype(vvcmpfunct6::VVCMP_VMSLE, vm, vs1, vs2, vd, ctx)
}
fn parse_vmsgeu_vi_case0(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_51aa35fc(parser)?;
    encode_vvcmptype(vvcmpfunct6::VVCMP_VMSEQ, vm, vs2, vs2, vd, ctx)
}
fn parse_vmsgeu_vi_case1(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_7f3f291f(parser)?;
    if !(simm != BitVector::<5>::new(0b11111)) {
        return err!("argument `simm` must not be 0b11111");
    }

    encode_vicmptype(vicmpfunct6::VICMP_VMSGTU, vm, vs2, simm, vd, ctx)
}
fn parse_vmsgeu_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mut alternatives = Alternatives::default();
    if let Some(code) = alternatives.attempt(parser, |parser| parse_vmsgeu_vi_case0(parser, ctx)) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(parser, |parser| parse_vmsgeu_vi_case1(parser, ctx)) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_vmsgeu_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvcmptype(vvcmpfunct6::VVCMP_VMSLEU, vm, vs1, vs2, vd, ctx)
}
fn parse_vmsgt_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vicmpfunct6::VICMP_VMSGT;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_9f5b0b6a(parser)?;
    encode_vicmptype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vmsgt_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvcmptype(vvcmpfunct6::VVCMP_VMSLT, vm, vs1, vs2, vd, ctx)
}
fn parse_vmsgt_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxcmpfunct6::VXCMP_VMSGT;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxcmptype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmsgtu_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vicmpfunct6::VICMP_VMSGTU;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_9f5b0b6a(parser)?;
    encode_vicmptype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vmsgtu_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvcmptype(vvcmpfunct6::VVCMP_VMSLTU, vm, vs1, vs2, vd, ctx)
}
fn parse_vmsgtu_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxcmpfunct6::VXCMP_VMSGTU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxcmptype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmsif_m(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vmsif_m(vm, vs2, vd, ctx)
}
fn parse_vmsle_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vicmpfunct6::VICMP_VMSLE;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_9f5b0b6a(parser)?;
    encode_vicmptype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vmsle_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvcmpfunct6::VVCMP_VMSLE;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvcmptype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmsle_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxcmpfunct6::VXCMP_VMSLE;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxcmptype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmsleu_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vicmpfunct6::VICMP_VMSLEU;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_9f5b0b6a(parser)?;
    encode_vicmptype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vmsleu_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvcmpfunct6::VVCMP_VMSLEU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvcmptype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmsleu_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxcmpfunct6::VXCMP_VMSLEU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxcmptype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmslt_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_7f3f291f(parser)?;
    encode_vicmptype(vicmpfunct6::VICMP_VMSLE, vm, vs2, simm, vd, ctx)
}
fn parse_vmslt_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvcmpfunct6::VVCMP_VMSLT;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvcmptype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmslt_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxcmpfunct6::VXCMP_VMSLT;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxcmptype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmsltu_vi_case0(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_51aa35fc(parser)?;
    encode_vvcmptype(vvcmpfunct6::VVCMP_VMSNE, vm, vs2, vs2, vd, ctx)
}
fn parse_vmsltu_vi_case1(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_7f3f291f(parser)?;
    if !(simm != BitVector::<5>::new(0b11111)) {
        return err!("argument `simm` must not be 0b11111");
    }

    encode_vicmptype(vicmpfunct6::VICMP_VMSLEU, vm, vs2, simm, vd, ctx)
}
fn parse_vmsltu_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mut alternatives = Alternatives::default();
    if let Some(code) = alternatives.attempt(parser, |parser| parse_vmsltu_vi_case0(parser, ctx)) {
        return Ok(code);
    }
    if let Some(code) = alternatives.attempt(parser, |parser| parse_vmsltu_vi_case1(parser, ctx)) {
        return Ok(code);
    }
    alternatives.failure()
}
fn parse_vmsltu_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvcmpfunct6::VVCMP_VMSLTU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvcmptype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmsltu_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxcmpfunct6::VXCMP_VMSLTU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxcmptype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmsne_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vicmpfunct6::VICMP_VMSNE;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_9f5b0b6a(parser)?;
    encode_vicmptype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vmsne_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvcmpfunct6::VVCMP_VMSNE;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvcmptype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmsne_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxcmpfunct6::VXCMP_VMSNE;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxcmptype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmsof_m(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vmsof_m(vm, vs2, vd, ctx)
}
fn parse_vmul_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VMUL;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmul_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VMUL;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmulh_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VMULH;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmulh_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VMULH;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmulhsu_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VMULHSU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmulhsu_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VMULHSU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmulhu_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VMULHU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vmulhu_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VMULHU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vmv_s_x(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, rs1) = parse_args_vd_rs1_b453ba13(parser)?;
    encode_vmvsx(rs1, vd, ctx)
}
fn parse_vmv_v_i(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, simm) = parse_args_vd_simm_c8b433ee(parser)?;
    encode_movetypei(vd, simm, ctx)
}
fn parse_vmv_v_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs1) = parse_args_vd_vs1_7f41c887(parser)?;
    encode_movetypev(vs1, vd, ctx)
}
fn parse_vmv_v_x(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, rs1) = parse_args_vd_rs1_b453ba13(parser)?;
    encode_movetypex(rs1, vd, ctx)
}
fn parse_vmv_x_s(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, vs2) = parse_args_rd_vs2_9b7e63a7(parser)?;
    encode_vmvxs(vs2, rd, ctx)
}
fn parse_vmv1r_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nreg = 1;
    let (vd, vs2) = parse_args_vd_vs2_d682cb3f(parser)?;
    encode_vmvrtype(vs2, nreg, vd, ctx)
}
fn parse_vmv2r_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nreg = 2;
    let (vd, vs2) = parse_args_vd_vs2_d682cb3f(parser)?;
    encode_vmvrtype(vs2, nreg, vd, ctx)
}
fn parse_vmv4r_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nreg = 4;
    let (vd, vs2) = parse_args_vd_vs2_d682cb3f(parser)?;
    encode_vmvrtype(vs2, nreg, vd, ctx)
}
fn parse_vmv8r_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nreg = 8;
    let (vd, vs2) = parse_args_vd_vs2_d682cb3f(parser)?;
    encode_vmvrtype(vs2, nreg, vd, ctx)
}
fn parse_vmxnor_mm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mmfunct6::MM_VMXNOR;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2b7a91a7(parser)?;
    encode_mmtype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vmxor_mm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mmfunct6::MM_VMXOR;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2b7a91a7(parser)?;
    encode_mmtype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vnclip_wi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nifunct6::NI_VNCLIP;
    let (vd, vs2, uimm, vm) = parse_args_vd_vs2_uimm_vm_a78ec3c7(parser)?;
    encode_nitype(funct6, vm, vs2, uimm, vd, ctx)
}
fn parse_vnclip_wv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nvfunct6::NV_VNCLIP;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_nvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vnclip_wx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nxfunct6::NX_VNCLIP;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_nxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vnclipu_wi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nifunct6::NI_VNCLIPU;
    let (vd, vs2, uimm, vm) = parse_args_vd_vs2_uimm_vm_a78ec3c7(parser)?;
    encode_nitype(funct6, vm, vs2, uimm, vd, ctx)
}
fn parse_vnclipu_wv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nvfunct6::NV_VNCLIPU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_nvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vnclipu_wx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nxfunct6::NX_VNCLIPU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_nxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vncvt_x_x_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_nxstype(nxsfunct6::NXS_VNSRL, vm, vs2, x0, vd, ctx)
}
fn parse_vneg_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vxtype(vxfunct6::VX_VRSUB, vm, vs2, x0, vd, ctx)
}
fn parse_vnmsac_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvmafunct6::MVV_VNMSAC;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_3ab9f14d(parser)?;
    encode_mvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vnmsac_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxmafunct6::MVX_VNMSAC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_4f263889(parser)?;
    encode_mvxmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vnmsub_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvmafunct6::MVV_VNMSUB;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_3ab9f14d(parser)?;
    encode_mvvmatype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vnmsub_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxmafunct6::MVX_VNMSUB;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_4f263889(parser)?;
    encode_mvxmatype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vnot_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vitype(
        vifunct6::VI_VXOR,
        vm,
        vs2,
        BitVector::<5>::new_safe(0b11111),
        vd,
        ctx,
    )
}
fn parse_vnsra_wi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nisfunct6::NIS_VNSRA;
    let (vd, vs2, uimm, vm) = parse_args_vd_vs2_uimm_vm_a78ec3c7(parser)?;
    encode_nistype(funct6, vm, vs2, uimm, vd, ctx)
}
fn parse_vnsra_wv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nvsfunct6::NVS_VNSRA;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_nvstype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vnsra_wx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nxsfunct6::NXS_VNSRA;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_nxstype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vnsrl_wi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nisfunct6::NIS_VNSRL;
    let (vd, vs2, uimm, vm) = parse_args_vd_vs2_uimm_vm_a78ec3c7(parser)?;
    encode_nistype(funct6, vm, vs2, uimm, vd, ctx)
}
fn parse_vnsrl_wv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nvsfunct6::NVS_VNSRL;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_nvstype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vnsrl_wx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = nxsfunct6::NXS_VNSRL;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_nxstype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vor_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VOR;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_9f5b0b6a(parser)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vor_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VOR;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vor_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VOR;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vredand_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rmvvfunct6::MVV_VREDAND;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_rmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vredmax_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rmvvfunct6::MVV_VREDMAX;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_rmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vredmaxu_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rmvvfunct6::MVV_VREDMAXU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_rmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vredmin_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rmvvfunct6::MVV_VREDMIN;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_rmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vredminu_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rmvvfunct6::MVV_VREDMINU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_rmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vredor_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rmvvfunct6::MVV_VREDOR;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_rmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vredsum_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rmvvfunct6::MVV_VREDSUM;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_rmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vredxor_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rmvvfunct6::MVV_VREDXOR;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_rmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vrem_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VREM;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vrem_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VREM;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vremu_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvvfunct6::MVV_VREMU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_mvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vremu_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VREMU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vrev8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vrev8_v(vm, vs2, vd, ctx)
}
fn parse_vrgather_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = visgfunct6::VI_VRGATHER;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_a299163f(parser)?;
    encode_visg(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vrgather_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VRGATHER;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vrgather_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxsgfunct6::VX_VRGATHER;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxsg(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vrgatherei16_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VRGATHEREI16;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vrol_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vrol_vv(vm, vs1, vs2, vd, ctx)
}
fn parse_vrol_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vrol_vx(vm, vs2, rs1, vd, ctx)
}
fn parse_vror_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, uimm, vm) = parse_args_vd_vs2_uimm_vm_ecdca8cf(parser)?;
    encode_vror_vi(vm, vs2, uimm, vd, ctx)
}
fn parse_vror_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vror_vv(vm, vs1, vs2, vd, ctx)
}
fn parse_vror_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vror_vx(vm, vs2, rs1, vd, ctx)
}
fn parse_vrsub_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VRSUB;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_9f5b0b6a(parser)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vrsub_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VRSUB;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vs1r_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let (vs3, rs1) = parse_args_vs3_rs1_7b0543f8(parser)?;
    encode_vsretype(nf, rs1, vs3, ctx)
}
fn parse_vs2r_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let (vs3, rs1) = parse_args_vs3_rs1_7b0543f8(parser)?;
    encode_vsretype(nf, rs1, vs3, ctx)
}
fn parse_vs4r_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let (vs3, rs1) = parse_args_vs3_rs1_7b0543f8(parser)?;
    encode_vsretype(nf, rs1, vs3, ctx)
}
fn parse_vs8r_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let (vs3, rs1) = parse_args_vs3_rs1_7b0543f8(parser)?;
    encode_vsretype(nf, rs1, vs3, ctx)
}
fn parse_vsadd_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VSADD;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_9f5b0b6a(parser)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vsadd_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSADD;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vsadd_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSADD;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vsaddu_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VSADDU;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_9f5b0b6a(parser)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vsaddu_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSADDU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vsaddu_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSADDU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vsbc_vvm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvmsfunct6::VVMS_VSBC;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_5af518e9(parser)?;
    encode_vvmstype(funct6, vs2, vs1, vd, ctx)
}
fn parse_vsbc_vxm(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxmsfunct6::VXMS_VSBC;
    let (vd, vs2, rs1) = parse_args_vd_vs2_rs1_51e5dc29(parser)?;
    encode_vxmstype(funct6, vs2, rs1, vd, ctx)
}
fn parse_vse16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vse32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vse64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vse8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsetivli(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, uimm, lmul, sew, ta, ma, vtr) =
        parse_args_rd_uimm_lmul_sew_ta_ma_vtr_50d8a503(parser)?;
    encode_vsetivli(vtr, ma, ta, sew, lmul, uimm, rd, ctx)
}
fn parse_vsetvl(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_vsetvl(rs2, rs1, rd, ctx)
}
fn parse_vsetvli(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, lmul, sew, ta, ma, vtr) = parse_args_rd_rs1_lmul_sew_ta_ma_vtr_1379185f(parser)?;
    encode_vsetvli(vtr, ma, ta, sew, lmul, rs1, rd, ctx)
}
fn parse_vsext_vf2(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vextfunct6::VEXT2_SVF2;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vexttype(funct6, vm, vs2, vd, ctx)
}
fn parse_vsext_vf4(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vextfunct6::VEXT4_SVF4;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vexttype(funct6, vm, vs2, vd, ctx)
}
fn parse_vsext_vf8(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vextfunct6::VEXT8_SVF8;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vexttype(funct6, vm, vs2, vd, ctx)
}
fn parse_vsha2ch_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vsha2_funct6::ZVK_VSHA2CH_VV;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2b7a91a7(parser)?;
    encode_zvksha2type(funct6, vs2, vs1, vd, ctx)
}
fn parse_vsha2cl_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vsha2_funct6::ZVK_VSHA2CL_VV;
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2b7a91a7(parser)?;
    encode_zvksha2type(funct6, vs2, vs1, vd, ctx)
}
fn parse_vsha2ms_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2b7a91a7(parser)?;
    encode_vsha2ms_vv(vs2, vs1, vd, ctx)
}
fn parse_vslide1down_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VSLIDE1DOWN;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vslide1up_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = mvxfunct6::MVX_VSLIDE1UP;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_mvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vslidedown_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = visgfunct6::VI_VSLIDEDOWN;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_a299163f(parser)?;
    encode_visg(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vslidedown_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxsgfunct6::VX_VSLIDEDOWN;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxsg(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vslideup_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = visgfunct6::VI_VSLIDEUP;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_a299163f(parser)?;
    encode_visg(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vslideup_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxsgfunct6::VX_VSLIDEUP;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxsg(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vsll_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VSLL;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_a299163f(parser)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vsll_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSLL;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vsll_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSLL;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vsm_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = vmlsop::VSM;
    let (vd_or_vs3, rs1) = parse_args_vd_or_vs3_rs1_85cfb63e(parser)?;
    encode_vmtype(rs1, vd_or_vs3, op, ctx)
}
fn parse_vsm3c_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, uimm) = parse_args_vd_vs2_uimm_6b44fb9b(parser)?;
    encode_vsm3c_vi(vs2, uimm, vd, ctx)
}
fn parse_vsm3me_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1) = parse_args_vd_vs2_vs1_2b7a91a7(parser)?;
    encode_vsm3me_vv(vs2, vs1, vd, ctx)
}
fn parse_vsm4k_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, uimm) = parse_args_vd_vs2_uimm_6b44fb9b(parser)?;
    encode_vsm4k_vi(vs2, uimm, vd, ctx)
}
fn parse_vsm4r_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vsm4r_funct6::ZVK_VSM4R_VS;
    let (vd, vs2) = parse_args_vd_vs2_d682cb3f(parser)?;
    encode_zvksm4rtype(funct6, vs2, vd, ctx)
}
fn parse_vsm4r_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvk_vsm4r_funct6::ZVK_VSM4R_VV;
    let (vd, vs2) = parse_args_vd_vs2_d682cb3f(parser)?;
    encode_zvksm4rtype(funct6, vs2, vd, ctx)
}
fn parse_vsmul_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSMUL;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vsmul_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSMUL;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vsoxei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 1;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 1;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 1;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 1;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg2ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 2;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg2ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 2;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg2ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 2;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg2ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 2;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg3ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 3;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg3ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 3;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg3ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 3;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg3ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 3;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg4ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 4;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg4ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 4;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg4ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 4;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg4ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 4;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg5ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 5;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg5ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 5;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg5ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 5;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg5ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 5;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg6ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 6;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg6ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 6;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg6ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 6;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg6ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 6;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg7ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 7;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg7ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 7;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg7ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 7;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg7ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 7;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg8ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 8;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg8ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 8;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg8ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 8;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsoxseg8ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_ORDERED;
    let nf = 8;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsra_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VSRA;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_a299163f(parser)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vsra_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSRA;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vsra_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSRA;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vsrl_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VSRL;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_a299163f(parser)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vsrl_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSRL;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vsrl_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSRL;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vsse16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE16;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vsse32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE32;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vsse64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE64;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vsse8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 1;
    let width = vlewidth::VLE8;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vsseg2e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg2e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg2e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg2e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg3e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg3e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg3e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg3e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg4e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg4e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg4e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg4e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg5e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg5e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg5e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg5e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg6e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg6e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg6e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg6e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg7e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg7e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg7e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg7e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg8e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg8e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg8e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vsseg8e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vm) = parse_args_vs3_rs1_vm_7dd4e828(parser)?;
    encode_vssegtype(nf, vm, rs1, width, vs3, ctx)
}
fn parse_vssra_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VSSRA;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_a299163f(parser)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vssra_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSSRA;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vssra_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSSRA;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vssrl_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VSSRL;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_a299163f(parser)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vssrl_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSSRL;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vssrl_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSSRL;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vssseg2e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE16;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg2e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE32;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg2e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE64;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg2e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 2;
    let width = vlewidth::VLE8;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg3e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE16;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg3e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE32;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg3e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE64;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg3e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 3;
    let width = vlewidth::VLE8;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg4e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE16;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg4e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE32;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg4e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE64;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg4e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 4;
    let width = vlewidth::VLE8;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg5e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE16;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg5e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE32;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg5e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE64;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg5e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 5;
    let width = vlewidth::VLE8;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg6e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE16;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg6e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE32;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg6e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE64;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg6e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 6;
    let width = vlewidth::VLE8;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg7e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE16;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg7e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE32;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg7e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE64;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg7e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 7;
    let width = vlewidth::VLE8;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg8e16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE16;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg8e32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE32;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg8e64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE64;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssseg8e8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let nf = 8;
    let width = vlewidth::VLE8;
    let (vs3, rs1, rs2, vm) = parse_args_vs3_rs1_rs2_vm_3ab2468e(parser)?;
    encode_vsssegtype(nf, vm, rs2, rs1, width, vs3, ctx)
}
fn parse_vssub_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSSUB;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vssub_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSSUB;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vssubu_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSSUBU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vssubu_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSSUBU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vsub_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VSUB;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vsub_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VSUB;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vsuxei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 1;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 1;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 1;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 1;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg2ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 2;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg2ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 2;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg2ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 2;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg2ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 2;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg3ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 3;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg3ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 3;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg3ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 3;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg3ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 3;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg4ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 4;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg4ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 4;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg4ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 4;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg4ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 4;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg5ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 5;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg5ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 5;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg5ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 5;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg5ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 5;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg6ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 6;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg6ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 6;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg6ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 6;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg6ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 6;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg7ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 7;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg7ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 7;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg7ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 7;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg7ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 7;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg8ei16_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 8;
    let width = vlewidth::VLE16;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg8ei32_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 8;
    let width = vlewidth::VLE32;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg8ei64_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 8;
    let width = vlewidth::VLE64;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vsuxseg8ei8_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let mop = indexed_mop::INDEXED_UNORDERED;
    let nf = 8;
    let width = vlewidth::VLE8;
    let (vs3, rs1, vs2, vm) = parse_args_vs3_rs1_vs2_vm_c6a03b5e(parser)?;
    encode_vsxsegtype(nf, vm, vs2, rs1, width, vs3, mop, ctx)
}
fn parse_vwabda_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvabd_vwabda_func6::VWABDA;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_zvwabda_vv(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwabda_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvabd_vwabda_func6::VWABDA;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_zvwabda_vx(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwabdau_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvabd_vwabda_func6::VWABDAU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_zvwabda_vv(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwabdau_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = zvabd_vwabda_func6::VWABDAU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_zvwabda_vx(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwadd_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvvfunct6::WVV_VADD;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_wvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwadd_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvxfunct6::WVX_VADD;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_wvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwadd_wv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvfunct6::WV_VADD;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_wvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwadd_wx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wxfunct6::WX_VADD;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_wxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwaddu_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvvfunct6::WVV_VADDU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_wvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwaddu_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvxfunct6::WVX_VADDU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_wvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwaddu_wv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvfunct6::WV_VADDU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_wvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwaddu_wx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wxfunct6::WX_VADDU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_wxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwcvt_x_x_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_wvxtype(wvxfunct6::WVX_VADD, vm, vs2, x0, vd, ctx)
}
fn parse_vwcvtu_x_x_v(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_wvxtype(wvxfunct6::WVX_VADDU, vm, vs2, x0, vd, ctx)
}
fn parse_vwmacc_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wmvvfunct6::WMVV_VWMACC;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_3ab9f14d(parser)?;
    encode_wmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwmacc_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wmvxfunct6::WMVX_VWMACC;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_4f263889(parser)?;
    encode_wmvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwmaccsu_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wmvvfunct6::WMVV_VWMACCSU;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_3ab9f14d(parser)?;
    encode_wmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwmaccsu_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wmvxfunct6::WMVX_VWMACCSU;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_4f263889(parser)?;
    encode_wmvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwmaccu_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wmvvfunct6::WMVV_VWMACCU;
    let (vd, vs1, vs2, vm) = parse_args_vd_vs1_vs2_vm_3ab9f14d(parser)?;
    encode_wmvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwmaccu_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wmvxfunct6::WMVX_VWMACCU;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_4f263889(parser)?;
    encode_wmvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwmaccus_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wmvxfunct6::WMVX_VWMACCUS;
    let (vd, rs1, vs2, vm) = parse_args_vd_rs1_vs2_vm_4f263889(parser)?;
    encode_wmvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwmul_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvvfunct6::WVV_VWMUL;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_wvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwmul_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvxfunct6::WVX_VWMUL;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_wvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwmulsu_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvvfunct6::WVV_VWMULSU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_wvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwmulsu_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvxfunct6::WVX_VWMULSU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_wvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwmulu_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvvfunct6::WVV_VWMULU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_wvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwmulu_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvxfunct6::WVX_VWMULU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_wvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwredsum_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rivvfunct6::IVV_VWREDSUM;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_rivvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwredsumu_vs(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = rivvfunct6::IVV_VWREDSUMU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_rivvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwsll_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, uimm, vm) = parse_args_vd_vs2_uimm_vm_a78ec3c7(parser)?;
    encode_vwsll_vi(vm, vs2, uimm, vd, ctx)
}
fn parse_vwsll_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vwsll_vv(vm, vs2, vs1, vd, ctx)
}
fn parse_vwsll_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vwsll_vx(vm, vs2, rs1, vd, ctx)
}
fn parse_vwsub_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvvfunct6::WVV_VSUB;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_wvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwsub_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvxfunct6::WVX_VSUB;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_wvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwsub_wv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvfunct6::WV_VSUB;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_wvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwsub_wx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wxfunct6::WX_VSUB;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_wxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwsubu_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvvfunct6::WVV_VSUBU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_wvvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwsubu_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvxfunct6::WVX_VSUBU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_wvxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vwsubu_wv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wvfunct6::WV_VSUBU;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_wvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vwsubu_wx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = wxfunct6::WX_VSUBU;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_wxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vxor_vi(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vifunct6::VI_VXOR;
    let (vd, vs2, simm, vm) = parse_args_vd_vs2_simm_vm_9f5b0b6a(parser)?;
    encode_vitype(funct6, vm, vs2, simm, vd, ctx)
}
fn parse_vxor_vv(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vvfunct6::VV_VXOR;
    let (vd, vs2, vs1, vm) = parse_args_vd_vs2_vs1_vm_92cc597f(parser)?;
    encode_vvtype(funct6, vm, vs2, vs1, vd, ctx)
}
fn parse_vxor_vx(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vxfunct6::VX_VXOR;
    let (vd, vs2, rs1, vm) = parse_args_vd_vs2_rs1_vm_85f1ac59(parser)?;
    encode_vxtype(funct6, vm, vs2, rs1, vd, ctx)
}
fn parse_vzext_vf2(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vextfunct6::VEXT2_ZVF2;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vexttype(funct6, vm, vs2, vd, ctx)
}
fn parse_vzext_vf4(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vextfunct6::VEXT4_ZVF4;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vexttype(funct6, vm, vs2, vd, ctx)
}
fn parse_vzext_vf8(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let funct6 = vextfunct6::VEXT8_ZVF8;
    let (vd, vs2, vm) = parse_args_vd_vs2_vm_ed04b69d(parser)?;
    encode_vexttype(funct6, vm, vs2, vd, ctx)
}
fn parse_wfi() -> crate::Result<u32> {
    encode_wfi()
}
fn parse_wrs_nto(ctx: &Context) -> crate::Result<u32> {
    encode_wrs(wrsop::WRS_NTO, ctx)
}
fn parse_wrs_sto(ctx: &Context) -> crate::Result<u32> {
    encode_wrs(wrsop::WRS_STO, ctx)
}
fn parse_xnor(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = brop_zbb::XNOR;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_zbb_rtype(rs2, rs1, rd, op, ctx)
}
fn parse_xor(parser: &mut Parser) -> crate::Result<u32> {
    let op = rop::XOR;
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_rtype(rs2, rs1, rd, op)
}
fn parse_xori(parser: &mut Parser) -> crate::Result<u32> {
    let op = iop::XORI;
    let (rd, rs1, imm) = parse_args_rd_rs1_imm_1c80fe56(parser)?;
    encode_itype(imm, rs1, rd, op)
}
fn parse_xperm4(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_xperm4(rs2, rs1, rd, ctx)
}
fn parse_xperm8(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1, rs2) = parse_args_rd_rs1_rs2_cd5dd5fd(parser)?;
    encode_xperm8(rs2, rs1, rd, ctx)
}
fn parse_zext_b(parser: &mut Parser) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_6208a3e1(parser)?;
    encode_itype(BitVector::<12>::new_safe(0b000011111111), rs, rd, iop::ANDI)
}
fn parse_zext_h(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let op = extop_zbb::ZEXTH;
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
    encode_zbb_extop(rs1, rd, op, ctx)
}
fn parse_zext_w(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs) = parse_args_rd_rs_6208a3e1(parser)?;
    encode_zba_rtypeuw(x0, rs, rd, BitVector::<2>::new_safe(0b00), ctx)
}
fn parse_zip(parser: &mut Parser, ctx: &Context) -> crate::Result<u32> {
    let (rd, rs1) = parse_args_rd_rs1_984cfac3(parser)?;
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
pub(crate) fn encode_rtype(rs2: regidx, rs1: regidx, rd: regidx, _arg3: rop) -> crate::Result<u32> {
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
pub(crate) fn encode_zba_rtypeuw(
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
pub(crate) fn encode_itype(
    imm: BitVector<12>,
    rs1: regidx,
    rd: regidx,
    op: iop,
) -> crate::Result<u32> {
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (encdec_iop(op).val << 12)
        | (encdec_reg(rs1).val << 15)
        | (imm.val << 20))
}
pub(crate) fn encode_addiw(
    imm: BitVector<12>,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(ctx.is_64bit()) {
        return err!("requires 64-bit mode (the context is 32-bit)");
    }
    Ok(0b0011011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (imm.val << 20))
}
pub(crate) fn encode_rtypew(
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
pub(crate) fn encode_aes32dsi(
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
pub(crate) fn encode_aes32dsmi(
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
pub(crate) fn encode_aes32esi(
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
pub(crate) fn encode_aes32esmi(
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
pub(crate) fn encode_aes64ds(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_aes64dsm(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_aes64es(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_aes64esm(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_aes64im(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_aes64ks1i(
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
pub(crate) fn encode_aes64ks2(
    rs2: regidx,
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
    Ok(0b0110011_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0111111_u32 << 25))
}
pub(crate) fn encode_amo(
    op: amoop,
    aq: bool,
    rl: bool,
    rs2: regidx,
    rs1: regidx,
    size: word_width_wide,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(((op == amoop::AMOCAS) && (is_extension_enabled(ctx, Extension::Ext_Zacas)))
        || ((!(op == amoop::AMOCAS)) && (is_extension_enabled(ctx, Extension::Ext_Zaamo))))
    {
        return err!(
            "(argument `op` must be AMOCAS and required extension Zacas) or (not (argument `op` must be AMOCAS) and required extension Zaamo)"
        );
    }
    if !(((size < 4) && (is_extension_enabled(ctx, Extension::Ext_Zabha)))
        || ((!(size < 4))
            && ((size <= ctx.xlen_bytes())
                || (((op == amoop::AMOCAS) && (size <= 2 * ctx.xlen_bytes()))
                    && (!((((rs2.0 >> 0) & 1) == 1) || (((rd.0 >> 0) & 1) == 1)))))))
    {
        return err!(
            "(argument `size` must be less than 4 and required extension Zabha) or (not (argument `size` must be less than 4) and (argument `size` must not exceed XLEN/8 bytes or ((argument `op` must be AMOCAS and argument `size` must not exceed 2*XLEN/8 bytes) and not (bit #0 of argument `rs2` has to be 0b1 or bit #0 of argument `rd` has to be 0b1))))"
        );
    }
    Ok(0b0101111_u32
        | (encdec_reg(rd).val << 7)
        | (width_enc_wide(size).val << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (bool_bit(rl).val << 25)
        | (bool_bit(aq).val << 26)
        | (encdec_amoop(op).val << 27))
}
pub(crate) fn encode_zbb_rtype(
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
pub(crate) fn encode_utype(imm: BitVector<20>, rd: regidx, op: uop) -> crate::Result<u32> {
    Ok((encdec_uop(op).val << 0) | (encdec_reg(rd).val << 7) | (imm.val << 12))
}
pub(crate) fn encode_zbs_rtype(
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
pub(crate) fn encode_zbs_iop(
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
pub(crate) fn encode_btype(
    _arg0: BitVector<13>,
    rs2: regidx,
    rs1: regidx,
    op: bop,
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
    Ok(0b1100011_u32
        | (((imm.val >> 10) & 0b1) << 7)
        | (((imm.val >> 0) & 0b1111) << 8)
        | (encdec_bop(op).val << 12)
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (((imm.val >> 4) & 0b111111) << 25)
        | (((imm.val >> 11) & 0b1) << 31))
}
pub(crate) fn encode_bitype(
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
pub(crate) fn encode_brev8(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zbkb)) {
        return err!("required extension Zbkb");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b101_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b011010000111_u32 << 20))
}
pub(crate) fn encode_c_add(rsd: regidx, rs2: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(rs2 != zreg) {
        return err!("argument `rs2` must not be x0");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b10_u32 | (encdec_reg(rs2).val << 2) | (encdec_reg(rsd).val << 7) | (0b1001_u32 << 12))
}
pub(crate) fn encode_c_addi(imm: BitVector<6>, rsd: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_c_addi16sp(nzimm: BitVector<6>, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_c_addi4spn(
    rd: cregidx,
    nzimm: BitVector<8>,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_c_addiw(imm: BitVector<6>, rsd: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_c_addw(rsd: cregidx, rs2: cregidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_c_and(rsd: cregidx, rs2: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (encdec_creg(rs2).val << 2)
        | (0b11_u32 << 5)
        | (encdec_creg(rsd).val << 7)
        | (0b100011_u32 << 10))
}
pub(crate) fn encode_c_andi(imm: BitVector<6>, rsd: cregidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_c_beqz(imm: BitVector<8>, rs: cregidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_c_bnez(imm: BitVector<8>, rs: cregidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_c_ebreak(ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b1001000000000010_u32)
}
pub(crate) fn encode_c_fld(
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
pub(crate) fn encode_c_fldsp(uimm: BitVector<6>, rd: fregidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_c_flw(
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
pub(crate) fn encode_c_flwsp(uimm: BitVector<6>, rd: fregidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_c_fsd(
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
pub(crate) fn encode_c_fsdsp(
    uimm: BitVector<6>,
    rs2: fregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcd)) {
        return err!("required extension Zcd");
    }
    Ok(0b10_u32
        | (encdec_freg(rs2).val << 2)
        | (((uimm.val >> 3) & 0b111) << 7)
        | (((uimm.val >> 0) & 0b111) << 10)
        | (0b101_u32 << 13))
}
pub(crate) fn encode_c_fsw(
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
pub(crate) fn encode_c_fswsp(
    uimm: BitVector<6>,
    rs2: fregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcf)) {
        return err!("required extension Zcf");
    }
    Ok(0b10_u32
        | (encdec_freg(rs2).val << 2)
        | (((uimm.val >> 4) & 0b11) << 7)
        | (((uimm.val >> 0) & 0b1111) << 9)
        | (0b111_u32 << 13))
}
pub(crate) fn encode_c_illegal(s: BitVector<16>) -> crate::Result<u32> {
    Ok(s.val)
}
pub(crate) fn encode_c_j(imm: BitVector<11>, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_c_jal(imm: BitVector<11>, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_c_jalr(rs1: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(rs1 != zreg) {
        return err!("argument `rs1` must not be x0");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b0000010_u32 | (encdec_reg(rs1).val << 7) | (0b1001_u32 << 12))
}
pub(crate) fn encode_c_jr(rs1: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(rs1 != zreg) {
        return err!("argument `rs1` must not be x0");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b0000010_u32 | (encdec_reg(rs1).val << 7) | (0b1000_u32 << 12))
}
pub(crate) fn encode_c_lbu(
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
pub(crate) fn encode_c_ld(
    uimm: BitVector<5>,
    rs1: cregidx,
    rd: cregidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_c_ldsp(uimm: BitVector<6>, rd: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_c_lh(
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
pub(crate) fn encode_c_lhu(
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
pub(crate) fn encode_c_li(imm: BitVector<6>, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (((imm.val >> 0) & 0b11111) << 2)
        | (encdec_reg(rd).val << 7)
        | (((imm.val >> 5) & 0b1) << 12)
        | (0b010_u32 << 13))
}
pub(crate) fn encode_c_lui(imm: BitVector<6>, rd: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_c_lw(
    uimm: BitVector<5>,
    rs1: cregidx,
    rd: cregidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_c_lwsp(uimm: BitVector<6>, rd: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_zcmop(mop: BitVector<3>, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcmop)) {
        return err!("required extension Zcmop");
    }
    Ok(0b10000001_u32 | (mop.val << 8) | (0b01100_u32 << 11))
}
pub(crate) fn encode_c_mul(rsdc: cregidx, rsc2: cregidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_c_mv(rd: regidx, rs2: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(rs2 != zreg) {
        return err!("argument `rs2` must not be x0");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b10_u32 | (encdec_reg(rs2).val << 2) | (encdec_reg(rd).val << 7) | (0b1000_u32 << 12))
}
pub(crate) fn encode_c_nop(imm: BitVector<6>, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (((imm.val >> 0) & 0b11111) << 2)
        | (0b00000_u32 << 7)
        | (((imm.val >> 5) & 0b1) << 12)
        | (0b000_u32 << 13))
}
pub(crate) fn encode_c_not(rsdc: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
        return err!("required extension Zcb");
    }
    Ok(0b1110101_u32 | (encdec_creg(rsdc).val << 7) | (0b100111_u32 << 10))
}
pub(crate) fn encode_c_ntl(op: ntl_type, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zihintntl)) {
        return err!("required extension Zihintntl");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b10_u32 | (encdec_ntl(op).val << 2) | (0b100100000_u32 << 7))
}
pub(crate) fn encode_c_or(rsd: cregidx, rs2: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (encdec_creg(rs2).val << 2)
        | (0b10_u32 << 5)
        | (encdec_creg(rsd).val << 7)
        | (0b100011_u32 << 10))
}
pub(crate) fn encode_c_sb(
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
pub(crate) fn encode_c_sd(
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
pub(crate) fn encode_c_sdsp(uimm: BitVector<6>, rs2: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_c_sext_b(rsdc: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
        return err!("required extension Zcb");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
        return err!("required extension Zbb");
    }
    Ok(0b1100101_u32 | (encdec_creg(rsdc).val << 7) | (0b100111_u32 << 10))
}
pub(crate) fn encode_c_sext_h(rsdc: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
        return err!("required extension Zcb");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
        return err!("required extension Zbb");
    }
    Ok(0b1101101_u32 | (encdec_creg(rsdc).val << 7) | (0b100111_u32 << 10))
}
pub(crate) fn encode_c_sh(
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
pub(crate) fn encode_c_slli(shamt: BitVector<6>, rsd: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_c_srai(
    shamt: BitVector<6>,
    rsd: cregidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_c_srli(
    shamt: BitVector<6>,
    rsd: cregidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_c_sspopchk(ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zicfiss)) {
        return err!("required extension Zicfiss");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zcmop)) {
        return err!("required extension Zcmop");
    }
    Ok(0b0110001010000001_u32)
}
pub(crate) fn encode_c_sspush(ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zicfiss)) {
        return err!("required extension Zicfiss");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zcmop)) {
        return err!("required extension Zcmop");
    }
    Ok(0b0110000010000001_u32)
}
pub(crate) fn encode_c_sub(rsd: cregidx, rs2: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (encdec_creg(rs2).val << 2)
        | (0b00_u32 << 5)
        | (encdec_creg(rsd).val << 7)
        | (0b100011_u32 << 10))
}
pub(crate) fn encode_c_subw(rsd: cregidx, rs2: cregidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_c_sw(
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
pub(crate) fn encode_c_swsp(uimm: BitVector<6>, rs2: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b10_u32
        | (encdec_reg(rs2).val << 2)
        | (((uimm.val >> 4) & 0b11) << 7)
        | (((uimm.val >> 0) & 0b1111) << 9)
        | (0b110_u32 << 13))
}
pub(crate) fn encode_c_xor(rsd: cregidx, rs2: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zca)) {
        return err!("required extension Zca");
    }
    Ok(0b01_u32
        | (encdec_creg(rs2).val << 2)
        | (0b01_u32 << 5)
        | (encdec_creg(rsd).val << 7)
        | (0b100011_u32 << 10))
}
pub(crate) fn encode_c_zext_b(rsdc: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
        return err!("required extension Zcb");
    }
    Ok(0b1100001_u32 | (encdec_creg(rsdc).val << 7) | (0b100111_u32 << 10))
}
pub(crate) fn encode_c_zext_h(rsdc: cregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zcb)) {
        return err!("required extension Zcb");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
        return err!("required extension Zbb");
    }
    Ok(0b1101001_u32 | (encdec_creg(rsdc).val << 7) | (0b100111_u32 << 10))
}
pub(crate) fn encode_c_zext_w(rsdc: cregidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_zicbom(cbop: cbop_zicbom, rs1: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zicbom)) {
        return err!("required extension Zicbom");
    }
    Ok(0b010000000001111_u32 | (encdec_reg(rs1).val << 15) | (encdec_cbop(cbop).val << 20))
}
pub(crate) fn encode_zicboz(rs1: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zicboz)) {
        return err!("required extension Zicboz");
    }
    Ok(0b010000000001111_u32 | (encdec_reg(rs1).val << 15) | (0b000000000100_u32 << 20))
}
pub(crate) fn encode_clmul(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_clmulh(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_clmulr(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_clz(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
        return err!("required extension Zbb");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b011000000000_u32 << 20))
}
pub(crate) fn encode_clzw(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_cpop(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
        return err!("required extension Zbb");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b011000000010_u32 << 20))
}
pub(crate) fn encode_cpopw(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_csrreg(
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
pub(crate) fn encode_csrimm(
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
pub(crate) fn encode_ctz(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
        return err!("required extension Zbb");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b011000000001_u32 << 20))
}
pub(crate) fn encode_ctzw(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_zicond_rtype(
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
pub(crate) fn encode_div(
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
pub(crate) fn encode_divw(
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
pub(crate) fn encode_ebreak() -> crate::Result<u32> {
    Ok(0b00000000000100000000000001110011_u32)
}
pub(crate) fn encode_ecall() -> crate::Result<u32> {
    Ok(0b00000000000000000000000001110011_u32)
}
pub(crate) fn encode_f_bin_f_type_d(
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
pub(crate) fn encode_f_bin_f_type_h(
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
pub(crate) fn encode_f_bin_type_f_s(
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
pub(crate) fn encode_f_bin_rm_type_d(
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
pub(crate) fn encode_f_bin_rm_type_h(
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
pub(crate) fn encode_f_bin_rm_type_s(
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
pub(crate) fn encode_f_un_x_type_d(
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
pub(crate) fn encode_f_un_x_type_h(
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
pub(crate) fn encode_f_un_type_x_s(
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
pub(crate) fn encode_fcvt_bf16_s(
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
pub(crate) fn encode_f_un_rm_ff_type_h(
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
pub(crate) fn encode_f_un_rm_xf_type_d(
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
pub(crate) fn encode_f_un_rm_ff_type_d(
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
pub(crate) fn encode_f_un_rm_xf_type_h(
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
pub(crate) fn encode_f_un_rm_fx_type_d(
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
pub(crate) fn encode_f_un_rm_fx_type_h(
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
pub(crate) fn encode_f_un_rm_fx_type_s(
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
pub(crate) fn encode_fcvt_s_bf16(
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
pub(crate) fn encode_f_un_rm_xf_type_s(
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
pub(crate) fn encode_fcvtmod_w_d(rs1: fregidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_fence(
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
pub(crate) fn encode_fencei(
    funct12: BitVector<12>,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zifencei)) {
        return err!("required extension Zifencei");
    }
    Ok(0b0001111_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (funct12.val << 20))
}
pub(crate) fn encode_fence_tso() -> crate::Result<u32> {
    Ok(0b10000011001100000000000000001111_u32)
}
pub(crate) fn encode_f_bin_x_type_d(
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
pub(crate) fn encode_f_bin_x_type_h(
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
pub(crate) fn encode_f_bin_type_x_s(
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
pub(crate) fn encode_load_fp(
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
pub(crate) fn encode_fleq_d(
    rs2: fregidx,
    rs1: fregidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_fleq_h(
    rs2: fregidx,
    rs1: fregidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_fleq_s(
    rs2: fregidx,
    rs1: fregidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_fli_d(
    constantidx: BitVector<5>,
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
        | (0b000_u32 << 12)
        | (constantidx.val << 15)
        | (0b111100100001_u32 << 20))
}
pub(crate) fn encode_fli_h(
    constantidx: BitVector<5>,
    rd: fregidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_fli_s(
    constantidx: BitVector<5>,
    rd: fregidx,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zfa)) {
        return err!("required extension Zfa");
    }
    Ok(0b1010011_u32
        | (encdec_freg(rd).val << 7)
        | (0b000_u32 << 12)
        | (constantidx.val << 15)
        | (0b111100000001_u32 << 20))
}
pub(crate) fn encode_fltq_d(
    rs2: fregidx,
    rs1: fregidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_fltq_h(
    rs2: fregidx,
    rs1: fregidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_fltq_s(
    rs2: fregidx,
    rs1: fregidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_f_madd_type_d(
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
pub(crate) fn encode_f_madd_type_h(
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
pub(crate) fn encode_f_madd_type_s(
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
pub(crate) fn encode_fmaxm_d(
    rs2: fregidx,
    rs1: fregidx,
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
        | (0b011_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_freg(rs2).val << 20)
        | (0b0010101_u32 << 25))
}
pub(crate) fn encode_fmaxm_h(
    rs2: fregidx,
    rs1: fregidx,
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
        | (0b011_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_freg(rs2).val << 20)
        | (0b0010110_u32 << 25))
}
pub(crate) fn encode_fmaxm_s(
    rs2: fregidx,
    rs1: fregidx,
    rd: fregidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_fminm_d(
    rs2: fregidx,
    rs1: fregidx,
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
        | (0b010_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_freg(rs2).val << 20)
        | (0b0010101_u32 << 25))
}
pub(crate) fn encode_fminm_h(
    rs2: fregidx,
    rs1: fregidx,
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
        | (0b010_u32 << 12)
        | (encdec_freg(rs1).val << 15)
        | (encdec_freg(rs2).val << 20)
        | (0b0010110_u32 << 25))
}
pub(crate) fn encode_fminm_s(
    rs2: fregidx,
    rs1: fregidx,
    rd: fregidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_f_un_f_type_d(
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
pub(crate) fn encode_f_un_f_type_h(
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
pub(crate) fn encode_f_un_type_f_s(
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
pub(crate) fn encode_fmvh_x_d(rs1: fregidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_fmvp_d_x(
    rs2: regidx,
    rs1: regidx,
    rd: fregidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_fround_d(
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
pub(crate) fn encode_fround_h(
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
pub(crate) fn encode_fround_s(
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
pub(crate) fn encode_froundnx_d(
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
pub(crate) fn encode_froundnx_h(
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
pub(crate) fn encode_froundnx_s(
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
pub(crate) fn encode_store_fp(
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
pub(crate) fn encode_f_un_rm_ff_type_s(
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
pub(crate) fn encode_hfence_gvma(rs1: regidx, rs2: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_H)) {
        return err!("required extension H");
    }
    Ok(0b000000001110011_u32
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0110001_u32 << 25))
}
pub(crate) fn encode_hfence_vvma(rs1: regidx, rs2: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_H)) {
        return err!("required extension H");
    }
    Ok(0b000000001110011_u32
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0010001_u32 << 25))
}
pub(crate) fn encode_hinval_gvma(rs1: regidx, rs2: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_hinval_vvma(rs1: regidx, rs2: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_hlvtype(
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
pub(crate) fn encode_hsv(
    width: word_width,
    rs1: regidx,
    rs2: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_illegal(s: BitVector<32>) -> crate::Result<u32> {
    Ok(s.val)
}
pub(crate) fn encode_jal(_arg0: BitVector<21>, rd: regidx) -> crate::Result<u32> {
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
pub(crate) fn encode_jalr(imm: BitVector<12>, rs1: regidx, rd: regidx) -> crate::Result<u32> {
    Ok(0b1100111_u32
        | (encdec_reg(rd).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (imm.val << 20))
}
pub(crate) fn encode_load(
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
pub(crate) fn encode_lpad(lpl: BitVector<20>, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zicfilp)) {
        return err!("required extension Zicfilp");
    }
    Ok(0b000000010111_u32 | (lpl.val << 12))
}
pub(crate) fn encode_loadres(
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
pub(crate) fn encode_zilx_load(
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
pub(crate) fn encode_zimop_mop_r(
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
pub(crate) fn encode_zimop_mop_rr(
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
pub(crate) fn encode_mret() -> crate::Result<u32> {
    Ok(0b00110000001000000000000001110011_u32)
}
pub(crate) fn encode_mul(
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
pub(crate) fn encode_mulw(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_ntl(op: ntl_type, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zihintntl)) {
        return err!("required extension Zihintntl");
    }
    Ok(0b00000000000000110011_u32 | (encdec_ntl(op).val << 20) | (0b0000000_u32 << 25))
}
pub(crate) fn encode_orcb(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
        return err!("required extension Zbb");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b101_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b001010000111_u32 << 20))
}
pub(crate) fn encode_zbkb_rtype(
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
pub(crate) fn encode_zbkb_packw(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_pause(ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zihintpause)) {
        return err!("required extension Zihintpause");
    }
    Ok(0b00000001000000000000000000001111_u32)
}
pub(crate) fn encode_zicbop(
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
pub(crate) fn encode_rem(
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
pub(crate) fn encode_remw(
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
pub(crate) fn encode_rev8(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if ctx.is_32bit() {
        if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
            || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
        {
            return err!("required at least one of extension: Zbb or Zbkb");
        }

        return Ok(0b0010011_u32
            | (encdec_reg(rd).val << 7)
            | (0b101_u32 << 12)
            | (encdec_reg(rs1).val << 15)
            | (0b011010011000_u32 << 20));
    }
    if ctx.is_64bit() {
        if !((is_extension_enabled(ctx, Extension::Ext_Zbb))
            || (is_extension_enabled(ctx, Extension::Ext_Zbkb)))
        {
            return err!("required at least one of extension: Zbb or Zbkb");
        }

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
pub(crate) fn encode_zbb_rtypew(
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
pub(crate) fn encode_rori(
    shamt: BitVector<6>,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_roriw(
    shamt: BitVector<5>,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_store(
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
pub(crate) fn encode_storecon(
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
pub(crate) fn encode_zbb_extop(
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
    if matches!(_arg2, extop_zbb::ZEXTH) && (ctx.is_32bit()) {
        if !(is_extension_enabled(ctx, Extension::Ext_Zbb)) {
            return err!("required extension Zbb");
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
pub(crate) fn encode_sfence_inval_ir(ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Svinval)) {
        return err!("required extension Svinval");
    }
    Ok(0b00011000000100000000000001110011_u32)
}
pub(crate) fn encode_sfence_vma(rs1: regidx, rs2: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_sfence_w_inval(ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Svinval)) {
        return err!("required extension Svinval");
    }
    Ok(0b00011000000000000000000001110011_u32)
}
pub(crate) fn encode_zba_rtype(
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
pub(crate) fn encode_sha256sig0(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
        return err!("required extension Zknh");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000100000010_u32 << 20))
}
pub(crate) fn encode_sha256sig1(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
        return err!("required extension Zknh");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000100000011_u32 << 20))
}
pub(crate) fn encode_sha256sum0(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
        return err!("required extension Zknh");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000100000000_u32 << 20))
}
pub(crate) fn encode_sha256sum1(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zknh)) {
        return err!("required extension Zknh");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000100000001_u32 << 20))
}
pub(crate) fn encode_sha512sig0(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_sha512sig0h(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_sha512sig0l(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_sha512sig1(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_sha512sig1h(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_sha512sig1l(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_sha512sum0(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_sha512sum0r(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_sha512sum1(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_sha512sum1r(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_sinval_vma(rs1: regidx, rs2: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Svinval)) {
        return err!("required extension Svinval");
    }
    Ok(0b000000001110011_u32
        | (encdec_reg(rs1).val << 15)
        | (encdec_reg(rs2).val << 20)
        | (0b0001011_u32 << 25))
}
pub(crate) fn encode_shiftiop(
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
pub(crate) fn encode_slliuw(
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
pub(crate) fn encode_shiftiwop(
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
pub(crate) fn encode_sm3p0(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zksh)) {
        return err!("required extension Zksh");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000100001000_u32 << 20))
}
pub(crate) fn encode_sm3p1(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zksh)) {
        return err!("required extension Zksh");
    }
    Ok(0b0010011_u32
        | (encdec_reg(rd).val << 7)
        | (0b001_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000100001001_u32 << 20))
}
pub(crate) fn encode_sm4ed(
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
pub(crate) fn encode_sm4ks(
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
pub(crate) fn encode_sret() -> crate::Result<u32> {
    Ok(0b00010000001000000000000001110011_u32)
}
pub(crate) fn encode_ssamoswap(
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
pub(crate) fn encode_sspopchk(rs1: regidx, ctx: &Context) -> crate::Result<u32> {
    if !((rs1 == ra) || (rs1 == t0)) {
        return err!("argument `rs1` must be ra or t0");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zicfiss)) {
        return err!("required extension Zicfiss");
    }
    Ok(0b100000001110011_u32 | (encdec_reg(rs1).val << 15) | (0b110011011100_u32 << 20))
}
pub(crate) fn encode_sspush(rs2: regidx, ctx: &Context) -> crate::Result<u32> {
    if !((rs2 == ra) || (rs2 == t0)) {
        return err!("argument `rs2` must be ra or t0");
    }
    if !(is_extension_enabled(ctx, Extension::Ext_Zicfiss)) {
        return err!("required extension Zicfiss");
    }
    Ok(0b00000100000001110011_u32 | (encdec_reg(rs2).val << 20) | (0b1100111_u32 << 25))
}
pub(crate) fn encode_ssrdp(rd: regidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zicfiss)) {
        return err!("required extension Zicfiss");
    }
    Ok(0b1110011_u32 | (encdec_reg(rd).val << 7) | (0b11001101110000000100_u32 << 12))
}
pub(crate) fn encode_unzip(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_mvvtype(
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
pub(crate) fn encode_mvxtype(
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
pub(crate) fn encode_zvabd_vv(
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
pub(crate) fn encode_zvabd_vx(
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
pub(crate) fn encode_vimstype(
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
pub(crate) fn encode_vvmstype(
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
pub(crate) fn encode_vxmstype(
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
pub(crate) fn encode_vitype(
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
pub(crate) fn encode_vvtype(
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
pub(crate) fn encode_vxtype(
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
pub(crate) fn encode_vaesdf(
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
pub(crate) fn encode_vaesdm(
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
pub(crate) fn encode_vaesef(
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
pub(crate) fn encode_vaesem(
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
pub(crate) fn encode_vaeskf1_vi(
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
pub(crate) fn encode_vaeskf2_vi(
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
pub(crate) fn encode_vaesz_vs(vs2: vregidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvkned)) {
        return err!("required extension Zvkned");
    }
    Ok(0b1110111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b00111010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (0b1010011_u32 << 25))
}
pub(crate) fn encode_vandn_vv(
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
pub(crate) fn encode_vandn_vx(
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
pub(crate) fn encode_vbrev_v(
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
pub(crate) fn encode_vbrev8_v(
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
pub(crate) fn encode_vclmul_vv(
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
pub(crate) fn encode_vclmul_vx(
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
pub(crate) fn encode_vclmulh_vv(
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
pub(crate) fn encode_vclmulh_vx(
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
pub(crate) fn encode_vclz_v(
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
        | (0b01100010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010010_u32 << 26))
}
pub(crate) fn encode_mvvcompress(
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
pub(crate) fn encode_vcpop_m(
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
        | (0b10000010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010000_u32 << 26))
}
pub(crate) fn encode_vcpop_v(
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
pub(crate) fn encode_vctz_v(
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
        | (0b01101010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (vm.val << 25)
        | (0b010010_u32 << 26))
}
pub(crate) fn encode_fvvtype(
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
pub(crate) fn encode_fvftype(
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
pub(crate) fn encode_vfunary1(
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
pub(crate) fn encode_vfunary0(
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
pub(crate) fn encode_vfirst_m(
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
pub(crate) fn encode_fvfmatype(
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
pub(crate) fn encode_fvvmatype(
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
pub(crate) fn encode_vfmerge(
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
        | (0b0101110_u32 << 25))
}
pub(crate) fn encode_vfmvfs(vs2: vregidx, rd: fregidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_vfmvsf(rs1: fregidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_vfmv(rs1: fregidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_vfnunary0(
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
pub(crate) fn encode_vfncvtbf16_f_f_w(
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
pub(crate) fn encode_rfvvtype(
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
pub(crate) fn encode_fwvftype(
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
pub(crate) fn encode_fwvvtype(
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
pub(crate) fn encode_fwftype(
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
pub(crate) fn encode_fwvtype(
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
pub(crate) fn encode_vfwunary0(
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
pub(crate) fn encode_vfwcvtbf16_f_f_v(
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
pub(crate) fn encode_fwvfmatype(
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
pub(crate) fn encode_fwvvmatype(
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
pub(crate) fn encode_vfwmaccbf16_vf(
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
pub(crate) fn encode_vfwmaccbf16_vv(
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
pub(crate) fn encode_rfwvvtype(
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
pub(crate) fn encode_vghsh_vv(
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_vgmul_vv(vs2: vregidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zvkg)) {
        return err!("required extension Zvkg");
    }
    Ok(0b1110111_u32
        | (encdec_vreg(vd).val << 7)
        | (0b10001010_u32 << 12)
        | (encdec_vreg(vs2).val << 20)
        | (0b1010001_u32 << 25))
}
pub(crate) fn encode_vid_v(vm: BitVector<1>, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_viota_m(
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
pub(crate) fn encode_vlretype(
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
pub(crate) fn encode_vlsegtype(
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
pub(crate) fn encode_vlsegfftype(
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
pub(crate) fn encode_vmtype(
    rs1: regidx,
    vd_or_vs3: vregidx,
    op: vmlsop,
    ctx: &Context,
) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zve32x)) {
        return err!("required extension Zve32x");
    }
    Ok((encdec_lsop(op).val << 0)
        | (encdec_vreg(vd_or_vs3).val << 7)
        | (0b000_u32 << 12)
        | (encdec_reg(rs1).val << 15)
        | (0b000000101011_u32 << 20))
}
pub(crate) fn encode_vlxsegtype(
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
pub(crate) fn encode_vlssegtype(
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
pub(crate) fn encode_mvvmatype(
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
pub(crate) fn encode_mvxmatype(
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
pub(crate) fn encode_vimctype(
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
pub(crate) fn encode_vimtype(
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
pub(crate) fn encode_vvmctype(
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
pub(crate) fn encode_vvmtype(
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
pub(crate) fn encode_vxmctype(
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
pub(crate) fn encode_vxmtype(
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
pub(crate) fn encode_mmtype(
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
pub(crate) fn encode_masktypei(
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
pub(crate) fn encode_masktypev(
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
        | (0b0101110_u32 << 25))
}
pub(crate) fn encode_masktypex(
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
        | (0b0101110_u32 << 25))
}
pub(crate) fn encode_fvfmtype(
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
pub(crate) fn encode_fvvmtype(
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
pub(crate) fn encode_vmsbf_m(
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
pub(crate) fn encode_vicmptype(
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
pub(crate) fn encode_vvcmptype(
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
pub(crate) fn encode_vxcmptype(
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
pub(crate) fn encode_vmsif_m(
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
pub(crate) fn encode_vmsof_m(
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
pub(crate) fn encode_vmvsx(rs1: regidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_movetypei(
    vd: vregidx,
    simm: BitVector<5>,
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
        | (0b010111100000_u32 << 20))
}
pub(crate) fn encode_movetypev(vs1: vregidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_movetypex(rs1: regidx, vd: vregidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_vmvxs(vs2: vregidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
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
pub(crate) fn encode_vmvrtype(
    vs2: vregidx,
    nreg: usize,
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
        | (encdec_nreg(nreg).val << 15)
        | (encdec_vreg(vs2).val << 20)
        | (0b1001111_u32 << 25))
}
pub(crate) fn encode_nitype(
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
pub(crate) fn encode_nvtype(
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
pub(crate) fn encode_nxtype(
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
pub(crate) fn encode_nxstype(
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
pub(crate) fn encode_nistype(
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
pub(crate) fn encode_nvstype(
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
pub(crate) fn encode_rmvvtype(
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
pub(crate) fn encode_vrev8_v(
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
pub(crate) fn encode_visg(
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
pub(crate) fn encode_vxsg(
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
pub(crate) fn encode_vrol_vv(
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
pub(crate) fn encode_vrol_vx(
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
pub(crate) fn encode_vror_vi(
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
pub(crate) fn encode_vror_vv(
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
pub(crate) fn encode_vror_vx(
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
pub(crate) fn encode_vsretype(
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
pub(crate) fn encode_vssegtype(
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
pub(crate) fn encode_vsetivli(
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
pub(crate) fn encode_vsetvl(
    rs2: regidx,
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
        | (encdec_reg(rs2).val << 20)
        | (0b1000000_u32 << 25))
}
pub(crate) fn encode_vsetvli(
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
pub(crate) fn encode_vexttype(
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
pub(crate) fn encode_zvksha2type(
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
pub(crate) fn encode_vsha2ms_vv(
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
        | (0b1011011_u32 << 25))
}
pub(crate) fn encode_vsm3c_vi(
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
pub(crate) fn encode_vsm3me_vv(
    vs2: vregidx,
    vs1: vregidx,
    vd: vregidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_vsm4k_vi(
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
pub(crate) fn encode_zvksm4rtype(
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
pub(crate) fn encode_vsxsegtype(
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
pub(crate) fn encode_vsssegtype(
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
pub(crate) fn encode_zvwabda_vv(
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
pub(crate) fn encode_zvwabda_vx(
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
pub(crate) fn encode_wvvtype(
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
pub(crate) fn encode_wvxtype(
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
pub(crate) fn encode_wvtype(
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
pub(crate) fn encode_wxtype(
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
pub(crate) fn encode_wmvvtype(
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
pub(crate) fn encode_wmvxtype(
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
pub(crate) fn encode_rivvtype(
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
pub(crate) fn encode_vwsll_vi(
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
pub(crate) fn encode_vwsll_vv(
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
pub(crate) fn encode_vwsll_vx(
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
pub(crate) fn encode_wfi() -> crate::Result<u32> {
    Ok(0b00010000010100000000000001110011_u32)
}
pub(crate) fn encode_wrs(op: wrsop, ctx: &Context) -> crate::Result<u32> {
    if !(is_extension_enabled(ctx, Extension::Ext_Zawrs)) {
        return err!("required extension Zawrs");
    }
    Ok(0b00000000000001110011_u32 | (encdec_wrsop(op).val << 20))
}
pub(crate) fn encode_xperm4(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_xperm8(
    rs2: regidx,
    rs1: regidx,
    rd: regidx,
    ctx: &Context,
) -> crate::Result<u32> {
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
pub(crate) fn encode_zip(rs1: regidx, rd: regidx, ctx: &Context) -> crate::Result<u32> {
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
