use crate::err;
use crate::errfmt;
use crate::generator::Extensions;
use crate::generator::Instruction;
use crate::generator::TypesRepository;
use crate::generator::csr::CsrList;
use crate::generator::resolve_conditions::resolve_arch_condition;
use crate::generator::resolve_conditions::simplify_condition;
use crate::generator::resolve_conditions::translate_condition;
use crate::generator::rust;
use crate::generator::rust::evaluate_bitvector_cast;
use crate::generator::rust_signature::RustSignatureBuilder;
use crate::model::BinaryConcatenation;
use crate::model::BinaryConstructor;
use crate::model::Builtin;
use crate::model::FunctionInvocation;
use crate::model::MappingSignature;
use crate::model::StructSignature;
use crate::model::Type;
use crate::model::Union;
use crate::model::Value;
use crate::sail::Sail;
use crate::types_repository::ResolvedEnum;
use log::debug;
use log::error;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashSet;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::process::Command;

macro_rules! w {
    ($f:expr, $($args:expr),*) => {
        $f.push_str(format!($($args),*).as_str());
        $f.push('\n')
    };
    ($target:expr) => {
        $f.push('\n')
    };
}

type RustSymbol = String;
type RustTypename = String;
type RustName = String;
type Mnemonic = String;
type RustCode = String;
type ParserSignature = String;

#[derive(Default)]
pub struct CodeGenerator {
    emit_comments: bool,
    signatures: Union,
    types: TypesRepository,
    csr: CsrList,
    extensions: Extensions,

    structs: Vec<RustCode>,
    enums: Vec<RustCode>,
    common_parsers: BTreeMap<ParserSignature, CommonParser>,
    common_parser_bodies: BTreeMap<RustName, RustCode>,
    parsers: Vec<RustCode>,
    encoder_names: HashSet<RustName>,
    encoders: Vec<RustCode>,
    mnemonic2parser: BTreeMap<Mnemonic, RustName>,
    referenced_csrs: BTreeSet<RustName>,
    needs_ctx: HashSet<RustName>,
    needs_parser: HashSet<RustName>,
    needs_label: HashSet<RustName>,
}

struct CommonParser {
    needs_label: bool,
    invocation: RustCode,
}

impl CodeGenerator {
    pub fn new(
        signatures: Union,
        types: TypesRepository,
        csr: CsrList,
        extensions: Extensions,
    ) -> Self {
        let mut result = Self {
            signatures,
            types,
            csr,
            extensions,
            emit_comments: false,
            ..Self::default()
        };

        for resolved_enum in result.types.enums.values() {
            result.enums.push(Self::emit_enum(resolved_enum));
            if !resolved_enum.enum_to_bitvector.is_empty() {
                result
                    .encoders
                    .push(Self::emit_binary_encoder(resolved_enum));
            }
        }

        for resolved_struct in result.types.structs.values() {
            result.structs.push(Self::emit_struct(resolved_struct));
        }

        result
    }

    fn emit_enum(resolved: &ResolvedEnum) -> String {
        let mut f = String::new();

        w!(f, "#[derive(PartialEq, Eq)]");
        w!(f, "#[allow(non_camel_case_types)]");
        w!(f, "pub(crate) enum {} {{", resolved.typename);
        for item in &resolved.items {
            w!(f, "  {},", item.label);
        }
        w!(f, "}}");

        f
    }

    fn emit_struct(s: &StructSignature) -> String {
        let mut f = String::new();

        w!(f, "#[allow(non_camel_case_types)]");
        w!(f, "pub(crate) struct {} {{", s.name);
        for (name, typ) in &s.fields {
            w!(f, "  pub(crate) {}: {},", name, rust::typename(typ));
        }
        w!(f, "}}");

        f
    }

    fn emit_binary_encoder(v: &ResolvedEnum) -> String {
        let mut f = String::new();

        let bit_width = v.items[0].value.bit_width;

        w!(
            f,
            "fn {}(v: {}) -> {} {{",
            v.enum_to_bitvector,
            v.typename,
            rust::bitvector_typename(bit_width)
        );
        w!(f, "match v {{");

        for item in &v.items {
            w!(
                f,
                "{}::{} => {},",
                v.typename,
                item.label,
                rust::bitvector_new(&item.value)
            );
        }

        w!(f, "}}");
        w!(f, "}}");

        f
    }

