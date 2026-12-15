//! Builds the decoder from the mappings `encdec` and `encdec_compressed`.
//!
//! Every clause becomes a rule: which bits of the word are fixed, how the
//! variables are extracted from the other bits, the guards and the operands of
//! the constructor. The order of the clauses is kept, as the first matching
//! one wins in Sail.

use crate::TypesRepository;
use crate::err;
use crate::generator::lower;
use crate::ir;
use crate::model::BinaryMapping;
use crate::model::BinaryPair;
use crate::model::Builtin;
use crate::model::Instruction;
use crate::model::Type;
use crate::model::Union;
use crate::model::Value;
use crate::sail::Sail;
use std::collections::BTreeMap;

/// Variants which are not instructions: the decoder returns nothing for them.
const ILLEGAL: [&str; 2] = ["ILLEGAL", "C_ILLEGAL"];

/// Fields which are kept together in the instruction, as they are only used
/// together and the instruction would be much larger otherwise.
pub(super) struct Packing {
    pub(super) constructor: &'static str,
    /// How many fields from the first one
    count: usize,
    /// The name of the new field
    name: &'static str,
    /// A hand-written structure, which has `new` taking a bit vector of `width`
    /// bits, and an accessor for each of the packed fields, named as the field
    pub(super) typename: &'static str,
    /// The module of the crate `assembler` with the structure
    pub(super) module: &'static str,
    width: usize,
}

pub(super) const PACKED: &[Packing] = &[
    // `vtr`, `ma`, `ta`, `sew` and `lmul` make the 11 bits of `vtype`
    Packing {
        constructor: "VSETVLI",
        count: 5,
        name: "vtype",
        typename: "Vtype",
        module: "vtype",
        width: 11,
    },
    Packing {
        constructor: "VSETIVLI",
        count: 5,
        name: "vtype",
        typename: "Vtype",
        module: "vtype",
        width: 11,
    },
    // `fm`, `pred` and `succ` are bits 31:20
    Packing {
        constructor: "FENCE",
        count: 3,
        name: "operands",
        typename: "FenceOperands",
        module: "fence",
        width: 12,
    },
];

/// Types of registers, a value of them is the number.
const REGISTER_TYPES: [&str; 5] = ["regidx", "cregidx", "fregidx", "cfregidx", "vregidx"];

