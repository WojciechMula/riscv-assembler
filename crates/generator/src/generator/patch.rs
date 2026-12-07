use crate::model::Builtin;
use crate::model::FunctionInvocation;
use crate::model::StringMapping;
use crate::model::StringPair;
use crate::model::Value;
use crate::model::rewrite;

pub fn patch_assembly_definitions(mapping: &mut StringMapping) {
    patch_c_nop(mapping);
    patch_load(mapping);
    patch_utype(mapping);
    patch_jalr(mapping);
    patch_vfwmaccbf16(mapping);
}

pub fn replace_known_functions(mapping: &mut StringMapping) {
    for StringPair { value, text, .. } in mapping.pairs.iter_mut() {
        *text = rewrite(text, &replace_known_functions_aux);
        *value = rewrite(value, &replace_known_functions_aux);
    }
}

fn replace_known_functions_aux(v: &Value) -> Option<Value> {
    let Value::FunctionInvocation(fun) = v else {
        return None;
    };

    let res = match (fun.name.as_str(), fun.args.len()) {
        ("sep", 0) => Some(Builtin::Separator),
        ("opt_spc", 0) => Some(Builtin::OptionalSpace),
        ("spc", 0) => Some(Builtin::Space),
        ("sp_reg_name", 0) => Some(Builtin::StackPointer),
        ("zero", 0) => Some(Builtin::Zero),
        ("csr_name_map", 1) => match &fun.args[0] {
            Value::Symbol(name) => Some(Builtin::CsrName {
                binding: name.clone(),
            }),
            Value::String(name) => Some(Builtin::NamedCsr { name: name.clone() }),
            _ => unreachable!(),
        },
        ("optional_signed_12", 1) => {
            let binding = fun.args[0].as_symbol().unwrap().to_string();

            Some(Builtin::OptionalSigned { k: 12, binding })
        }
        ("simm5_plus_1", 1) => {
            let binding = fun.args[0].as_symbol().unwrap().to_string();

            Some(Builtin::Imm5Plus1 { binding })
        }
        ("label", 2) => {
            let binding = fun.args[0].as_symbol().unwrap().to_string();
            let bit_width = fun.args[1].as_integer().unwrap() as usize;
            Some(Builtin::Label { binding, bit_width })
        }
        _ => None,
    };

    res.map(|v| v.into())
}

fn patch_c_nop(mapping: &mut StringMapping) {
    /*
        before:

        C_NOP(0b000000) <-> "c.nop",
        C_NOP(imm) if neq_bits(imm, zeros(6)) <-> "c.nop" ^ spc(()) ^ hex_bits_signed_6(imm)

        after:

        C_NOP(imm) <-> "c.nop" ^ spc(()) ^ maybe_nonzero_imm_6(imm)
    */

    mapping.pairs.retain(|pair| {
        if let Value::FunctionInvocation(f) = &pair.value {
            f.name != "C_NOP"
        } else {
            true
        }
    });

    let var = Value::Symbol("imm".to_string());

    fn mk_fun(name: &str, args: Vec<Value>) -> Value {
        let fun = FunctionInvocation {
            name: name.to_string(),
            args,
        };

        Value::FunctionInvocation(fun)
    }

    let lhs = mk_fun("C_NOP", vec![var.clone()]);
    let binding = var.as_symbol().expect("expected symbol");

    let rhs = Value::StringConcatenation(vec![
        Value::String("c.nop".to_string()),
        Builtin::Space.into(),
        Builtin::MaybeNonzero {
            k: 6,
            binding: binding.clone(),
        }
        .into(),
    ]);

    mapping.pairs.push(StringPair {
        value: lhs,
        text: rhs,
        cond: None,
    })
}

fn patch_load(mapping: &mut StringMapping) {
    /*
        before:

        LOAD(imm, rs1, rd, is_unsigned, width) <-> "l" ^ width_mnemonic(width) ^ maybe_u(is_unsigned) ^ spc(()) ^ reg_name(rd) ^ sep(()) ^ hex_bits_signed_12(imm) ^ "(" ^ reg_name(rs1) ^ ")",

        after -- in practice offset is optional

        LOAD(imm, rs1, rd, is_unsigned, width) <-> "l" ^ width_mnemonic(width) ^ maybe_u(is_unsigned) ^ spc(()) ^ reg_name(rd) ^ sep(()) ^ optional_signed_12(imm) ^ "(" ^ reg_name(rs1) ^ ")",
    */
    make_offset_optional(mapping, "LOAD");
}

