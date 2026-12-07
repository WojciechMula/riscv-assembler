//! Converts the instructions described with Sail structures into the
//! intermediate model.

use crate::err;
use crate::errfmt;
use crate::generator::csr::CsrList;
use crate::generator::resolve_conditions::REGISTER_CONSTANTS;
use crate::generator::resolve_conditions::resolve_arch_condition;
use crate::generator::resolve_conditions::simplify_condition;
use crate::generator::resolve_conditions::translate_condition;
use crate::generator::rust::evaluate_bitvector_cast;
use crate::generator::rust_signature::RustSignatureBuilder;
use crate::ir;
use crate::model::BinaryConcatenation;
use crate::model::BinaryConstructor;
use crate::model::Builtin;
use crate::model::FunctionInvocation;
use crate::model::Instruction;
use crate::model::MappingSignature;
use crate::model::Type;
use crate::model::Union;
use crate::model::Value;
use crate::sail::Sail;
use log::debug;
use log::error;

pub fn encoder_name(instr: &Instruction) -> String {
    format!("encode_{}", instr.constructor.name.to_lowercase())
}

pub fn typ(typ: &Type) -> crate::Result<ir::Ty> {
    match typ {
        Type::Ident(name) | Type::Enum(name) | Type::Struct(name) => {
            Ok(ir::Ty::Named(name.clone()))
        }
        Type::BitVector(width) => Ok(ir::Ty::Bits(*width)),
        Type::Boolean => Ok(ir::Ty::Bool),
        Type::Integer => Ok(ir::Ty::Int),
        _ => err!("unsupported type `{typ:?}`"),
    }
}

fn constant(value: &Value) -> crate::Result<ir::Constant> {
    match value {
        Value::Symbol(name) => Ok(ir::Constant::Name(name.clone())),
        Value::Boolean(flag) => Ok(ir::Constant::Bool(*flag)),
        Value::Integer(value) => Ok(ir::Constant::Int(*value)),
        Value::BitVector(bv) => Ok(ir::Constant::Bits(bv.clone())),
        Value::EnumLabel(el) => Ok(ir::Constant::Label {
            typename: el.typename.clone(),
            label: el.label.clone(),
        }),
        Value::Struct(structure) => Ok(ir::Constant::Struct {
            typename: structure.typename.clone(),
            fields: structure
                .values
                .iter()
                .map(|(name, value)| Ok((name.clone(), constant(value)?)))
                .collect::<crate::Result<_>>()?,
        }),
        _ => err!("unsupported value {value:?}"),
    }
}

fn guards(cond: Option<&Value>, sail: &Sail) -> crate::Result<Vec<ir::Guard>> {
    let Some(cond) = cond else {
        return Ok(Vec::new());
    };

    Ok(translate_condition(cond, sail)?
        .into_iter()
        .map(|c| ir::Guard {
            expr: c.expr,
            message: c.error_msg,
        })
        .collect())
}

/// One syntax of an instruction.
pub fn variant(
    instruction: &Instruction,
    csr: &CsrList,
    sail: &Sail,
) -> crate::Result<ir::Variant> {
    let constants = instruction
        .constants
        .iter()
        .map(|(name, value)| Ok((name.clone(), constant(value)?)))
        .collect::<crate::Result<_>>()?;

    let mut args = Vec::new();
    for arg in &instruction.constructor.args {
        args.push(match arg {
            // a register such as `ra`, not an operand
            Value::Symbol(name)
                if is_register(name) && !instruction.constants.contains_key(name) =>
            {
                ir::Arg::Constant(ir::Constant::Name(name.clone()))
            }
            Value::Symbol(binding) => ir::Arg::Var(binding.clone()),
            Value::Boolean(_) | Value::Integer(_) | Value::BitVector(_) | Value::EnumLabel(..) => {
                ir::Arg::Constant(constant(arg)?)
            }
            Value::Cast(value, typ) => ir::Arg::Truncated(evaluate_bitvector_cast(value, typ)?),
            Value::Builtin(Builtin::NamedCsr { name }) => {
                let Some(code) = csr.names.get(name) else {
                    return err!("unknown CSR {name:?}");
                };

                ir::Arg::Csr {
                    name: name.clone(),
                    code: *code,
                }
            }
            _ => return err!("unsupported {arg:?}"),
        });
    }

    Ok(ir::Variant {
        constructor: instruction.constructor.name.clone(),
        constants,
        steps: steps(&instruction.string.args, sail)?,
        guards: guards(instruction.string.cond.as_ref(), sail)?,
        encoder: encoder_name(instruction),
        args,
        requirements: Vec::new(),
        modes: Vec::new(),
    })
}