pub fn build(
    mappings: &[BinaryMapping],
    instructions: &[Instruction],
    signatures: &Union,
    types: &mut TypesRepository,
    packed: &[Packing],
    bit_flags: bool,
    sail: &Sail,
) -> crate::Result<ir::Decoder> {
    let mut decoder = ir::Decoder::default();

    // symbols which are labels of enumerations become labels
    let mut mappings = mappings.to_vec();
    for pair in mappings.iter_mut().flat_map(|m| &mut m.pairs) {
        let Value::FunctionInvocation(call) = &mut pair.value else {
            return err!("expected a constructor, got {:?}", pair.value);
        };

        let Some(signature) = signatures.0.get(&call.name) else {
            return err!("cannot find signature of `{}`", call.name);
        };

        super::fixup_function_arguments(call, signature, sail)?;
    }

    // 1. the fields of the constructors, named after the clauses, and after the
    // assembly for the arguments which join many variables
    let mut names = BTreeMap::<&str, Vec<Option<String>>>::new();
    for pair in mappings.iter().flat_map(|m| &m.pairs) {
        let call = pair.value.as_fn_call()?;
        if !ILLEGAL.contains(&call.name.as_str()) {
            let entry = names.entry(&call.name).or_default();
            update_names(entry, &call.args)?;
        }
    }

    let mut fallback = BTreeMap::<&str, Vec<Option<String>>>::new();
    for instruction in instructions {
        let call = &instruction.constructor;
        // only a hint, the names of the assembly may differ
        let _ = update_names(fallback.entry(&call.name).or_default(), &call.args);
    }

    for (name, typ) in &signatures.0 {
        if ILLEGAL.contains(&name.as_str()) {
            continue;
        }

        let fields = match (field_types(typ)?, names.get(name.as_str())) {
            (types, _) if types.is_empty() => Vec::new(),
            (types, Some(names)) => {
                if names.len() != types.len() {
                    return err!("`{name}`: mismatched names and types of the fields");
                }

                let other = fallback.get(name.as_str());
                let mut fields = Vec::new();
                for (i, (name, typ)) in std::iter::zip(names, types).enumerate() {
                    let name = name
                        .clone()
                        .or_else(|| other?.get(i)?.clone())
                        .unwrap_or(format!("_arg{i}"));
                    fields.push((name, typ));
                }

                fields
            }
            _ => return err!("`{name}` has no encoding"),
        };

        decoder.constructors.push(ir::DecoderConstructor {
            name: name.clone(),
            fields,
            packed: Vec::new(),
        });
    }

    // 2. the rules
    let mut converters = BTreeMap::<String, ir::Converter>::new();
    for mapping in &mappings {
        let rules = match mapping.width {
            16 => &mut decoder.rules16,
            32 => &mut decoder.rules32,
            width => return err!("`{}`: unexpected width {width}", mapping.name),
        };

        for pair in &mapping.pairs {
            let call = pair.value.as_fn_call()?;
            if ILLEGAL.contains(&call.name.as_str()) {
                continue;
            }

            let signature = &signatures.0[&call.name];
            let rule = rule(pair, mapping.width, signature, &mut converters, types, sail)
                .map_err(|e| format!("clause of `{}`: {e}", call.name))?;
            rules.push(rule);
        }
    }

    // an integer is `u8` for `word_width` and `usize` for a plain integer, the
    // field which uses the converter decides
    let mut int_types = BTreeMap::<String, ir::Ty>::new();
    for rule in decoder.rules16.iter().chain(&decoder.rules32) {
        let constructor = decoder
            .constructors
            .iter()
            .find(|c| c.name == rule.constructor)
            .ok_or("unknown constructor")?;

        for ((_, field_type), operand) in constructor.fields.iter().zip(&rule.operands) {
            let ir::Operand::Variable(variable) = operand else {
                continue;
            };

            let function = rule.bindings.iter().find_map(|b| match &b.source {
                ir::BindingSource::Convert { function, .. } if &b.name == variable => {
                    Some(function)
                }
                _ => None,
            });
            let Some(function) = function else {
                continue;
            };

            if converters[function].result != ir::Ty::Int {
                continue;
            }

            if let Some(known) = int_types.insert(function.clone(), field_type.clone()) {
                if &known != field_type {
                    return err!("`{function}` gives {known:?} and {field_type:?}");
                }
            }
        }
    }

    for (function, typ) in int_types {
        if let Some(converter) = converters.get_mut(&function) {
            converter.result = typ;
        }
    }

    decoder.converters = converters.into_values().collect();

    for packing in packed {
        pack(&mut decoder, packing)?;
    }

    if bit_flags {
        use_bool_for_bits(&mut decoder)?;
    }

    decoder.tree16 = super::tree::build(&decoder.rules16, &decoder.converters, 16);
    decoder.tree32 = super::tree::build(&decoder.rules32, &decoder.converters, 32);

    Ok(decoder)
}

/// Remembers the names of the arguments: a symbol, or the variable of a
/// concatenation such as `imm @ 0b0`. The other arguments are constants in some
/// clauses and have the name from the other ones.
fn update_names(names: &mut Vec<Option<String>>, args: &[Value]) -> crate::Result<()> {
    if names.is_empty() {
        names.resize(args.len(), None);
    }

    if names.len() != args.len() {
        return err!("incompatible number of arguments");
    }

    for (i, arg) in args.iter().enumerate() {
        let name = match arg {
            Value::Symbol(name) => name,
            Value::BinaryConcatenation(bc) => {
                let mut symbols = bc.0.iter().filter_map(|part| match part {
                    Value::Symbol(name) => Some(name),
                    Value::Cast(inner, _) => inner.as_symbol().ok(),
                    _ => None,
                });

                match (symbols.next(), symbols.next()) {
                    (Some(name), None) => name,
                    // only constants
                    (None, _) => continue,
                    // such as `a @ b`, the name comes from the assembly
                    _ => continue,
                }
            }
            _ => continue,
        };

        match &names[i] {
            Some(existing) if existing != name => {
                return err!("argument #{i}: names `{existing}` and `{name}` differ");
            }
            _ => names[i] = Some(name.clone()),
        }
    }

    Ok(())
}