fn patch_jalr(mapping: &mut StringMapping) {
    /*
        before:

        JALR(imm, rs1, rd) <-> "jalr" ^ spc(()) ^ reg_name(rd) ^ sep(()) ^ hex_bits_signed_12(imm) ^ "(" ^ reg_name(rs1) ^ ")",

        after -- the offset is optional

        JALR(imm, rs1, rd) <-> "jalr" ^ spc(()) ^ reg_name(rd) ^ sep(()) ^ optional_signed_12(imm) ^ "(" ^ reg_name(rs1) ^ ")",
    */
    make_offset_optional(mapping, "JALR");
}

/// Replaces `hex_bits_signed_12(imm)` with the optional immediate in the mapping
/// of the constructor `name`.
fn make_offset_optional(mapping: &mut StringMapping, name: &str) {
    let pair = mapping
        .pairs
        .iter_mut()
        .find(|pair| is_function(&pair.value, name))
        .unwrap_or_else(|| panic!("{name} not found"));

    let Value::StringConcatenation(args) = &mut pair.text else {
        panic!("expected string concatenation");
    };

    let pos = args
        .iter()
        .position(|v| is_function(v, "hex_bits_signed_12"))
        .expect("'hex_bits_signed_12' not found");

    let Value::FunctionInvocation(fun) = &mut args[pos] else {
        unreachable!();
    };

    assert_eq!(fun.args.len(), 1);
    let arg = fun.args[0].as_symbol().expect("expected symbol");

    args[pos] = Builtin::OptionalSigned {
        k: 12,
        binding: arg.clone(),
    }
    .into();
}

fn patch_vfwmaccbf16(mapping: &mut StringMapping) {
    /*
        A typo in the model, see https://github.com/riscv/sail-riscv/issues/2179
        The operands vs1 and vs2 are separated with a space instead of a comma.

        before:

        VFWMACCBF16_VF(vm, vs2, vs1, vd) <-> "vfwmaccbf16.vf" ^ spc(()) ^ vreg_name(vd) ^ sep(()) ^ freg_name(vs1) ^ spc(()) ^ vreg_name(vs2) ^ maybe_vmask(vm),

        after:

        VFWMACCBF16_VF(vm, vs2, vs1, vd) <-> "vfwmaccbf16.vf" ^ spc(()) ^ vreg_name(vd) ^ sep(()) ^ freg_name(vs1) ^ sep(()) ^ vreg_name(vs2) ^ maybe_vmask(vm),
    */
    for name in ["VFWMACCBF16_VV", "VFWMACCBF16_VF"] {
        let pair = mapping
            .pairs
            .iter_mut()
            .find(|pair| is_function(&pair.value, name))
            .unwrap_or_else(|| panic!("{name} not found"));

        let Value::StringConcatenation(args) = &mut pair.text else {
            panic!("expected string concatenation");
        };

        // the first `spc` follows the mnemonic, the second is the wrong one
        let pos = args
            .iter()
            .enumerate()
            .filter(|(_, v)| is_function(v, "spc"))
            .map(|(pos, _)| pos)
            .nth(1)
            .expect("second 'spc' not found");

        let Value::FunctionInvocation(fun) = &mut args[pos] else {
            unreachable!();
        };
        fun.name = "sep".to_string();
    }
}

fn patch_utype(mapping: &mut StringMapping) {
    /*
        before (lui and auipc):

        UTYPE(imm, rd, op) <-> utype_mnemonic(op) ^ spc(()) ^ reg_name(rd) ^ sep(()) ^ hex_bits_signed_20(imm)

        after -- the immediate is also accepted as an unsigned number

        UTYPE(imm, rd, op) <-> utype_mnemonic(op) ^ spc(()) ^ reg_name(rd) ^ sep(()) ^ signed_or_unsigned_20(imm)
    */
    let pair = mapping
        .pairs
        .iter_mut()
        .find(|pair| is_function(&pair.value, "UTYPE"))
        .expect("UTYPE not found");

    let Value::StringConcatenation(args) = &mut pair.text else {
        panic!("expected string concatenation");
    };

    let pos = args
        .iter()
        .position(|v| is_function(v, "hex_bits_signed_20"))
        .expect("'hex_bits_signed_20' not found");

    let Value::FunctionInvocation(fun) = &args[pos] else {
        unreachable!();
    };

    assert_eq!(fun.args.len(), 1);
    let binding = fun.args[0].as_symbol().expect("expected symbol").clone();

    args[pos] = Builtin::SignedOrUnsigned { k: 20, binding }.into();
}

fn is_function(v: &Value, name: &str) -> bool {
    let Value::FunctionInvocation(fun) = v else {
        return false;
    };

    fun.name == name
}