fn is_register(name: &str) -> bool {
    name == "x0" || REGISTER_CONSTANTS.contains(&name)
}

/// How the operands are written.
fn steps(args: &[Value], sail: &Sail) -> crate::Result<Vec<ir::Step>> {
    let mut result = Vec::new();

    for (index, val) in args.iter().enumerate() {
        match val {
            Value::Builtin(b) => {
                let operand = |binding: &String, width: usize, kind| ir::Step::Operand {
                    binding: binding.clone(),
                    typ: Some(ir::Ty::Bits(width)),
                    kind,
                    split: None,
                };

                match b {
                    Builtin::Separator => result.push(ir::Step::Comma),
                    Builtin::Space | Builtin::OptionalSpace => {
                        // Spaces are not allowed around parentheses, only
                        // `offset(base)` is accepted.
                        let is_paren = |v: Option<&Value>| matches!(v, Some(Value::String(s)) if s == "(" || s == ")");
                        let before = index.checked_sub(1).and_then(|i| args.get(i));
                        if !is_paren(before) && !is_paren(args.get(index + 1)) {
                            result.push(ir::Step::Whitespace);
                        }
                    }
                    Builtin::StackPointer => result.push(ir::Step::StackPointer),
                    Builtin::Zero => result.push(ir::Step::Zero),
                    Builtin::OptionalSigned { k, binding } => result.push(operand(
                        binding,
                        *k,
                        ir::OperandKind::OptionalSigned { width: *k },
                    )),
                    Builtin::SignedOrUnsigned { k, binding } => result.push(operand(
                        binding,
                        *k,
                        ir::OperandKind::SignedOrUnsigned { width: *k },
                    )),
                    Builtin::MaybeNonzero { k, binding } => result.push(operand(
                        binding,
                        *k,
                        ir::OperandKind::OptionalUnsigned { width: *k },
                    )),
                    Builtin::CsrName { binding } => {
                        result.push(operand(binding, 12, ir::OperandKind::Csr))
                    }
                    Builtin::Label { binding, bit_width } => result.push(operand(
                        binding,
                        *bit_width,
                        ir::OperandKind::Label { width: *bit_width },
                    )),
                    Builtin::Imm5Plus1 { binding } => {
                        result.push(operand(binding, 5, ir::OperandKind::Imm5Plus1))
                    }
                    Builtin::SubVector { .. } | Builtin::NamedCsr { .. } => {
                        return err!("unexpected `{b:?}`");
                    }
                }
            }
            Value::FunctionInvocation(call) => result.push(conversion(call, sail)?),
            Value::String(fixed) => result.push(ir::Step::Literal(fixed.clone())),
            _ => return err!("unsupported `{val:?}`"),
        }
    }

    Ok(result)
}

