//! Writes the Rust code of the decoder described by `ir::Decoder`.
//!
//! This is the straightforward version: the rules are tried one by one, in the
//! order of the clauses of Sail.

use crate::generator::code_generator::format_file;
use crate::generator::rust;
use crate::ir;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

pub fn write_file(assembler: &ir::Assembler, output: &Path) -> crate::Result<()> {
    std::fs::write(output, code(assembler)?)?;

    format_file(output)
}

fn code(assembler: &ir::Assembler) -> crate::Result<String> {
    let decoder = &assembler.decoder;
    let mut f = String::new();

    f.push_str("#![allow(clippy::identity_op)]\n");
    f.push_str("#![allow(clippy::redundant_field_names)]\n");
    f.push_str("#![allow(unused_labels)]\n");
    f.push_str("#![allow(clippy::needless_return)]\n");
    f.push_str("#![allow(clippy::upper_case_acronyms)]\n");
    f.push_str("// Code generated automatically; DO NOT EDIT\n");
    f.push_str("use crate::assembler::*;\n");
    f.push_str("use crate::helpers::*;\n");
    for (module, typename) in packed_types() {
        let _ = writeln!(f, "use crate::{module}::{typename};");
    }

    // the types which appear in the instructions
    f.push_str("/// The types of the fields of `Instruction`.\n");
    f.push_str("pub mod types {\n");
    f.push_str("pub use crate::bitvector::BitVector;\n");
    f.push_str("pub use crate::sail_types::*;\n");
    // the structures with the packed fields are written by hand
    for (module, typename) in packed_types() {
        let _ = writeln!(f, "pub use crate::{module}::{typename};");
    }
    for e in &assembler.enums {
        let _ = writeln!(f, "pub use crate::assembler::{};", e.name);
    }
    for s in &assembler.structs {
        let _ = writeln!(f, "pub use crate::assembler::{};", s.name);
    }
    f.push_str("}\n");

    f.push_str(INSTRUCTION_DOC);
    f.push_str("#[derive(Debug, Clone, PartialEq, Eq)]\n");
    f.push_str("#[allow(non_camel_case_types)]\n");
    f.push_str("pub enum Instruction {\n");
    for constructor in &decoder.constructors {
        if constructor.fields.is_empty() {
            let _ = writeln!(f, "{},", constructor.name);
        } else {
            let _ = writeln!(f, "{} {{", constructor.name);
            for (name, typ) in &constructor.fields {
                let _ = writeln!(f, "{name}: {},", field_type(typ));
            }
            f.push_str("},\n");
        }
    }
    f.push_str("}\n");

    f.push_str(&emit_encode(assembler)?);

    f.push_str(DECODE);

    let converters: BTreeMap<_, _> = decoder.converters.iter().map(|c| (&c.name, c)).collect();
    for (width, rules) in [(16, &decoder.rules16), (32, &decoder.rules32)] {
        let _ = writeln!(
            f,
            "/// Decodes a {width}-bit instruction, in the order of the clauses of Sail."
        );
        f.push_str("#[doc(hidden)]\n");
        let _ = writeln!(
            f,
            "pub fn decode{width}_simple(word: u32, ctx: &Context) -> Option<Instruction> {{"
        );
        if width == 16 {
            f.push_str("let word = word & 0xffff;\n");
        }
        for rule in rules {
            f.push_str(&emit_rule(rule, 0, &decoder.constructors, &converters)?);
        }
        f.push_str("let _ = (word, ctx);\nNone\n}\n");
    }

    for (width, tree) in [(16, &decoder.tree16), (32, &decoder.tree32)] {
        let _ = writeln!(
            f,
            "fn decode{width}(word: u32, ctx: &Context) -> Option<Instruction> {{"
        );
        if width == 16 {
            f.push_str("let word = word & 0xffff;\n");
        }
        f.push_str("let _ = (word, ctx);\n");
        f.push_str(&emit_node(tree, &decoder.constructors, &converters)?);
        f.push_str("}\n");
    }

    for converter in &decoder.converters {
        f.push_str(&emit_converter(converter));
    }

    Ok(f)
}

const INSTRUCTION_DOC: &str =
    "/// A decoded instruction. It mirrors `union instruction` of the Sail model:
/// the names of the variants and of their types are the same, and so are the
/// fields. Immediates are raw bits, not sign-extended, and they have the implicit
/// zeros at the bottom (a branch offset has 13 bits). Compressed instructions
/// are not expanded.
";