    pub fn add_instructions(
        &mut self,
        instructions: &[Instruction],
        sail: &Sail,
    ) -> crate::Result<()> {
        assert!(!instructions.is_empty());

        struct Variant {
            name: String,
            needs_ctx: bool,
            needs_parser: bool,
            needs_label: bool,
            /// The numbers of operands: from, to
            arity: (usize, usize),
        }

        impl Variant {
            fn invocation(&self) -> String {
                let mut args = Vec::<&str>::new();
                if self.needs_parser {
                    args.push("ops");
                }
                if self.needs_ctx {
                    args.push("ctx");
                }
                if self.needs_label {
                    args.push("l");
                }

                format!("{}({})", self.name, args.join(", "))
            }
        }

        let mut needs_ctx = false;
        let mut needs_parser = true;
        let mut needs_label = false;
        let mut functions = Vec::<Variant>::new();

        for (id, instruction) in instructions.iter().enumerate() {
            let parser_name = format!("{}_case{}", parser_fn_name(instruction), id);
            let (nc, np, nl) = self.add_instruction_variant(instruction, sail, &parser_name)?;
            functions.push(Variant {
                name: parser_name,
                needs_ctx: nc,
                needs_parser: np,
                needs_label: nl,
                arity: operand_arity(&instruction.string.args)?,
            });

            needs_ctx |= nc;
            needs_parser |= np;
            needs_label |= nl;
        }

        let parser_name = parser_fn_name(&instructions[0]);

        let mut args = Vec::<String>::new();
        if needs_parser {
            args.push("ops: &Operands".into());
        }
        if needs_ctx {
            args.push("ctx: &Context".into());
        }
        if needs_label {
            args.push("l: &mut dyn LabelResolverTrait".into());
        }

        let args = args.join(", ");

        let mut s = String::new();
        w!(s, "fn {parser_name}({args}) -> crate::Result<u32> {{");
        w!(s, "let mut alternatives = Alternatives::new(ops);");
        for (id, funct) in functions.iter().enumerate() {
            if self.emit_comments {
                w!(s, "// variant #{}", id + 1);
            }
            w!(
                s,
                "if let Some(code) = alternatives.attempt({}, {}, || {}) {{",
                funct.arity.0,
                funct.arity.1,
                funct.invocation()
            );
            w!(s, "return Ok(code);");
            w!(s, "}}");
        }

        // the error of the variant which got furthest
        w!(s, "alternatives.failure()");
        w!(s, "}}");

        self.parsers.push(s);
        if needs_ctx {
            self.needs_ctx.insert(parser_name.clone());
        }
        if needs_parser {
            self.needs_parser.insert(parser_name.clone());
        }
        if needs_label {
            self.needs_label.insert(parser_name.clone());
        }

        self.mnemonic2parser
            .insert(instructions[0].mnemonic.clone(), parser_name);

        Ok(())
    }

    pub fn add_instruction_variant(
        &mut self,
        instruction: &Instruction,
        sail: &Sail,
        parser_name: &str,
    ) -> crate::Result<(bool, bool, bool)> {
        let encoder_name = encoder_fn_name(instruction);
        if self.encoder_names.insert(encoder_name.clone()) {
            let (encoder, needs_ctx) = Self::emit_instruction_encoder(
                &encoder_name,
                instruction,
                &self.signatures,
                sail,
                self.emit_comments,
            )?;
            self.encoders.push(encoder);
            if needs_ctx {
                self.needs_ctx.insert(encoder_name);
            }
        }

        let (parser, needs_ctx, needs_parser, needs_label) =
            self.emit_instruction_parser(parser_name, instruction, sail)?;
        self.parsers.push(parser);

        Ok((needs_ctx, needs_parser, needs_label))
    }

    pub fn add_instruction(&mut self, instruction: &Instruction, sail: &Sail) -> crate::Result<()> {
        let encoder_name = encoder_fn_name(instruction);
        if self.encoder_names.insert(encoder_name.clone()) {
            let (encoder, needs_ctx) = Self::emit_instruction_encoder(
                &encoder_name,
                instruction,
                &self.signatures,
                sail,
                self.emit_comments,
            )?;
            self.encoders.push(encoder);
            if needs_ctx {
                self.needs_ctx.insert(encoder_name);
            }
        }

        let parser_name = parser_fn_name(instruction);
        let (parser, needs_ctx, needs_parser, needs_label) =
            self.emit_instruction_parser(&parser_name, instruction, sail)?;
        self.parsers.push(parser);
        if needs_ctx {
            self.needs_ctx.insert(parser_name.clone());
        }
        if needs_parser {
            self.needs_parser.insert(parser_name.clone());
        }
        if needs_label {
            self.needs_label.insert(parser_name.clone());
        }

        self.mnemonic2parser
            .insert(instruction.mnemonic.clone(), parser_name);

        Ok(())
    }

    pub fn write_file(&self, output: &Path) -> crate::Result<()> {
        let mut f = File::create(output)?;

        writeln!(f, "#![allow(clippy::identity_op)]")?;
        writeln!(f, "#![allow(clippy::too_many_arguments)]")?;
        writeln!(f, "#![allow(clippy::upper_case_acronyms)]")?;
        writeln!(f, "// Code generated automatically; DO NOT EDIT")?;
        writeln!(f, "use crate::helpers::*;")?;
        writeln!(f, "use crate::err;")?;

        f.write_all(self.emit_dispatcher_function().as_bytes())?;
        f.write_all(self.csr.rust()?.as_bytes())?;
        f.write_all(self.declare_referenced_csrs().as_bytes())?;
        f.write_all(self.extensions.rust().as_bytes())?;

        for code in &self.enums {
            f.write_all(code.as_bytes())?;
        }

        for code in &self.structs {
            f.write_all(code.as_bytes())?;
        }

        for body in self.common_parser_bodies.values() {
            f.write_all(body.as_bytes())?;
        }

        for code in &self.parsers {
            f.write_all(code.as_bytes())?;
        }

        for code in &self.encoders {
            f.write_all(code.as_bytes())?;
        }

        drop(f);

        format_file(output)
    }