/// Makes the fields of one bit, such as `vm`, `bool`: a `BitVector` takes 4 bytes,
/// and a variant with a few of them would be larger than the others. The value is
/// `true` if the bit is set.
fn use_bool_for_bits(decoder: &mut ir::Decoder) -> crate::Result<()> {
    for constructor in &mut decoder.constructors {
        let flags: Vec<usize> = constructor
            .fields
            .iter()
            .enumerate()
            .filter(|(_, (_, typ))| *typ == ir::Ty::Bits(1))
            .map(|(i, _)| i)
            .collect();

        for rule in decoder.rules16.iter_mut().chain(&mut decoder.rules32) {
            if rule.constructor != constructor.name {
                continue;
            }

            for &i in &flags {
                rule.operands[i] = match &rule.operands[i] {
                    ir::Operand::Variable(name) => ir::Operand::Flag(name.clone()),
                    ir::Operand::Constant(ir::Constant::Bits(bv)) => {
                        ir::Operand::Constant(ir::Constant::Bool(bv.val != 0))
                    }
                    other => return err!("`{}`: cannot make {other:?} a flag", rule.constructor),
                };
            }
        }

        for i in flags {
            constructor.fields[i].1 = ir::Ty::Bool;
        }
    }

    Ok(())
}

/// Replaces the first fields of the constructor, and the operands of its rules,
/// with one field.
fn pack(decoder: &mut ir::Decoder, packing: &Packing) -> crate::Result<()> {
    let Some(constructor) = decoder
        .constructors
        .iter_mut()
        .find(|c| c.name == packing.constructor)
    else {
        return err!("cannot pack `{}`: no such constructor", packing.constructor);
    };

    if constructor.fields.len() < packing.count {
        return err!("`{}` has too few fields to pack", packing.constructor);
    }

    let names: Vec<String> = constructor
        .fields
        .drain(..packing.count)
        .map(|(name, _)| name)
        .collect();
    constructor.fields.insert(
        0,
        (
            packing.name.to_owned(),
            ir::Ty::Named(packing.typename.to_owned()),
        ),
    );
    constructor.packed = names;

    for rule in decoder.rules16.iter_mut().chain(&mut decoder.rules32) {
        if rule.constructor != packing.constructor {
            continue;
        }

        let widths: BTreeMap<&str, usize> = rule
            .bindings
            .iter()
            .filter_map(|b| match &b.source {
                ir::BindingSource::Bits { width, .. } => Some((b.name.as_str(), *width)),
                _ => None,
            })
            .collect();

        let mut parts = Vec::new();
        let mut total = 0;
        for operand in rule.operands.drain(..packing.count) {
            let operand_parts = match operand {
                ir::Operand::Variable(name) => vec![ir::ConcatPart::Variable(name)],
                ir::Operand::Concat(parts) => parts,
                other => return err!("cannot pack {other:?}"),
            };

            for part in &operand_parts {
                total += match part {
                    ir::ConcatPart::Constant(bv) => bv.bit_width,
                    ir::ConcatPart::Variable(name) => match widths.get(name.as_str()) {
                        Some(width) => *width,
                        None => return err!("`{name}` is not a bit vector"),
                    },
                };
            }
            parts.extend(operand_parts);
        }

        if total != packing.width {
            return err!(
                "`{}`: the packed fields have {total} bits, expected {}",
                packing.constructor,
                packing.width
            );
        }

        rule.operands.insert(
            0,
            ir::Operand::Wrapped {
                typename: packing.typename.to_owned(),
                parts,
            },
        );
    }

    Ok(())
}

