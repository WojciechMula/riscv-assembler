use crate::model::Builtin;
use crate::model::FunctionInvocation;
use crate::model::Instruction;
use crate::model::StringMapping;
use crate::model::StringPair;
use crate::model::Value;
use crate::model::rewrite;

pub fn patch_assembly_definitions(mapping: &mut StringMapping) {
    patch_c_nop(mapping);
    patch_load(mapping);
    patch_utype(mapping);
    patch_jalr(mapping);
    patch_fwvvmatype(mapping);
    patch_visg(mapping);
    patch_bf16_conversions(mapping);
    patch_zicbop(mapping);
}

/// Patches which can be applied only after mnemonics are expanded, as they
/// concern some mnemonics of a mapping entry.
pub fn patch_instructions(instructions: &mut [Instruction]) {
    patch_vector_shifts(instructions);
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

/// The widening fused multiply-adds print their sources in the wrong order, as
/// `encdec` gives the name `vs1` to the field of `vs2` and vice versa.
fn patch_fwvvmatype(mapping: &mut StringMapping) {
    /*
        before:

        FWVVMATYPE(funct6, vm, vs1, vs2, vd) <-> [...] ^ vreg_name(vd) ^ sep(()) ^ vreg_name(vs1) ^ sep(()) ^ vreg_name(vs2) ^ maybe_vmask(vm)

        after:

        FWVVMATYPE(funct6, vm, vs1, vs2, vd) <-> [...] ^ vreg_name(vd) ^ sep(()) ^ vreg_name(vs2) ^ sep(()) ^ vreg_name(vs1) ^ maybe_vmask(vm)
    */
    let args = text_of_constructor(mapping, "FWVVMATYPE");
    let first = position_of_operand(args, "vreg_name", "vs1");
    let second = position_of_operand(args, "vreg_name", "vs2");
    // a fixed dump must not be broken by swapping the operands again
    assert!(first < second, "FWVVMATYPE: unexpected order of operands");

    args.swap(first, second);
}

/// The immediate of slides and `vrgather.vi` is unsigned.
fn patch_visg(mapping: &mut StringMapping) {
    /*
        before:

        VISG(funct6, vm, vs2, simm, vd) <-> [...] ^ hex_bits_signed_5(simm) ^ maybe_vmask(vm)

        after:

        VISG(funct6, vm, vs2, simm, vd) <-> [...] ^ hex_bits_5(simm) ^ maybe_vmask(vm)
    */
    let args = text_of_constructor(mapping, "VISG");
    rename_function(args, "hex_bits_signed_5", "hex_bits_5");
}

/// `VITYPE` has one entry for all its mnemonics, but the immediate of the shifts
/// is unsigned, unlike that of the other instructions.
fn patch_vector_shifts(instructions: &mut [Instruction]) {
    const SHIFTS: [&str; 5] = ["vsll.vi", "vsrl.vi", "vsra.vi", "vssrl.vi", "vssra.vi"];

    let mut patched = 0;
    for instr in instructions {
        if instr.constructor.name == "VITYPE" && SHIFTS.contains(&instr.mnemonic.as_str()) {
            rename_function(&mut instr.string.args, "hex_bits_signed_5", "hex_bits_5");
            patched += 1;
        }
    }

    assert_eq!(patched, SHIFTS.len(), "some vector shifts not found");
}

/// There are two separators before the mask, as `maybe_vmask` includes one.
fn patch_bf16_conversions(mapping: &mut StringMapping) {
    /*
        before:

        VFNCVTBF16_F_F_W(vm, vs2, vd) <-> [...] ^ vreg_name(vs2) ^ sep(()) ^ maybe_vmask(vm)

        after:

        VFNCVTBF16_F_F_W(vm, vs2, vd) <-> [...] ^ vreg_name(vs2) ^ maybe_vmask(vm)

        and the same for VFWCVTBF16_F_F_V
    */
    for name in ["VFNCVTBF16_F_F_W", "VFWCVTBF16_F_F_V"] {
        let args = text_of_constructor(mapping, name);
        let mask = position_of_operand(args, "maybe_vmask", "vm");
        assert!(is_function(&args[mask - 1], "sep"), "{name}: no separator");

        args.remove(mask - 1);
    }
}

/// The offset of prefetches is signed.
fn patch_zicbop(mapping: &mut StringMapping) {
    /*
        before:

        ZICBOP(cbop, rs1, offset) <-> [...] ^ hex_bits_12(offset) ^ "(" ^ [...]

        after:

        ZICBOP(cbop, rs1, offset) <-> [...] ^ hex_bits_signed_12(offset) ^ "(" ^ [...]
    */
    let args = text_of_constructor(mapping, "ZICBOP");
    rename_function(args, "hex_bits_12", "hex_bits_signed_12");
}

/// Returns the parts of the text of the constructor `name`.
fn text_of_constructor<'a>(mapping: &'a mut StringMapping, name: &str) -> &'a mut Vec<Value> {
    let pair = mapping
        .pairs
        .iter_mut()
        .find(|pair| is_function(&pair.value, name))
        .unwrap_or_else(|| panic!("{name} not found"));

    let Value::StringConcatenation(args) = &mut pair.text else {
        panic!("{name}: expected string concatenation");
    };

    args
}

/// Finds `function(binding)`.
fn position_of_operand(args: &[Value], function: &str, binding: &str) -> usize {
    args.iter()
        .position(|v| {
            matches!(v, Value::FunctionInvocation(fun)
                if fun.name == function
                    && fun.args.len() == 1
                    && fun.args[0].as_symbol().is_ok_and(|s| s == binding))
        })
        .unwrap_or_else(|| panic!("`{function}({binding})` not found"))
}

fn rename_function(args: &mut [Value], from: &str, to: &str) {
    let fun = args
        .iter_mut()
        .find_map(|v| match v {
            Value::FunctionInvocation(fun) if fun.name == from => Some(fun),
            _ => None,
        })
        .unwrap_or_else(|| panic!("`{from}` not found"));

    fun.name = to.to_string();
}

fn is_function(v: &Value, name: &str) -> bool {
    let Value::FunctionInvocation(fun) = v else {
        return false;
    };

    fun.name == name
}