    fn emit_instruction_parser(
        &mut self,
        name: &str,
        instruction: &Instruction,
        sail: &Sail,
    ) -> crate::Result<(RustCode, bool, bool, bool)> {
        let mut f = String::new();

        let encoder_name = encoder_fn_name(instruction);
        let encoder_needs_ctx = self.needs_ctx.contains(&encoder_name);
        let mut needs_ctx = encoder_needs_ctx;
        // the number of operands is checked even if there are none
        let needs_parser = true;
        let mut needs_label = false;

        if !instruction.constants.is_empty() {
            if self.emit_comments {
                w!(f, "// predefined constants");
            }
            for (name, val) in &instruction.constants {
                match val {
                    Value::Symbol(ident) => {
                        w!(f, "let {name} = {ident};");
                    }
                    Value::Boolean(flag) => {
                        w!(f, "let {name} = {flag};");
                    }
                    Value::Integer(value) => {
                        w!(f, "let {name} = {value};");
                    }
                    Value::Struct(structure) => {
                        w!(f, "let {name} = {}{{", structure.typename);
                        for (fieldname, value) in &structure.values {
                            w!(f, "{fieldname}: {},", rust::expression(value));
                        }
                        w!(f, "}};");
                    }
                    Value::BitVector(bv) => {
                        w!(f, "let {name} = {};", rust::bitvector_new(bv));
                    }
                    Value::EnumLabel(..) => {
                        w!(f, "let {name} = {};", rust::expression(val));
                    }
                    _ => return err!("unsupported value {val:?}"),
                }
            }
        }

        if instruction.string.args.is_empty() {
            w!(f, "ops.expect_arity(0, 0)?;");
        } else {
            if self.emit_comments {
                w!(f, "// parse arguments");
            }
            let (invocation, nl) = self.emit_common_parser(sail, &instruction.string.args)?;

            w!(f, "{invocation};");
            needs_label = nl;
        }

        if let Some(cond) = &instruction.string.cond {
            w!(f, "{}", Self::emit_condition(cond, sail, &mut needs_ctx)?);
        }

        w!(f, "{}(", encoder_name);
        for (i, arg) in instruction.constructor.args.iter().enumerate() {
            if i > 0 {
                w!(f, ", ");
            }

            match arg {
                Value::Symbol(binding) => {
                    w!(f, "{binding}");
                }
                Value::Boolean(v) => {
                    w!(f, "{v}");
                }
                Value::Integer(v) => {
                    w!(f, "0x{v:x}");
                }
                Value::BitVector(bv) => {
                    w!(f, "{}", rust::bitvector_new(bv));
                }
                Value::EnumLabel(..) => {
                    w!(f, "{}", rust::expression(arg));
                }
                Value::Cast(value, typ) => {
                    let bv = evaluate_bitvector_cast(value, typ)?;
                    w!(f, "{}", rust::bitvector_new_safe(&bv));
                }
                Value::Builtin(Builtin::NamedCsr { name }) => {
                    if !self.csr.names.contains_key(name) {
                        return err!("unknown CSR {name:?}");
                    }
                    w!(f, "{name}");

                    self.referenced_csrs.insert(name.clone());
                }
                _ => return err!("unsupported {arg:?}"),
            }
        }

        if encoder_needs_ctx {
            if !instruction.constructor.args.is_empty() {
                w!(f, ", ");
            }

            w!(f, "ctx");
        }

        w!(f, ")");

        let mut args = Vec::<String>::new();
        if needs_parser {
            args.push("ops: &Operands".into());
        }
        if needs_ctx {
            args.push("ctx: &Context".into());
        }
        if needs_label {
            args.push("l: &mut dyn LabelResolverTrait".into());
        }

        let args = args.join(", ");

        let mut s = String::new();
        w!(s, "fn {name}({args}) -> crate::Result<u32> {{");

        w!(s, "{f}");
        w!(s, "}}");

        Ok((s, needs_ctx, needs_parser, needs_label))
    }