const DECODE: &str = "/// Decodes an instruction.
///
/// An instruction of 16 bits is recognised by `word & 0b11 != 0b11`; the upper
/// half of such a word is ignored. Returns `None` for an illegal instruction,
/// for an instruction of an extension which is not enabled in `ctx`, and for the
/// instructions longer than 32 bits.
pub fn decode(word: u32, ctx: &Context) -> Option<Instruction> {
    if word & 0b11 != 0b11 {
        decode16(word, ctx)
    } else {
        decode32(word, ctx)
    }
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
";

/// Tells if the code of the rule may not return, and let the next rule try.
fn can_fail(
    rule: &ir::DecoderRule,
    tested: u32,
    converters: &BTreeMap<&String, &ir::Converter>,
) -> bool {
    rule.mask & !tested != 0
        || !rule.guards.is_empty()
        || rule.bindings.iter().any(|b| match &b.source {
            ir::BindingSource::Convert { function, .. } => converters[function].table.is_some(),
            _ => false,
        })
}

/// An expression with the result of the node.
fn emit_node(
    node: &ir::Node,
    constructors: &[ir::DecoderConstructor],
    converters: &BTreeMap<&String, &ir::Converter>,
) -> crate::Result<String> {
    let mut f = String::new();

    match node {
        ir::Node::Leaf { tested, rules } => {
            let mut falls_through = true;
            for rule in rules {
                f.push_str(&emit_rule(rule, *tested, constructors, converters)?);

                // the rest is not reachable
                if !can_fail(rule, *tested, converters) {
                    falls_through = false;
                    break;
                }
            }

            if falls_through {
                f.push_str("None\n");
            }
        }
        ir::Node::Switch {
            mask,
            arms,
            otherwise,
        } => {
            let _ = writeln!(f, "match word & {mask:#x} {{");
            for (value, child) in arms {
                let _ = writeln!(f, "{value:#x} => {{");
                f.push_str(&emit_node(child, constructors, converters)?);
                f.push_str("}\n");
            }
            f.push_str("_ => {\n");
            f.push_str(&emit_node(otherwise, constructors, converters)?);
            f.push_str("}\n}\n");
        }
    }

    Ok(f)
}

/// An integer is `u8` here, while the encoders take `usize`: the 8 bytes of
/// `usize` would make every instruction 16 bytes (see `emit_encode`).
fn field_type(typ: &ir::Ty) -> String {
    match typ {
        ir::Ty::Int => "u8".to_owned(),
        _ => rust::typename(typ),
    }
}

fn emit_rule(
    rule: &ir::DecoderRule,
    tested: u32,
    constructors: &[ir::DecoderConstructor],
    converters: &BTreeMap<&String, &ir::Converter>,
) -> crate::Result<String> {
    let mut f = String::new();

    let _ = writeln!(f, "'rule: {{");
    // a converter may fix all the bits, as `encdec_uop` of `UTYPE`
    let mask = rule.mask & !tested;
    if mask != 0 {
        let _ = writeln!(
            f,
            "if word & {mask:#x} != {:#x} {{ break 'rule; }}",
            rule.value & mask
        );
    }

    let mut widths = BTreeMap::<&str, usize>::new();
    for binding in &rule.bindings {
        let name = &binding.name;
        match &binding.source {
            ir::BindingSource::Bits { width, slices } => {
                widths.insert(name, *width);
                let parts: Vec<_> = slices
                    .iter()
                    .map(|s| {
                        let part = extract(s.word_lo, s.width);
                        match (s.var_lo, slices.len()) {
                            (0, 1) => part,
                            (0, _) => format!("({part})"),
                            (lo, _) => format!("(({part}) << {lo})"),
                        }
                    })
                    .collect();

                let _ = writeln!(
                    f,
                    "let {name} = BitVector::<{width}>::new({});",
                    parts.join(" | ")
                );
            }
            ir::BindingSource::Constant(value) => {
                let _ = writeln!(f, "let {name} = {};", rust::constant(value));
            }
            ir::BindingSource::Convert {
                function,
                word_lo,
                width,
            } => {
                let converter = converters[function];
                let bits = extract(*word_lo, *width);
                match &converter.table {
                    None => {
                        let typ = rust::typename(&converter.result);
                        let _ = writeln!(f, "let {name} = {typ}(({bits}) as u8);");
                    }
                    Some(_) => {
                        let _ = writeln!(
                            f,
                            "let Some({name}) = {function}({bits}) else {{ break 'rule; }};"
                        );
                    }
                }
            }
        }
    }

    for guard in &rule.guards {
        let _ = writeln!(
            f,
            "if !({}) {{ break 'rule; }}",
            rust::condition(&guard.expr)
        );
    }

    let Some(constructor) = constructors.iter().find(|c| c.name == rule.constructor) else {
        return crate::err!("unknown constructor `{}`", rule.constructor);
    };

    if constructor.fields.len() != rule.operands.len() {
        return crate::err!("`{}`: wrong number of operands", rule.constructor);
    }

    if rule.operands.is_empty() {
        let _ = writeln!(f, "return Some(Instruction::{});", rule.constructor);
    } else {
        let _ = writeln!(f, "return Some(Instruction::{} {{", rule.constructor);
        for ((name, _), operand) in constructor.fields.iter().zip(&rule.operands) {
            let _ = writeln!(f, "{name}: {},", emit_operand(operand, &widths)?);
        }
        f.push_str("});\n");
    }

    f.push_str("}\n");

    Ok(f)
}

/// The bits of the word, as an expression without parentheses around.
fn extract(lo: usize, width: usize) -> String {
    if lo == 0 {
        format!("word & {:#x}", mask(width))
    } else {
        format!("(word >> {lo}) & {:#x}", mask(width))
    }
}

fn mask(width: usize) -> u64 {
    (1_u64 << width) - 1
}

/// The hand-written structures of the packed fields, once each.
fn packed_types() -> Vec<(&'static str, &'static str)> {
    let mut types: Vec<_> = super::decoder::PACKED
        .iter()
        .map(|p| (p.module, p.typename))
        .collect();
    types.sort_unstable();
    types.dedup();

    types
}

fn emit_operand(operand: &ir::Operand, widths: &BTreeMap<&str, usize>) -> crate::Result<String> {
    match operand {
        ir::Operand::Variable(name) => Ok(name.clone()),
        ir::Operand::Constant(c) => Ok(rust::constant(c)),
        ir::Operand::Flag(name) => Ok(format!("{name}.val != 0")),
        ir::Operand::Concat(parts) => emit_concatenation(parts, widths),
        ir::Operand::Wrapped { typename, parts } => Ok(format!(
            "{typename}::new({})",
            emit_concatenation(parts, widths)?
        )),
    }
}

fn emit_concatenation(
    parts: &[ir::ConcatPart],
    widths: &BTreeMap<&str, usize>,
) -> crate::Result<String> {
    let mut total = 0;
    let mut terms = Vec::new();
    for part in parts.iter().rev() {
        let (width, value) = match part {
            ir::ConcatPart::Constant(bv) => (bv.bit_width, format!("{:#x}", bv.val)),
            ir::ConcatPart::Variable(name) => {
                let Some(width) = widths.get(name.as_str()) else {
                    return crate::err!("`{name}` is not a bit vector");
                };

                (*width, format!("{name}.val"))
            }
        };

        terms.push(if total == 0 {
            value
        } else {
            format!("({value} << {total})")
        });
        total += width;
    }

    Ok(format!("BitVector::<{total}>::new({})", terms.join(" | ")))
}

/// A function which turns bits into a value, for the tables of Sail.
fn emit_converter(converter: &ir::Converter) -> String {
    let Some(table) = &converter.table else {
        return String::new();
    };

    let result = field_type(&converter.result);
    let mut f = String::new();
    let _ = writeln!(f, "fn {}(bits: u32) -> Option<{result}> {{", converter.name);
    f.push_str("match bits {\n");
    for (bits, value) in table {
        let _ = writeln!(f, "{:#b} => Some({}),", bits.val, rust::constant(value));
    }
    // the argument is masked, but the compiler does not know it
    f.push_str("_ => None,\n");
    f.push_str("}\n}\n");

    f
}

/// `Instruction::encode`, which calls the encoders of the assembler.
fn emit_encode(assembler: &ir::Assembler) -> crate::Result<String> {
    let encoders: BTreeMap<_, _> = assembler
        .encoders
        .iter()
        .map(|e| (e.name.as_str(), e))
        .collect();

    let mut f = String::new();
    f.push_str("impl Instruction {\n");
    f.push_str("/// Encodes the instruction, as the assembler does.\n");
    f.push_str("///\n");
    f.push_str("/// The word may differ from the one which was decoded in bits which the\n");
    f.push_str("/// instruction ignores. It fails if the instruction is not valid in `ctx`.\n");
    f.push_str("pub fn encode(&self, ctx: &Context) -> crate::Result<u32> {\n");
    f.push_str("let _ = ctx;\nmatch self {\n");
    for constructor in &assembler.decoder.constructors {
        let name = format!("encode_{}", constructor.name.to_lowercase());
        let Some(encoder) = encoders.get(name.as_str()) else {
            return crate::err!("no encoder for `{}`", constructor.name);
        };

        let names: Vec<_> = constructor.fields.iter().map(|(n, _)| n.as_str()).collect();
        let mut args: Vec<String> = Vec::new();
        for (i, name) in names.iter().enumerate() {
            if i == 0 && !constructor.packed.is_empty() {
                // the fields of Sail are the accessors of the first one
                args.extend(
                    constructor
                        .packed
                        .iter()
                        .map(|field| format!("{name}.{field}()")),
                );
            } else if constructor.fields[i].1 == ir::Ty::Int {
                args.push(format!("*{name} as usize"));
            } else if constructor.fields[i].1 == ir::Ty::Bool
                && encoder.params.get(args.len()).map(|p| &p.1) == Some(&ir::Ty::Bits(1))
            {
                // a bit which is a `bool` in the instruction
                args.push(format!("BitVector::<1>::new(*{name} as u32)"));
            } else {
                args.push(format!("*{name}"));
            }
        }
        if encoder.needs_context() {
            args.push("ctx".to_owned());
        }

        if names.is_empty() {
            let _ = writeln!(
                f,
                "Instruction::{} => {name}({}),",
                constructor.name,
                args.join(", ")
            );
        } else {
            let _ = writeln!(
                f,
                "Instruction::{} {{ {} }} => {name}({}),",
                constructor.name,
                names.join(", "),
                args.join(", ")
            );
        }
    }
    f.push_str("}\n}\n}\n");

    Ok(f)
}