fn field_types(typ: &Type) -> crate::Result<Vec<ir::Ty>> {
    match typ {
        Type::Unit => Ok(Vec::new()),
        Type::Tuple(types) => types.iter().map(lower::typ).collect(),
        _ => Ok(vec![lower::typ(typ)?]),
    }
}

/// The types of the arguments of a constructor.
fn argument_types(typ: &Type) -> Vec<&Type> {
    match typ {
        Type::Unit => Vec::new(),
        Type::Tuple(types) => types.iter().collect(),
        _ => vec![typ],
    }
}

fn rule(
    pair: &BinaryPair,
    width: usize,
    signature: &Type,
    converters: &mut BTreeMap<String, ir::Converter>,
    types: &mut TypesRepository,
    sail: &Sail,
) -> crate::Result<ir::DecoderRule> {
    let call = pair.value.as_fn_call()?;
    let bits = pair.bits.as_binary_concatenation()?;

    let mut mask = 0_u32;
    let mut value = 0_u32;
    let mut bindings = Vec::<ir::Binding>::new();
    // the slices of the variables which are built from the bits
    let mut variables = BTreeMap::<String, Vec<ir::Slice>>::new();

    let mut lo = 0_usize;
    for item in bits.0.iter().rev() {
        let field_width = match item {
            Value::BitVector(bv) => {
                mask |= (bv.mask() as u32) << lo;
                value |= (bv.val as u32) << lo;

                bv.bit_width
            }
            Value::FunctionInvocation(f) => {
                let [Value::Symbol(name)] = f.args.as_slice() else {
                    return err!("unsupported arguments of `{}`", f.name);
                };

                let converter = converter(&f.name, converters, types, sail)?;
                bindings.push(ir::Binding {
                    name: name.clone(),
                    source: ir::BindingSource::Convert {
                        function: f.name.clone(),
                        word_lo: lo,
                        width: converter.width,
                    },
                });

                converter.width
            }
            Value::Cast(inner, Type::BitVector(w)) => {
                let name = inner.as_symbol()?;
                variables.entry(name.clone()).or_default().push(ir::Slice {
                    word_lo: lo,
                    width: *w,
                    var_lo: 0,
                });

                *w
            }
            Value::Builtin(Builtin::SubVector {
                binding,
                lo: from,
                hi,
            }) => {
                let w = hi - from + 1;
                variables
                    .entry(binding.clone())
                    .or_default()
                    .push(ir::Slice {
                        word_lo: lo,
                        width: w,
                        var_lo: *from,
                    });

                w
            }
            _ => return err!("unsupported element of the encoding: {item:?}"),
        };

        lo += field_width;
    }

    if lo != width {
        return err!("the encoding has {lo} bits, expected {width}");
    }

    let mut widths = BTreeMap::<String, usize>::new();
    for (name, slices) in variables {
        let width = bits_width(&name, &slices)?;
        widths.insert(name.clone(), width);
        bindings.push(ir::Binding {
            name,
            source: ir::BindingSource::Bits { width, slices },
        });
    }

    let mut seen = std::collections::BTreeSet::new();
    for binding in &bindings {
        if !seen.insert(&binding.name) {
            return err!("`{}` is bound twice", binding.name);
        }
    }

    let argument_types = argument_types(signature);
    if argument_types.len() != call.args.len()
        && !(call.args.is_empty() && argument_types.len() == 1)
    {
        // `PAUSE(())` has no arguments in the model, but a unit type
        return err!("expected {} arguments", argument_types.len());
    }

    let mut operands = Vec::new();
    for (i, arg) in call.args.iter().enumerate() {
        operands.push(operand(arg, argument_types[i], &seen, &widths)?);
    }

    let guards = lower::guards(pair.cond.as_ref(), sail)?;

    Ok(ir::DecoderRule {
        constructor: call.name.clone(),
        mask,
        value,
        bindings,
        guards,
        operands,
    })
}