    fn emit_common_parser(&mut self, sail: &Sail, args: &[Value]) -> crate::Result<(String, bool)> {
        let id = format!("{args:?}");
        if let Some(cp) = self.common_parsers.get(&id) {
            let rust_inv = cp.invocation.clone();
            let needs_label = cp.needs_label;
            return Ok((rust_inv, needs_label));
        }

        let mut bindings = ParserBindings::default();

        let mut needs_label = false;

        let (min_operands, max_operands) = operand_arity(args)?;

        let mut f = String::new();
        w!(f, "ops.expect_arity({min_operands}, {max_operands})?;");

        for (index, group) in operand_groups(args).into_iter().enumerate() {
            let rest = group.len() == 1 && is_call_of(group[0], VTYPE_ASSEMBLY);
            if !rest {
                w!(f, "let parser = &mut ops.operand({index});");
            }

            for val in group {
                match val {
                    Value::Builtin(b) => match b {
                        Builtin::Separator => unreachable!("operands are split at separators"),
                        Builtin::Space | Builtin::OptionalSpace => {
                            w!(f, "parser.skip_ws();");
                        }
                        Builtin::OptionalSigned { k, binding } => {
                            w!(f, "let {binding} = parser.optional_signed::<{k}>()?;");
                            bindings.add(binding, &Type::BitVector(*k));
                        }
                        Builtin::MaybeNonzero { k, binding } => {
                            w!(
                                f,
                                "let {binding} = parser.optional_unsigned_nonzero::<{k}>()?;"
                            );
                            bindings.add(binding, &Type::BitVector(*k));
                        }
                        Builtin::StackPointer => {
                            w!(f, "sp_reg_name(parser)?;");
                        }
                        Builtin::CsrName { binding } => {
                            w!(f, "let {binding} = csr_name_map(parser)?;");
                            bindings.add(binding, &Type::BitVector(12));
                        }
                        Builtin::Label { binding, bit_width } => {
                            w!(
                                f,
                                "let {binding} = resolve_label::<{bit_width}>(parser, l)?;"
                            );
                            needs_label = true;
                            bindings.add(binding, &Type::BitVector(*bit_width));
                        }
                        Builtin::Imm5Plus1 { binding } => {
                            w!(f, "let {binding} = parser.simm5_plus_1()?;");
                            bindings.add(binding, &Type::BitVector(5));
                        }
                        Builtin::SubVector { .. } | Builtin::NamedCsr { .. } => unreachable!(),
                    },
                    Value::FunctionInvocation(FunctionInvocation { name, args }) => {
                        let sig = sail.mapping_signature(name)?;

                        crate::assert_equals(args.len(), 1, errfmt!("{name} {sig:?}"))?;
                        let tmp = "tmp";
                        let binding = match &args[0] {
                            Value::Symbol(binding) => binding,
                            Value::BinaryConcatenation(_) | Value::Tuple(_) => tmp,
                            _ => return err!("unsupported `{:?}`", args[0]),
                        };

                        if let Some((bit_width, signed)) = is_number_conversion(name, &sig) {
                            if signed {
                                w!(
                                    f,
                                    "let {binding} = parser.expect_signed_immediate::<{bit_width}>()?;"
                                );
                                bindings.add(binding, sig.string_value_type()?);
                            } else {
                                w!(
                                    f,
                                    "let {binding} = parser.expect_unsigned_immediate::<{bit_width}>()?;"
                                );
                                bindings.add(binding, sig.string_value_type()?);
                            }
                        } else {
                            if name == VTYPE_ASSEMBLY {
                                w!(f, "let {binding} = {name}(ops, {index})?;");
                            } else {
                                w!(f, "let {binding} = {name}(parser)?;");
                            }
                            if matches!(args[0], Value::Symbol(_)) {
                                bindings.add(binding, sig.string_value_type()?);
                            }
                        }

                        if let Value::BinaryConcatenation(bc) = &args[0] {
                            if bc.needs_normalisation() {
                                let bc = bc.normalize(sig.string_value_type()?)?;

                                f += &make_binary_concatenation_deconstruction(
                                    binding,
                                    &bc,
                                    &mut bindings,
                                    self.emit_comments,
                                )?;
                            } else {
                                f += &make_binary_concatenation_deconstruction(
                                    binding,
                                    bc,
                                    &mut bindings,
                                    self.emit_comments,
                                )?;
                            }
                        }

                        if let Value::Tuple(args) = &args[0] {
                            let fn_sig = sail.mapping_signature(name)?;
                            let types = fn_sig.string_value_type()?.as_tuple()?;
                            let mut shift = 0;

                            if args.len() != types.len() {
                                return err!(
                                    "incompatible values and type: `{args:?}` and `{types:?}`"
                                );
                            }

                            for i in (0..args.len()).rev() {
                                let symbol = args[i].as_symbol()?;
                                let bit_width = types[i].as_bitvector()?;

                                w!(
                                    f,
                                    "let val = ({binding} >> {shift}) & ((1 << {bit_width}) - 1);"
                                );
                                let bit_vector = rust::bitvector_typename(bit_width);
                                w!(f, "let {symbol} = {bit_vector}::new(val);");

                                bindings.add(symbol, &Type::BitVector(bit_width));

                                shift += bit_width;
                            }
                        }
                    }
                    Value::String(fixed) => {
                        w!(f, "parser.expect(\"{fixed}\")?;");
                    }
                    _ => return err!("unsupported `{val:?}`"),
                }
            }

            if !rest {
                w!(f, "ops.finish(parser, {index})?;");
            }
        }

        let mut args = vec!["ops: &Operands".to_string()];
        if needs_label {
            args.push("l: &mut dyn LabelResolverTrait".into());
        }

        let args = args.join(", ");
        let invocation_args = if needs_label { "ops, l" } else { "ops" };

        let ret_type = bindings.return_type();
        let ret_val = bindings.return_value();

        // everything but the function name
        let mut definition = String::new();
        w!(definition, "({args}) -> crate::Result<{ret_type}> {{");
        w!(definition, "{f}");
        w!(definition, "");
        w!(definition, "Ok({ret_val})");
        w!(definition, "}}");

        let fn_name = common_parser_name(&bindings, &definition);
        let body = format!("fn {fn_name}{definition}");

        let pattern = bindings.pattern();
        let invocation = format!("let {pattern} = {fn_name}({invocation_args})?;");

        // different arguments might result in the same code, which is fine
        if let Some(previous) = self
            .common_parser_bodies
            .insert(fn_name.clone(), body.clone())
        {
            if previous != body {
                return err!("two different parsers are named `{fn_name}`");
            }
        }

        self.common_parsers.insert(
            id,
            CommonParser {
                invocation: invocation.clone(),
                needs_label,
            },
        );

        Ok((invocation, needs_label))
    }