/// An operand converted by a Sail mapping, such as `reg_name(rd)`.
fn conversion(call: &FunctionInvocation, sail: &Sail) -> crate::Result<ir::Step> {
    let FunctionInvocation { name, args } = call;
    let sig = sail.mapping_signature(name)?;

    crate::assert_equals(args.len(), 1, errfmt!("{name} {sig:?}"))?;
    let binding = match &args[0] {
        Value::Symbol(binding) => binding.clone(),
        Value::BinaryConcatenation(_) | Value::Tuple(_) => "tmp".to_owned(),
        _ => return err!("unsupported `{:?}`", args[0]),
    };

    let (kind, bound) = match is_number_conversion(name, &sig) {
        Some((width, true)) => (ir::OperandKind::Signed { width }, true),
        Some((width, false)) => (ir::OperandKind::Unsigned { width }, true),
        None => (
            ir::OperandKind::Named {
                parser: name.clone(),
            },
            matches!(args[0], Value::Symbol(_)),
        ),
    };

    let typ = if bound {
        Some(typ(sig.string_value_type()?)?)
    } else {
        None
    };

    let split = match &args[0] {
        Value::BinaryConcatenation(bc) => {
            let normalized;
            let bc = if bc.needs_normalisation() {
                normalized = bc.normalize(sig.string_value_type()?)?;
                &normalized
            } else {
                bc
            };

            Some(ir::Split::Bits(pieces(bc)?))
        }
        Value::Tuple(args) => {
            let types = sig.string_value_type()?.as_tuple()?;
            if args.len() != types.len() {
                return err!("incompatible values and type: `{args:?}` and `{types:?}`");
            }

            let mut fields = Vec::new();
            for i in (0..args.len()).rev() {
                fields.push((args[i].as_symbol()?.clone(), types[i].as_bitvector()?));
            }

            Some(ir::Split::Fields(fields))
        }
        _ => None,
    };

    Ok(ir::Step::Operand {
        binding,
        typ,
        kind,
        split,
    })
}

/// Pieces of an assignment like:
///
/// ```text
/// (name : bitvector(5)) @ 0b111 = binding
/// ```
fn pieces(bc: &BinaryConcatenation) -> crate::Result<Vec<ir::Piece>> {
    let mut result = Vec::new();

    let mut lo = 0;
    for val in bc.0.iter().rev() {
        match val {
            Value::BitVector(bv) => {
                result.push(ir::Piece::Constant {
                    lo,
                    bits: bv.clone(),
                });
                lo += bv.bit_width;
            }
            Value::Cast(symbol, typ) => {
                let width = typ.as_bitvector()?;
                result.push(ir::Piece::Variable {
                    lo,
                    width,
                    name: symbol.as_ref().as_symbol()?.clone(),
                });
                lo += width;
            }
            _ => return err!("unexpected {val:?}"),
        }
    }

    Ok(result)
}

pub fn encoder(
    name: String,
    instruction: &Instruction,
    signatures: &Union,
    sail: &Sail,
) -> crate::Result<ir::Encoder> {
    let constr_name = &instruction.binary[0].constr.name;
    let Some(sail_sig) = signatures.0.get(constr_name) else {
        error!("{instruction:?}");
        return err!("signature for `{constr_name}` not found");
    };

    // 1. find out function signature
    let params = signature(&instruction.binary, sail_sig)?;

    // 2. argument deconstruction (if any)
    let mut splits = Vec::new();
    for (i, item) in instruction.binary[0].constr.args.iter().enumerate() {
        match item {
            Value::Symbol(_) => (),
            Value::EnumLabel(_) => (),
            Value::BitVector(..) => (),
            Value::Boolean(_) => (),
            Value::BinaryConcatenation(bc) => {
                let normalized;
                let bc = if bc.needs_normalisation() {
                    let tuple = instruction.binary[0].signature.as_tuple()?;
                    let typ = tuple.get(i).ok_or("index out of range")?;
                    normalized = bc.normalize(typ)?;
                    &normalized
                } else {
                    bc
                };

                splits.push((params[i].0.clone(), pieces(bc)?));
            }
            _ => return err!("argument #{i}: unexpected argument {item:?}"),
        }
    }

    // 3. actual word assembling
    let body = body(instruction, &params, sail)?;

    Ok(ir::Encoder {
        name,
        params,
        splits,
        body,
    })
}