/// The width of a variable assembled from slices, which must not have gaps or
/// overlap.
fn bits_width(name: &str, slices: &[ir::Slice]) -> crate::Result<usize> {
    let width = slices.iter().map(|s| s.var_lo + s.width).max().unwrap_or(0);
    let covered: usize = slices.iter().map(|s| s.width).sum();

    if covered != width {
        return err!("slices of `{name}` do not cover its {width} bits exactly once");
    }

    // equal totals and no overlap: sort and check the ends
    let mut sorted: Vec<_> = slices.iter().collect();
    sorted.sort_by_key(|s| s.var_lo);
    let mut next = 0;
    for slice in sorted {
        if slice.var_lo != next {
            return err!("slices of `{name}` overlap or have a gap at bit {next}");
        }
        next += slice.width;
    }

    Ok(width)
}

fn operand(
    arg: &Value,
    typ: &Type,
    bound: &std::collections::BTreeSet<&String>,
    widths: &BTreeMap<String, usize>,
) -> crate::Result<ir::Operand> {
    match arg {
        Value::Symbol(name) => {
            if !bound.contains(name) {
                return err!("`{name}` is not in the encoding");
            }

            Ok(ir::Operand::Variable(name.clone()))
        }
        Value::BitVector(_) | Value::Boolean(_) | Value::EnumLabel(_) => {
            Ok(ir::Operand::Constant(lower::constant(arg)?))
        }
        Value::BinaryConcatenation(bc) => {
            let bc = if bc.needs_normalisation() {
                bc.normalize(typ)?
            } else {
                bc.clone()
            };

            let mut parts = Vec::new();
            let mut total = 0;
            for item in &bc.0 {
                match item {
                    Value::BitVector(bv) => {
                        total += bv.bit_width;
                        parts.push(ir::ConcatPart::Constant(bv.clone()));
                    }
                    Value::Cast(inner, Type::BitVector(w)) => {
                        let name = inner.as_symbol()?;
                        if widths.get(name) != Some(w) {
                            return err!("`{name}` is not {w} bits wide in the encoding");
                        }

                        total += w;
                        parts.push(ir::ConcatPart::Variable(name.clone()));
                    }
                    _ => return err!("unsupported part of a concatenation: {item:?}"),
                }
            }

            if total != typ.as_bitvector()? {
                return err!("concatenation has {total} bits, the type {typ:?}");
            }

            Ok(ir::Operand::Concat(parts))
        }
        _ => err!("unsupported argument {arg:?}"),
    }
}

/// Turns the names of enumeration labels in the fields of a structure into labels.
fn qualify(constant: ir::Constant, types: &TypesRepository) -> ir::Constant {
    let ir::Constant::Struct { typename, fields } = constant else {
        return constant;
    };

    let fields = fields
        .into_iter()
        .map(|(name, value)| {
            let field_type = types
                .structs
                .get(&typename)
                .and_then(|s| s.fields.get(&name));
            let value = match (value, field_type) {
                (ir::Constant::Name(label), Some(Type::Enum(typename))) => ir::Constant::Label {
                    typename: typename.clone(),
                    label,
                },
                (value, _) => value,
            };

            (name, value)
        })
        .collect();

    ir::Constant::Struct { typename, fields }
}