    fn emit_instruction_encoder(
        name: &str,
        instruction: &Instruction,
        signatures: &Union,
        sail: &Sail,
        emit_comments: bool,
    ) -> crate::Result<(RustCode, bool)> {
        let mut f = String::new();
        let constr_name = &instruction.binary[0].constr.name;
        let Some(sail_sig) = signatures.0.get(constr_name) else {
            error!("{instruction:?}");
            return err!("signature for `{constr_name}` not found");
        };

        let mut bindings = ParserBindings::default();
        let mut needs_ctx = false;

        // 1. find out function signature
        let mut rust_sig = mk_rust_signature(&instruction.binary, sail_sig)?;

        // 2. emit argument deconstruction (if any)
        for (i, item) in instruction.binary[0].constr.args.iter().enumerate() {
            match item {
                Value::Symbol(_) => (),
                Value::EnumLabel(_) => (),
                Value::BitVector(..) => (),
                Value::Boolean(_) => (),
                Value::BinaryConcatenation(bc) => {
                    let arg_name = &rust_sig[i].0;
                    if bc.needs_normalisation() {
                        let tuple = instruction.binary[0].signature.as_tuple()?;
                        let typ = tuple.get(i).ok_or("index out of range")?;
                        let bc = bc.normalize(typ)?;
                        f += &make_binary_concatenation_deconstruction(
                            arg_name,
                            &bc,
                            &mut bindings,
                            emit_comments,
                        )?;
                    } else {
                        f += &make_binary_concatenation_deconstruction(
                            arg_name,
                            bc,
                            &mut bindings,
                            emit_comments,
                        )?;
                    }
                }
                _ => {
                    return err!("argument #{i}: unexpected argument {item:?}");
                }
            }
        }

        // 3. actual word assembling
        if emit_comments {
            w!(f, "// instruction assembling");
        }

        if instruction.binary.len() > 1 {
            let fragments = make_binary_matches(&rust_sig, &instruction.binary)?;
            if !fragments.is_empty() {
                let mut uniq = HashSet::<String>::new();
                for frag in fragments[1..].iter() {
                    uniq.insert(frag.clone());
                }

                let needs_if_ladder = uniq.len() < (fragments.len() - 1);
                if needs_if_ladder {
                    for (j, binary) in instruction.binary.iter().enumerate() {
                        w!(f, "if matches!({}, {}) {{", fragments[0], fragments[j + 1]);
                        if let Some(cond) = binary.cond.as_ref() {
                            w!(f, "{}", Self::emit_condition(cond, sail, &mut needs_ctx)?);
                        }
                        w!(
                            f,
                            "return Ok({});",
                            Self::emit_binary_encoding(binary, sail)?
                        );

                        w!(f, "}}");
                    }
                    w!(f, "err!(\"invalid encoding\")");
                } else {
                    w!(f, "match {} {{", fragments[0]);
                    // A boolean literal may leave some combinations uncovered,
                    // e.g. there is no signed variant of HLVX.
                    let needs_fallback = instruction
                        .binary
                        .iter()
                        .any(|b| b.constr.args.iter().any(|v| matches!(v, Value::Boolean(_))));
                    for (j, binary) in instruction.binary.iter().enumerate() {
                        if let Some(cond) = binary.cond.as_ref() {
                            w!(f, "{} => {{", fragments[j + 1]);
                            w!(f, "{}", Self::emit_condition(cond, sail, &mut needs_ctx)?);
                            w!(f, "Ok({})", Self::emit_binary_encoding(binary, sail)?);
                            w!(f, "}},");
                        } else {
                            w!(
                                f,
                                "{} => Ok({}),",
                                fragments[j + 1],
                                Self::emit_binary_encoding(binary, sail)?
                            );
                        }
                    }
                    if needs_fallback {
                        w!(f, "_ => err!(\"invalid encoding\"),");
                    }
                    w!(f, "}}");
                }
            } else {
                needs_ctx = true;
                // Note: For almost all cases, the invocation of binary constructor
                //       differs, so we can obtain a proper match. However, for the
                //       REV8 the constructors are exactly the same, only the conditions
                //       are used to distinguish the cases. Added minimal code to support
                //       this special case.
                let mut requirements = Vec::<String>::new();
                for binary in &instruction.binary {
                    let Some(cond) = &binary.cond else {
                        continue;
                    };

                    let cond = simplify_condition(cond);

                    let Some(c) = resolve_arch_condition(&cond) else {
                        return err!("{:?} is not a single conditon", cond);
                    };

                    w!(f, "if {} {{", c.rust_expr);
                    w!(
                        f,
                        "  return Ok({})",
                        Self::emit_binary_encoding(binary, sail)?
                    );
                    w!(f, "}}");

                    requirements.push(c.error_msg);
                }

                w!(
                    f,
                    "err!(\"instruction is available conditionally, none of conditions is met: {}\")",
                    requirements.join(" or ")
                );
            }
        } else {
            if let Some(cond) = &instruction.binary[0].cond {
                f += &Self::emit_condition(cond, sail, &mut needs_ctx)?;
            }

            f += "Ok(";
            if Self::is_illegal(instruction) {
                f += &Self::emit_illegal_encoding(instruction)?;
            } else {
                f += &Self::emit_binary_encoding(&instruction.binary[0], sail)?;
            }
            f += ")\n";
        }

        // build function signature
        if needs_ctx {
            rust_sig.push(("ctx".into(), "&Context".into()));
        }

        let mut s = String::new();
        s += &format!("fn {name}(");
        for (i, (arg, rust_type)) in rust_sig.iter().enumerate() {
            if i > 0 {
                s += ", ";
            }

            s += &format!("{arg}: {rust_type}");
        }

        s += ") -> crate::Result<u32> {\n";

        s += &f;
        w!(s, "}}");

        Ok((s, needs_ctx))
    }

    fn is_illegal(instr: &Instruction) -> bool {
        matches!(instr.constructor.name.as_str(), "ILLEGAL" | "C_ILLEGAL")
    }

    fn emit_illegal_encoding(instr: &Instruction) -> crate::Result<String> {
        let bit_width = instr.signature.as_bitvector()?;
        let ident = instr.binary[0].args[0].as_symbol()?; // it should be BitVector<32> or BitVector<16>
        match bit_width {
            32 => Ok(format!("{ident}.val")),
            16 => Ok(format!("{ident}.val")),
            _ => err!("unsupported type"),
        }
    }

    fn emit_condition(cond: &Value, sail: &Sail, needs_ctx: &mut bool) -> crate::Result<String> {
        let mut f = String::new();

        for cond in translate_condition(cond, sail)? {
            *needs_ctx |= cond.uses_context;

            w!(f, "if !({}) {{", cond.rust_expr);
            w!(f, "return err!(\"{}\");", cond.error_msg);
            w!(f, "}}");
        }

        Ok(f)
    }