fn body(
    instruction: &Instruction,
    params: &[(String, ir::Ty)],
    sail: &Sail,
) -> crate::Result<ir::Body> {
    let binary = &instruction.binary;

    if binary.len() == 1 {
        let guards = guards(binary[0].cond.as_ref(), sail)?;

        return Ok(
            if matches!(
                instruction.constructor.name.as_str(),
                "ILLEGAL" | "C_ILLEGAL"
            ) {
                let width = instruction.signature.as_bitvector()?;
                if width != 16 && width != 32 {
                    return err!("unsupported type");
                }

                ir::Body::Verbatim {
                    guards,
                    // it should be BitVector<32> or BitVector<16>
                    variable: binary[0].args[0].as_symbol()?.clone(),
                    width,
                }
            } else {
                ir::Body::Single {
                    guards,
                    word: word(&binary[0], sail)?,
                }
            },
        );
    }

    let (selectors, patterns) = selectors(params, binary)?;
    if selectors.is_empty() {
        // Note: For almost all cases, the invocation of binary constructor
        //       differs, so we can obtain a proper match. However, for the
        //       REV8 the constructors are exactly the same, only the conditions
        //       are used to distinguish the cases. Added minimal code to support
        //       this special case: the mode selects the case, the remaining
        //       parts of its condition are checked afterwards.
        let mut cases = Vec::new();
        for binary in binary {
            let Some(full) = &binary.cond else {
                continue;
            };

            let cond = simplify_condition(full);

            let Some(c) = resolve_arch_condition(&cond) else {
                return err!("{:?} is not a single conditon", cond);
            };

            let when = ir::Guard {
                expr: c.expr,
                message: c.error_msg,
            };
            let mut guards = guards(Some(full), sail)?;
            guards.retain(|guard| guard.expr != when.expr);

            cases.push(ir::ConditionalCase {
                when,
                guards,
                word: word(binary, sail)?,
            });
        }

        let requirements: Vec<&str> = cases.iter().map(|c| c.when.message.as_str()).collect();
        let message = format!(
            "instruction is available conditionally, none of conditions is met: {}",
            requirements.join(" or ")
        );

        return Ok(ir::Body::FirstMet { cases, message });
    }

    let ladder = patterns
        .iter()
        .enumerate()
        .any(|(i, p)| patterns[..i].contains(p));

    // A boolean literal may leave some combinations uncovered, e.g. there is
    // no signed variant of HLVX.
    let fallback = binary
        .iter()
        .any(|b| b.constr.args.iter().any(|v| matches!(v, Value::Boolean(_))));

    let mut cases = Vec::new();
    for (binary, patterns) in std::iter::zip(binary, patterns) {
        cases.push(ir::Case {
            patterns,
            guards: guards(binary.cond.as_ref(), sail)?,
            word: word(binary, sail)?,
        });
    }

    Ok(ir::Body::Switch {
        selectors,
        cases,
        ladder,
        fallback,
    })
}

type Patterns = Vec<Option<ir::Constant>>;