/// Returns the converter, adding it to the list if it is new.
fn converter<'a>(
    name: &str,
    converters: &'a mut BTreeMap<String, ir::Converter>,
    types: &mut TypesRepository,
    sail: &Sail,
) -> crate::Result<&'a ir::Converter> {
    if !converters.contains_key(name) {
        let signature = sail.mapping_signature(name)?;
        let (value_type, width) = signature.binary_value_type_and_width()?;
        let (value_type, width) = (value_type.clone(), width);

        let register =
            matches!(&value_type, Type::Ident(t) if REGISTER_TYPES.contains(&t.as_str()));
        let converter = if register {
            ir::Converter {
                name: name.to_owned(),
                width,
                result: lower::typ(&value_type)?,
                table: None,
            }
        } else {
            let mapping = types.binary_mapping(name, sail)?.clone();
            let mut table = Vec::new();
            for pair in &mapping.pairs {
                if pair.cond.is_some() {
                    return err!("`{name}` has a condition");
                }

                let bits = pair.bits.as_bitvector()?.clone();
                let value = match (&pair.value, &mapping.value_type) {
                    (Value::Symbol(label), Type::Enum(typename)) => ir::Constant::Label {
                        typename: typename.clone(),
                        label: label.clone(),
                    },
                    (value, _) => qualify(lower::constant(value)?, types),
                };
                table.push((bits, value));
            }

            ir::Converter {
                name: name.to_owned(),
                width,
                result: lower::typ(&mapping.value_type)?,
                table: Some(table),
            }
        };

        converters.insert(name.to_owned(), converter);
    }

    Ok(&converters[name])
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::model::BitVector;

    const CODE: &str = r#"
        type word = bits(32)
        type half = bits(16)
        enum bop = {BEQ, BNE}
        enum sop = {SLLI, SRLI}
        union instruction = {
          ILLEGAL : word,
          C_ILLEGAL : half,
          BTYPE : (bits(13), regidx, regidx, bop),
          SHIFT : (bits(6), regidx, sop),
          ECALL : unit,
          C_ADDI : (bits(6), regidx)
        }

        val encdec_reg : regidx <-> bitvector(5)
        mapping encdec_reg = { Regidx(r) <-> r }

        val encdec_bop : bop <-> bitvector(3)
        mapping encdec_bop = { BEQ <-> 0b000, BNE <-> 0b001 }

        val encdec : instruction <-> bitvector(32)
        mapping encdec = {
          ECALL() <-> 0b000000000000 @ 0b00000 @ 0b000 @ 0b00000 @ 0b1110011,
          BTYPE(imm @ 0b0, rs2, rs1, op) <-> imm[11 .. 11] @ imm[9 .. 4] @ encdec_reg(rs2) @ encdec_reg(rs1) @ encdec_bop(op) @ imm[3 .. 0] @ imm[10 .. 10] @ 0b1100011,
          SHIFT(shamt, rs1, SLLI) <-> 0b000000 @ (shamt : bitvector(6)) @ encdec_reg(rs1) @ 0b001 @ 0b00000 @ 0b0010011,
          ILLEGAL(s) <-> s
        }

        val encdec_compressed : instruction <-> bitvector(16)
        mapping encdec_compressed = {
          C_ADDI(imm, rsd) if currentlyEnabled(Ext_Zca) <-> 0b000 @ imm[5 .. 5] @ encdec_reg(rsd) @ imm[4 .. 0] @ 0b01,
          C_ILLEGAL(s) <-> s
        }
    "#;

    fn decoder() -> crate::Result<ir::Decoder> {
        let sail = Sail::new(CODE.to_owned()).unwrap();
        let mut types = TypesRepository::default();
        let mut signatures = sail.get_union("instruction")?;
        for typ in signatures.0.values_mut() {
            match typ {
                Type::Ident(name) => {
                    if let Some(new) = types.resolve_identifier(name, &sail)? {
                        *typ = new;
                    }
                }
                Type::Tuple(items) => {
                    for item in items.iter_mut() {
                        if let Type::Ident(name) = item {
                            if let Some(new) = types.resolve_identifier(name, &sail)? {
                                *item = new;
                            }
                        }
                    }
                }
                _ => (),
            }
        }

        let mut mappings = Vec::new();
        for name in ["encdec", "encdec_compressed"] {
            let mapping = sail.mapping(name)?.expand()?;
            mappings.push(BinaryMapping::try_from(mapping)?);
        }

        build(&mappings, &[], &signatures, &mut types, &[], false, &sail)
    }

    #[test]
    fn test_decoder() {
        let decoder = decoder().unwrap();

        assert_eq!(decoder.rules16.len(), 1);
        assert_eq!(decoder.rules32.len(), 3);
        // ILLEGAL and C_ILLEGAL are not variants
        let names: Vec<_> = decoder.constructors.iter().map(|c| &c.name).collect();
        assert_eq!(names, ["BTYPE", "C_ADDI", "ECALL", "SHIFT"]);

        let btype = &decoder.constructors[0];
        let fields: Vec<_> = btype.fields.iter().map(|(name, _)| name).collect();
        assert_eq!(fields, ["imm", "rs2", "rs1", "op"]);
        assert_eq!(decoder.constructors[2].fields, []);
    }

    #[test]
    fn test_rule_with_slices() {
        let decoder = decoder().unwrap();
        let rule = &decoder.rules32[1];

        assert_eq!(rule.constructor, "BTYPE");
        assert_eq!(rule.mask, 0b1111111);
        assert_eq!(rule.value, 0b1100011);

        let imm = rule.bindings.iter().find(|b| b.name == "imm").unwrap();
        let slice = |word_lo, width, var_lo| ir::Slice {
            word_lo,
            width,
            var_lo,
        };
        assert_eq!(
            imm.source,
            ir::BindingSource::Bits {
                width: 12,
                slices: vec![
                    slice(7, 1, 10),
                    slice(8, 4, 0),
                    slice(25, 6, 4),
                    slice(31, 1, 11)
                ]
            }
        );

        let want = ir::Operand::Concat(vec![
            ir::ConcatPart::Variable("imm".to_owned()),
            ir::ConcatPart::Constant(BitVector::try_new(0, 1).unwrap()),
        ]);
        assert_eq!(rule.operands[0], want);
    }

    #[test]
    fn test_constant_operand_and_converters() {
        let decoder = decoder().unwrap();
        let rule = &decoder.rules32[2];

        let want = ir::Operand::Constant(ir::Constant::Label {
            typename: "sop".to_owned(),
            label: "SLLI".to_owned(),
        });
        assert_eq!(rule.operands[2], want);

        let names: Vec<_> = decoder.converters.iter().map(|c| &c.name).collect();
        assert_eq!(names, ["encdec_bop", "encdec_reg"]);
        assert!(decoder.converters[1].table.is_none());
        assert_eq!(decoder.converters[0].table.as_ref().unwrap().len(), 2);
    }

    /// Decodes the whole Sail dump, if the repository has it.
    #[test]
    fn test_sail_dump() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let assets = root.join("assets");
        if !assets.join("dump.sail").exists() {
            return;
        }

        let assembler = crate::generator::build(
            &assets.join("dump.sail"),
            &assets.join("dump.sail.version"),
            &assets.join("pseudoinstructions.sail"),
            &assets.join("udb"),
        )
        .unwrap();
        let decoder = &assembler.decoder;

        // every variant has a rule
        for constructor in &decoder.constructors {
            let used = decoder
                .rules16
                .iter()
                .chain(&decoder.rules32)
                .any(|rule| rule.constructor == constructor.name);
            assert!(used, "{} has no rule", constructor.name);
        }

        // the lowest bits tell the length; a converter may fix them, as
        // `encdec_uop` of `UTYPE`
        for rule in &decoder.rules16 {
            assert!(rule.mask & 0b11 != 0b11 || rule.value & 0b11 != 0b11);
        }
        for rule in &decoder.rules32 {
            assert!(rule.mask & 0b11 != 0b11 || rule.value & 0b11 == 0b11);
        }

        let fields = |name: &str| -> Vec<&str> {
            let c = decoder
                .constructors
                .iter()
                .find(|c| c.name == name)
                .unwrap();
            c.fields.iter().map(|(name, _)| name.as_str()).collect()
        };
        assert_eq!(fields("BTYPE"), ["imm", "rs2", "rs1", "op"]);
        assert_eq!(fields("ECALL"), [] as [&str; 0]);
        assert_eq!(fields("ZIMOP_MOP_R"), ["mop", "rs1", "rd"]);
        // the fields of `vtype` are packed
        assert_eq!(fields("VSETVLI"), ["vtype", "rs1", "rd"]);
        assert_eq!(fields("VSETIVLI"), ["vtype", "uimm", "rd"]);
        let vsetvli = decoder.constructors.iter().find(|c| c.name == "VSETVLI");
        assert_eq!(vsetvli.unwrap().packed, ["vtr", "ma", "ta", "sew", "lmul"]);
    }

    #[test]
    fn test_guard() {
        let decoder = decoder().unwrap();

        assert_eq!(decoder.rules16[0].guards.len(), 1);
    }
}