    fn emit_binary_encoding(binary: &BinaryConstructor, sail: &Sail) -> crate::Result<String> {
        let mut f = String::new();

        let mut offset = 0;
        let n = binary.args.len();
        for (i, val) in binary.args.iter().rev().enumerate() {
            match val {
                Value::BitVector(bv) => {
                    if offset > 0 {
                        f += &format!("({}_u32 << {})", rust::bitvector_value(bv), offset);
                    } else {
                        f += &format!("{}_u32", rust::bitvector_value(bv));
                    }
                    offset += bv.bit_width;
                }
                Value::FunctionInvocation(call) => {
                    let sig = sail.mapping_signature(&call.name)?;
                    let (_, bit_width) = sig.binary_value_type_and_width()?;

                    f += &format!("({}.val << {})", rust_fn_call(call), offset);
                    offset += bit_width;
                }
                Value::Cast(ident, typ) => {
                    let bit_width = typ.as_bitvector()?;
                    let ident = ident.as_ref().as_symbol()?;

                    f += &format!("({}.val << {})", ident, offset);
                    offset += bit_width;
                }
                Value::Symbol(ident) => {
                    w!(f, "{ident}");
                }
                Value::Builtin(fun) => match fun {
                    Builtin::SubVector { binding, lo, hi } => {
                        let bit_width = hi - lo + 1;
                        let mask = (1 << bit_width) - 1;

                        let bits = format!("(({binding}.val >> {lo}) & 0b{mask:b})");
                        if offset > 0 {
                            f += &format!("({bits} << {offset})");
                        } else {
                            f += &bits;
                        }

                        offset += bit_width;
                    }
                    _ => unreachable!("{fun:?}"),
                },
                _ => {
                    debug!("{binary:?}");
                    panic!("unexpected {val:?}");
                }
            }

            if i + 1 < n {
                f += " |\n";
            } else {
                f += "\n";
            }
        }

        Ok(f)
    }

    fn emit_dispatcher_function(&self) -> String {
        let mut f = String::new();

        w!(
            f,
            "pub fn assemble(s: &str, ctx: &Context, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {{"
        );
        w!(f, "let ops = Operands::split(s);");
        w!(f, "let ident = ops.mnemonic();");
        w!(f, "match ident {{");

        for (mnemonic, parser) in &self.mnemonic2parser {
            let mut args = Vec::<&str>::with_capacity(2);
            if self.needs_parser.contains(parser) {
                args.push("&ops");
            }
            if self.needs_ctx.contains(parser) {
                args.push("ctx");
            }
            if self.needs_label.contains(parser) {
                args.push("l");
            }

            let args = args.join(", ");
            w!(f, "\"{mnemonic}\" => {parser}({args}),");
        }
        w!(
            f,
            "_ => err!(\"`{{ident}}` is not a recognized instruction\"),"
        );
        w!(f, "}}");
        w!(f, "}}");

        f
    }

    fn declare_referenced_csrs(&self) -> String {
        let mut f = String::new();

        for name in &self.referenced_csrs {
            let code = self.csr.names.get(name).unwrap();
            w!(f, "#[allow(non_upper_case_globals)]");
            w!(f, "const {name}: csreg = csreg::new(0x{code:x});");
        }

        f
    }
}

/// The helper which parses the vector type from all the remaining operands
const VTYPE_ASSEMBLY: &str = "vtype_assembly";

/// The helper which parses the optional operand with the mask of a vector instruction
const MAYBE_VMASK: &str = "maybe_vmask";

/// Numbers of operands parsed by `vtype_assembly`, see `VTYPE_OPERANDS`
const VTYPE_OPERANDS: (usize, usize) = (1, 4);

fn is_call_of(value: &Value, function: &str) -> bool {
    matches!(value, Value::FunctionInvocation(FunctionInvocation { name, .. }) if name == function)
}

/// Splits the pattern of the arguments into operands. They are separated with
/// a comma, which is a part of the pattern, but the optional mask is an operand
/// on its own with its separator hidden in a function.
fn operand_groups(args: &[Value]) -> Vec<Vec<&Value>> {
    let mut groups = Vec::<Vec<&Value>>::new();
    let mut start_new = true;

    for val in args {
        if matches!(val, Value::Builtin(Builtin::Separator)) {
            start_new = true;
            continue;
        }

        if start_new || is_call_of(val, MAYBE_VMASK) || is_call_of(val, VTYPE_ASSEMBLY) {
            groups.push(Vec::new());
        }
        groups.last_mut().expect("a group was just added").push(val);

        // nothing but a separator may follow them
        start_new = is_call_of(val, MAYBE_VMASK) || is_call_of(val, VTYPE_ASSEMBLY);
    }

    groups
}

/// Returns how many operands the pattern takes: the minimum and the maximum.
///
/// Optional operands, which parse an empty text, can be only the last ones.
fn operand_arity(args: &[Value]) -> crate::Result<(usize, usize)> {
    let is_optional = |val: &&Value| {
        is_call_of(val, MAYBE_VMASK)
            || matches!(
                val,
                Value::Builtin(Builtin::OptionalSigned { .. } | Builtin::MaybeNonzero { .. })
            )
    };

    let (mut min, mut max) = (0, 0);
    for group in operand_groups(args) {
        if group.len() == 1 && is_call_of(group[0], VTYPE_ASSEMBLY) {
            min += VTYPE_OPERANDS.0;
            max += VTYPE_OPERANDS.1;
        } else if group.iter().all(is_optional) {
            max += 1;
        } else if min == max {
            min += 1;
            max += 1;
        } else {
            return err!("a required operand follows an optional one: {args:?}");
        }
    }

    if max > 7 {
        return err!("too many operands ({max}): {args:?}");
    }

    Ok((min, max))
}

struct ParserBinding {
    binding: RustSymbol,
    typ: RustTypename,
}

#[derive(Default)]
struct ParserBindings(Vec<ParserBinding>);

impl ParserBindings {
    fn add(&mut self, binding: &str, typ: &Type) {
        self.0.push(ParserBinding {
            binding: binding.to_string(),
            typ: rust::typename(typ),
        });
    }