/// Finds out which arguments distinguish the cases, and the values they have in
/// each case.
fn selectors(
    params: &[(String, ir::Ty)],
    constructors: &[BinaryConstructor],
) -> crate::Result<(Vec<ir::Selector>, Vec<Patterns>)> {
    let n = params.len();

    // for the arguments which have to be matched: is it a bit vector
    let mut matched: Vec<Option<bool>> = vec![None; n];
    for binary in constructors {
        crate::assert_equals(n, binary.constr.args.len(), "mismatched lengths".into())?;

        for i in 0..n {
            let arg = &binary.constr.args[i];

            match arg {
                Value::Symbol(ident) => {
                    crate::assert_equals(ident, &params[i].0, "mismached argument names".into())?;
                }
                Value::EnumLabel(..) | Value::Boolean(..) => matched[i] = Some(false),
                Value::BitVector(..) => matched[i] = Some(true),
                _ => {
                    debug!("{:?}", binary.constr);
                    return err!("unexpected {arg:?}");
                }
            }
        }
    }

    let selectors = matched
        .iter()
        .zip(params)
        .filter_map(|(matched, (name, _))| {
            matched.map(|unsigned| ir::Selector {
                param: name.clone(),
                unsigned,
            })
        })
        .collect();

    let mut patterns = Vec::new();
    for binary in constructors {
        let mut row = Vec::new();
        for (matched, arg) in matched.iter().zip(&binary.constr.args) {
            if matched.is_none() {
                continue;
            }

            row.push(match arg {
                Value::Symbol(_) => None,
                _ => Some(constant(arg)?),
            });
        }

        patterns.push(row);
    }

    Ok((selectors, patterns))
}

/// The fields of the instruction word.
fn word(binary: &BinaryConstructor, sail: &Sail) -> crate::Result<ir::Word> {
    let mut result = Vec::new();

    let mut lo = 0;
    for val in binary.args.iter().rev() {
        let (width, source) = match val {
            Value::BitVector(bv) => (bv.bit_width, ir::Source::Constant(bv.clone())),
            Value::FunctionInvocation(call) => {
                let sig = sail.mapping_signature(&call.name)?;
                let (_, width) = sig.binary_value_type_and_width()?;
                let args = call
                    .args
                    .iter()
                    .map(|arg| arg.as_symbol().cloned())
                    .collect::<crate::Result<_>>()?;

                (
                    width,
                    ir::Source::Function {
                        function: call.name.clone(),
                        args,
                    },
                )
            }
            Value::Cast(ident, typ) => (
                typ.as_bitvector()?,
                ir::Source::Variable(ident.as_ref().as_symbol()?.clone()),
            ),
            // its width is not known
            Value::Symbol(ident) => (0, ir::Source::Raw(ident.clone())),
            Value::Builtin(Builtin::SubVector {
                binding,
                lo: from,
                hi,
            }) => (
                hi - from + 1,
                ir::Source::Slice {
                    variable: binding.clone(),
                    from: *from,
                },
            ),
            _ => {
                debug!("{binary:?}");
                return err!("unexpected {val:?}");
            }
        };

        result.push(ir::Field { lo, width, source });
        lo += width;
    }

    Ok(result)
}

fn signature(
    constructors: &[BinaryConstructor],
    sail_type: &Type,
) -> crate::Result<Vec<(String, ir::Ty)>> {
    assert!(!constructors.is_empty());

    let mut builder = RustSignatureBuilder::default();
    for binary in constructors {
        builder.update(&binary.constr.args)?;
    }

    let args = builder.capture();

    if args.is_empty() {
        Ok(vec![])
    } else if args.len() == 1 {
        Ok(vec![(args[0].clone(), typ(sail_type)?)])
    } else {
        let types = sail_type.as_tuple()?;

        if types.len() != args.len() {
            return err!("mismatched argument and types counts");
        }

        std::iter::zip(args, types)
            .map(|(name, t)| Ok((name, typ(t)?)))
            .collect()
    }
}

/// Checks if the function converts numbers, such as `hex_bits_12`, and returns
/// the bit width and signedness of the number.
fn is_number_conversion(sail_fn_name: &str, sig: &MappingSignature) -> Option<(usize, bool)> {
    // Note: other mappings between bit vectors and strings, such as
    // `maybe_vmask`, have their own parsers.
    if !sail_fn_name.starts_with("hex_bits") {
        return None;
    }

    let bit_width = sig.string_value_type().ok()?.as_bitvector().ok()?;

    let is_signed = sail_fn_name.contains("signed");

    Some((bit_width, is_signed))
}