    fn return_type(&self) -> RustTypename {
        let mut tmp = Vec::<String>::with_capacity(self.0.len());
        for item in &self.0 {
            tmp.push(item.typ.clone());
        }

        let typ = tmp.join(", ");
        // no bindings yield the unit type/value `()`
        if tmp.len() != 1 {
            format!("({typ})")
        } else {
            typ
        }
    }

    /// The pattern which receives the returned value: the internal `tmp`
    /// variables are not bound.
    fn pattern(&self) -> RustCode {
        let names: Vec<_> = self
            .0
            .iter()
            .map(|item| {
                if item.binding == "tmp" {
                    "_"
                } else {
                    item.binding.as_str()
                }
            })
            .collect();

        if names.len() != 1 {
            format!("({})", names.join(", "))
        } else {
            names[0].to_string()
        }
    }

    fn return_value(&self) -> RustCode {
        let mut tmp = Vec::<String>::with_capacity(self.0.len());
        for item in &self.0 {
            tmp.push(item.binding.clone());
        }

        let typ = tmp.join(", ");
        // no bindings yield the unit type/value `()`
        if tmp.len() != 1 {
            format!("({typ})")
        } else {
            typ
        }
    }
}

/// Returns a name that depends only on the parser itself, not on the other
/// parsers. It lists the bound values, followed by a hash of the code, as many
/// parsers bind values of the same names.
fn common_parser_name(bindings: &ParserBindings, definition: &str) -> RustName {
    let mut name = "parse_args".to_string();
    // `tmp` is an internal variable, its name carries no information
    for item in bindings.0.iter().filter(|item| item.binding != "tmp") {
        name += "_";
        name += &item.binding;
    }

    format!("{name}_{:08x}", fnv1a(definition.as_bytes()))
}

/// The 32-bit FNV-1a hash. Unlike the hashers from the standard library, it is
/// guaranteed to give the same results in all versions of Rust.
fn fnv1a(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x811c_9dc5, |hash, byte| {
        (hash ^ u32::from(*byte)).wrapping_mul(0x0100_0193)
    })
}

fn mk_rust_signature(
    constructors: &[BinaryConstructor],
    sail_type: &Type,
) -> crate::Result<Vec<(RustSymbol, RustTypename)>> {
    assert!(!constructors.is_empty());

    let mut builder = RustSignatureBuilder::default();
    for binary in constructors {
        builder.update(&binary.constr.args)?;
    }

    let args = builder.capture();

    if args.is_empty() {
        Ok(vec![])
    } else if args.len() == 1 {
        let sym = args[0].clone();
        let typ = rust::typename(sail_type);

        Ok(vec![(sym, typ)])
    } else {
        let types = sail_type.as_tuple()?;

        if types.len() != args.len() {
            return err!("mismatched argument and types counts");
        }

        let mut result = Vec::<(RustSymbol, RustTypename)>::with_capacity(types.len());
        for (name, typ) in std::iter::zip(args, types) {
            let typ = rust::typename(typ);

            result.push((name.clone(), typ));
        }

        Ok(result)
    }
}

fn make_binary_matches(
    rust_sig: &[(RustSymbol, RustTypename)],
    constructors: &[BinaryConstructor],
) -> crate::Result<Vec<RustCode>> {
    // 1. find out which arguments of functions are used to distinguish constructor cases
    let n = rust_sig.len();

    #[derive(Clone)]
    enum ValueType {
        EnumLabel,
        BitVector,
        Boolean,
        None,
    }

    let mut match_needed = vec![ValueType::None; n];
    for binary in constructors {
        crate::assert_equals(n, binary.constr.args.len(), "mismatched lengths".into())?;

        for i in 0..n {
            let arg = &binary.constr.args[i];
            let sig = &rust_sig[i].0;

            match arg {
                Value::Symbol(ident) => {
                    crate::assert_equals(ident, sig, "mismached argument names".into())?;
                }
                Value::EnumLabel(..) => {
                    match_needed[i] = ValueType::EnumLabel;
                }
                Value::BitVector(..) => {
                    match_needed[i] = ValueType::BitVector;
                }
                Value::Boolean(..) => {
                    match_needed[i] = ValueType::Boolean;
                }
                _ => {
                    debug!("{:?}", binary.constr);
                    return err!("unexpected {arg:?}");
                }
            }
        }
    }

    if match_needed.iter().all(|v| matches!(v, ValueType::None)) {
        return Ok(Vec::new());
    }

    // 2. collect needed values
    let mut tmp = Vec::<Vec<String>>::new();
    let k = constructors.len() + 1;
    for _ in 0..k {
        tmp.push(Vec::<String>::new());
    }

    for (i, sel) in match_needed.iter().enumerate() {
        match sel {
            ValueType::None => {
                continue;
            }
            ValueType::EnumLabel | ValueType::Boolean => {
                tmp[0].push(rust_sig[i].0.clone());
            }
            ValueType::BitVector => {
                tmp[0].push(format!("{}.val", rust_sig[i].0));
            }
        }

        for (j, binary) in constructors.iter().enumerate() {
            let arg = &binary.constr.args[i];
            match arg {
                Value::Symbol(_) => tmp[j + 1].push("_".to_string()),
                Value::EnumLabel(..) => tmp[j + 1].push(rust::constructor(arg)),
                Value::BitVector(bv) => tmp[j + 1].push(rust::bitvector_value(bv)),
                Value::Boolean(flag) => tmp[j + 1].push(flag.to_string()),
                _ => unreachable!(),
            }
        }
    }

    // 3. render the final result into fragments Rust expressions
    fn format_tuple(v: &[String]) -> String {
        if v.len() > 1 {
            format!("({})", v.join(", "))
        } else {
            v[0].clone()
        }
    }

    let fragments = tmp.iter().map(|v| format_tuple(v)).collect();

    Ok(fragments)
}

/**
    Generate code for deconstruction of assignement like:

    (name : bitvector(5)) @ 0b111 = binding
*/
fn make_binary_concatenation_deconstruction(
    binding: &str,
    bc: &BinaryConcatenation,
    bindings: &mut ParserBindings,
    emit_comments: bool,
) -> crate::Result<String> {
    let mut f = String::new();

    if emit_comments {
        w!(f, "// deconstruction of `{binding}`");
    }

    let mut offset = 0;
    for val in bc.0.iter().rev() {
        match val {
            Value::BitVector(bv) => {
                // concrete value
                let bit_width = bv.bit_width;
                let typ = rust::bitvector_typename(bit_width);
                let subword = if offset > 0 {
                    format!("{binding}.val >> {offset}")
                } else {
                    format!("{binding}.val")
                };

                w!(f, "let actual = {typ}::from_subword({subword});");
                w!(f, "let expected = {};", rust::bitvector_new(bv));
                w!(f, "if actual != expected {{");
                let lo = offset;
                let hi = offset + bit_width - 1;
                let expected = rust::bitvector_value(bv);
                let got = format!("got 0b{{:0{bit_width}b}}");
                let range = if bit_width > 1 {
                    format!("bits [{hi}:{lo}]")
                } else {
                    format!("bit #{lo}")
                };
                let verb = if bit_width > 1 { "have" } else { "has" };
                let details = format!("{range} {verb} to be {expected}, {got}");

                // zeros at the bottom make the value a multiple of a power of two
                let message = if lo == 0 && bv.val == 0 {
                    let multiple = 1_u64 << bit_width;

                    format!("immediate must be a multiple of {multiple} ({details})")
                } else {
                    details
                };

                w!(f, "  return err!(\"{message}\", actual.val);");
                w!(f, "}}");

                offset += bit_width;
            }
            Value::Cast(symbol, typ) => {
                let bit_width = typ.as_bitvector()?;
                let symbol = symbol.as_ref().as_symbol()?;
                let typ = rust::bitvector_typename(bit_width);

                let subword = if offset > 0 {
                    format!("{binding}.val >> {offset}")
                } else {
                    format!("{binding}.val")
                };

                w!(f, "let {symbol} = {typ}::from_subword({subword});");

                bindings.add(symbol, &Type::BitVector(bit_width));

                offset += bit_width;
            }
            _ => {
                return err!("unexpected {val:?}");
            }
        }
    }

    Ok(f)
}

fn rust_fn_call(call: &FunctionInvocation) -> String {
    let mut f = format!("{}(", call.name);
    for (i, val) in call.args.iter().enumerate() {
        if i > 0 {
            f += ", ";
        }

        match val {
            Value::Symbol(ident) => f += ident,
            _ => panic!("unsupported `{val:?}`"),
        }
    }

    f += ")";

    f
}

fn encoder_fn_name(instr: &Instruction) -> String {
    format!("encode_{}", instr.constructor.name.to_lowercase())
}

fn parser_fn_name(instr: &Instruction) -> String {
    format!("parse_{}", instr.mnemonic.replace(".", "_"))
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

/// Formats the generated file, so it doesn't differ from the output of `cargo fmt`.
fn format_file(path: &Path) -> crate::Result<()> {
    // the generated code belongs to the crate `assembler`
    const EDITION: &str = "2024";

    let status = Command::new("rustfmt")
        .args(["--edition", EDITION])
        .arg(path)
        .status()
        .map_err(|err| format!("cannot run rustfmt: {err}"))?;

    if !status.success() {
        return err!("rustfmt failed with {status}");
    }

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_fnv1a() {
        assert_eq!(fnv1a(b""), 0x811c_9dc5);
        assert_eq!(fnv1a(b"a"), 0xe40c_292c);
        assert_eq!(fnv1a(b"foobar"), 0xbf9c_f968);
    }

    #[test]
    fn test_common_parser_name() {
        let mut bindings = ParserBindings::default();
        bindings.add("rd", &Type::BitVector(5));
        bindings.add("rs1", &Type::BitVector(5));

        assert_eq!(
            common_parser_name(&bindings, "a"),
            "parse_args_rd_rs1_e40c292c"
        );
        assert_eq!(
            common_parser_name(&ParserBindings::default(), "a"),
            "parse_args_e40c292c"
        );
    }

    #[test]
    fn test_messages_of_constant_bits() {
        let bits = |val, bit_width| Value::BitVector(crate::model::BitVector { val, bit_width });
        let cast = |name: &str, width| {
            Value::Cast(
                Box::new(Value::Symbol(name.to_owned())),
                Type::BitVector(width),
            )
        };
        let deconstruct = |values: Vec<Value>| {
            let mut bindings = ParserBindings::default();
            let bc = BinaryConcatenation(values);

            make_binary_concatenation_deconstruction("tmp", &bc, &mut bindings, false).unwrap()
        };

        // `(uimm : bitvector(5)) @ 0b00` has zeros at the bottom
        let code = deconstruct(vec![cast("uimm", 5), bits(0, 2)]);
        assert!(
            code.contains("immediate must be a multiple of 4 (bits [1:0] have to be 0b00, got")
        );

        let code = deconstruct(vec![cast("uimm", 5), bits(0, 1)]);
        assert!(code.contains("immediate must be a multiple of 2 (bit #0 has to be 0b0, got"));

        // constant bits above the bottom
        let code = deconstruct(vec![bits(0, 1), cast("uimm", 5)]);
        assert!(code.contains("\"bit #5 has to be 0b0, got"));
        assert!(!code.contains("multiple"));
    }
}
