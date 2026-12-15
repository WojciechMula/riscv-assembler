use crate::err;
use crate::generator::rust;
use crate::ir;
use std::collections::BTreeMap;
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

/// Which arguments a generated function takes.
#[derive(Debug, Clone, Copy, Default)]
struct Needs {
    parser: bool,
    ctx: bool,
    label: bool,
}

impl Needs {
    fn parameters(self) -> String {
        let mut args = Vec::<&str>::new();
        if self.parser {
            args.push("parser: &mut Parser");
        }
        if self.ctx {
            args.push("ctx: &Context");
        }
        if self.label {
            args.push("l: &mut dyn LabelResolverTrait");
        }

        args.join(", ")
    }

    fn arguments(self, parser: &str) -> String {
        let mut args = Vec::<&str>::new();
        if self.parser {
            args.push(parser);
        }
        if self.ctx {
            args.push("ctx");
        }
        if self.label {
            args.push("l");
        }

        args.join(", ")
    }
}

/// Writes the Rust code of the assembler described by the intermediate model.
#[derive(Default)]
struct CodeGenerator<'a> {
    emit_comments: bool,
    /// Tells for each encoder if it takes the context
    encoder_needs_ctx: BTreeMap<&'a str, bool>,

    common_parsers: BTreeMap<ParserSignature, CommonParser>,
    common_parser_bodies: BTreeMap<RustName, RustCode>,
    parsers: Vec<RustCode>,
    mnemonic2parser: BTreeMap<Mnemonic, (RustName, Needs)>,
    referenced_csrs: BTreeMap<RustName, u16>,
}

struct CommonParser {
    needs_label: bool,
    invocation: RustCode,
}

pub fn write_file(assembler: &ir::Assembler, output: &Path) -> crate::Result<()> {
    let mut cg = CodeGenerator::default();
    for encoder in &assembler.encoders {
        cg.encoder_needs_ctx
            .insert(&encoder.name, encoder.needs_context());
    }

    for mnemonic in &assembler.mnemonics {
        cg.add_mnemonic(mnemonic)?;
    }

    let mut f = File::create(output)?;

    writeln!(f, "#![allow(clippy::identity_op)]")?;
    writeln!(f, "#![allow(clippy::too_many_arguments)]")?;
    writeln!(f, "#![allow(clippy::upper_case_acronyms)]")?;
    writeln!(f, "// Code generated automatically; DO NOT EDIT")?;
    writeln!(f, "use crate::helpers::*;")?;
    writeln!(f, "use crate::err;")?;

    writeln!(
        f,
        "/// The commit of {} the assembler is generated from.",
        assembler.sail.url
    )?;
    writeln!(f, "pub const SAIL_HASH: &str = {:?};", assembler.sail.hash)?;
    writeln!(f, "/// The date of the commit `SAIL_HASH`, `YYYY-MM-DD`.")?;
    writeln!(f, "pub const SAIL_DATE: &str = {:?};", assembler.sail.date)?;

    f.write_all(cg.emit_dispatcher_function().as_bytes())?;
    f.write_all(assembler.csrs.rust()?.as_bytes())?;
    f.write_all(cg.declare_referenced_csrs().as_bytes())?;
    f.write_all(assembler.extensions.rust().as_bytes())?;

    for e in &assembler.enums {
        f.write_all(emit_enum(e).as_bytes())?;
    }

    for s in &assembler.structs {
        f.write_all(emit_struct(s).as_bytes())?;
    }

    for body in cg.common_parser_bodies.values() {
        f.write_all(body.as_bytes())?;
    }

    for code in &cg.parsers {
        f.write_all(code.as_bytes())?;
    }

    for e in &assembler.enums {
        if let Some(name) = &e.encoder {
            f.write_all(emit_binary_encoder(name, e).as_bytes())?;
        }
    }

    for encoder in &assembler.encoders {
        f.write_all(emit_instruction_encoder(encoder, cg.emit_comments)?.as_bytes())?;
    }

    drop(f);

    format_file(output)
}

fn emit_enum(e: &ir::Enum) -> String {
    let mut f = String::new();

    w!(f, "#[derive(Debug, Clone, Copy, PartialEq, Eq)]");
    w!(f, "#[allow(non_camel_case_types)]");
    w!(f, "pub enum {} {{", e.name);
    for (label, _) in &e.items {
        w!(f, "  {label},");
    }
    w!(f, "}}");

    f
}

fn emit_struct(s: &ir::Struct) -> String {
    let mut f = String::new();

    w!(f, "#[derive(Debug, Clone, Copy, PartialEq, Eq)]");
    w!(f, "#[allow(non_camel_case_types)]");
    w!(f, "pub struct {} {{", s.name);
    for (name, typ) in &s.fields {
        w!(f, "  pub {}: {},", name, rust::typename(typ));
    }
    w!(f, "}}");

    f
}

fn emit_binary_encoder(name: &str, e: &ir::Enum) -> String {
    let mut f = String::new();

    let bit_width = e.items[0].1.bit_width;

    w!(
        f,
        "fn {}(v: {}) -> {} {{",
        name,
        e.name,
        rust::bitvector_typename(bit_width)
    );
    w!(f, "match v {{");

    for (label, value) in &e.items {
        w!(
            f,
            "{}::{} => {},",
            e.name,
            label,
            rust::bitvector_new(value)
        );
    }

    w!(f, "}}");
    w!(f, "}}");

    f
}

fn emit_guards(guards: &[ir::Guard]) -> String {
    let mut f = String::new();

    for guard in guards {
        w!(f, "if !({}) {{", rust::condition(&guard.expr));
        w!(f, "return err!(\"{}\");", guard.message);
        w!(f, "}}");
    }

    f
}

impl CodeGenerator<'_> {
    fn add_mnemonic(&mut self, mnemonic: &ir::Mnemonic) -> crate::Result<()> {
        let name = format!("parse_{}", mnemonic.name.replace('.', "_"));

        let needs = if let [variant] = mnemonic.variants.as_slice() {
            let (parser, needs) = self.emit_instruction_parser(&name, variant)?;
            self.parsers.push(parser);

            needs
        } else {
            self.add_alternatives(&name, &mnemonic.variants)?
        };

        self.mnemonic2parser
            .insert(mnemonic.name.clone(), (name, needs));

        Ok(())
    }

    fn add_alternatives(
        &mut self,
        parser_name: &str,
        variants: &[ir::Variant],
    ) -> crate::Result<Needs> {
        assert!(!variants.is_empty());

        /// A closure calling the variant, or just its name if the closure
        /// would be redundant.
        fn callable(name: &str, needs: Needs) -> String {
            let invocation = format!("{name}({})", needs.arguments("parser"));
            if needs.parser && !needs.ctx && !needs.label {
                name.to_owned()
            } else if needs.parser {
                format!("|parser| {invocation}")
            } else {
                format!("|_| {invocation}")
            }
        }

        let mut needs = Needs {
            parser: true,
            ..Needs::default()
        };
        let mut functions = Vec::<(String, Needs)>::new();

        for (id, variant) in variants.iter().enumerate() {
            let name = format!("{parser_name}_case{id}");
            let (parser, n) = self.emit_instruction_parser(&name, variant)?;
            self.parsers.push(parser);

            needs.ctx |= n.ctx;
            needs.parser |= n.parser;
            needs.label |= n.label;
            functions.push((name, n));
        }

        let args = needs.parameters();

        let mut s = String::new();
        w!(s, "fn {parser_name}({args}) -> crate::Result<u32> {{");
        w!(s, "let mut alternatives = Alternatives::default();");
        for (id, (name, n)) in functions.iter().enumerate() {
            if self.emit_comments {
                w!(s, "// variant #{}", id + 1);
            }
            w!(
                s,
                "if let Some(code) = alternatives.attempt(parser, {}) {{",
                callable(name, *n)
            );
            w!(s, "return Ok(code);");
            w!(s, "}}");
        }

        // the error of the variant which got furthest
        w!(s, "alternatives.failure()");
        w!(s, "}}");

        self.parsers.push(s);

        Ok(needs)
    }

    fn emit_instruction_parser(
        &mut self,
        name: &str,
        variant: &ir::Variant,
    ) -> crate::Result<(RustCode, Needs)> {
        let mut f = String::new();

        let encoder_needs_ctx = self.encoder_needs_ctx[variant.encoder.as_str()];
        let mut needs = Needs {
            parser: !variant.steps.is_empty(),
            ctx: encoder_needs_ctx || variant.guards.iter().any(|g| g.expr.uses_context()),
            label: false,
        };

        if !variant.constants.is_empty() {
            if self.emit_comments {
                w!(f, "// predefined constants");
            }
            for (name, val) in &variant.constants {
                if let ir::Constant::Struct { typename, fields } = val {
                    w!(f, "let {name} = {typename}{{");
                    for (fieldname, value) in fields {
                        w!(f, "{fieldname}: {},", rust::pattern(value));
                    }
                    w!(f, "}};");
                } else {
                    w!(f, "let {name} = {};", rust::constant(val));
                }
            }
        }

        if !variant.steps.is_empty() {
            if self.emit_comments {
                w!(f, "// parse arguments");
            }
            let (invocation, needs_label) = self.emit_common_parser(&variant.steps)?;

            w!(f, "{invocation};");
            needs.label = needs_label;
        }

        if !variant.guards.is_empty() {
            w!(f, "{}", emit_guards(&variant.guards));
        }

        w!(f, "{}(", variant.encoder);
        for (i, arg) in variant.args.iter().enumerate() {
            if i > 0 {
                w!(f, ", ");
            }

            match arg {
                ir::Arg::Var(binding) => {
                    w!(f, "{binding}");
                }
                ir::Arg::Constant(ir::Constant::Int(v)) => {
                    w!(f, "0x{v:x}");
                }
                ir::Arg::Constant(c) => {
                    w!(f, "{}", rust::constant(c));
                }
                ir::Arg::Truncated(bv) => {
                    w!(f, "{}", rust::bitvector_new_safe(bv));
                }
                ir::Arg::Csr { name, code } => {
                    w!(f, "{name}");
                    self.referenced_csrs.insert(name.clone(), *code);
                }
            }
        }

        if encoder_needs_ctx {
            if !variant.args.is_empty() {
                w!(f, ", ");
            }

            w!(f, "ctx");
        }

        w!(f, ")");

        let args = needs.parameters();

        let mut s = String::new();
        w!(s, "fn {name}({args}) -> crate::Result<u32> {{");

        w!(s, "{f}");
        w!(s, "}}");

        Ok((s, needs))
    }

    fn emit_common_parser(&mut self, steps: &[ir::Step]) -> crate::Result<(String, bool)> {
        let id = format!("{steps:?}");
        if let Some(cp) = self.common_parsers.get(&id) {
            return Ok((cp.invocation.clone(), cp.needs_label));
        }

        let mut bindings = ParserBindings::default();

        let mut needs_label = false;

        let mut f = String::new();
        for step in steps {
            match step {
                ir::Step::Comma => {
                    w!(f, "parser.expect_comma()?;");
                }
                ir::Step::Whitespace => {
                    w!(f, "parser.skip_ws();");
                }
                ir::Step::Literal(fixed) => {
                    w!(f, "parser.expect(\"{fixed}\")?;");
                }
                ir::Step::Zero => {
                    w!(f, "parser.expect_zero()?;");
                }
                ir::Step::StackPointer => {
                    w!(f, "sp_reg_name(parser)?;");
                }
                ir::Step::Operand {
                    binding,
                    typ,
                    kind,
                    split,
                } => {
                    let call = match kind {
                        ir::OperandKind::Signed { width } => {
                            format!("parser.expect_signed_immediate::<{width}>()")
                        }
                        ir::OperandKind::Unsigned { width } => {
                            format!("parser.expect_unsigned_immediate::<{width}>()")
                        }
                        ir::OperandKind::OptionalSigned { width } => {
                            format!("parser.optional_signed::<{width}>()")
                        }
                        ir::OperandKind::SignedOrUnsigned { width } => {
                            format!("parser.expect_signed_or_unsigned_immediate::<{width}>()")
                        }
                        ir::OperandKind::Csr => "csr_name_map(parser)".to_owned(),
                        ir::OperandKind::Label { width } => {
                            needs_label = true;
                            format!("resolve_label::<{width}>(parser, l)")
                        }
                        ir::OperandKind::Imm5Plus1 => "parser.simm5_plus_1()".to_owned(),
                        ir::OperandKind::Named { parser } => format!("{parser}(parser)"),
                    };
                    w!(f, "let {binding} = {call}?;");

                    if let Some(typ) = typ {
                        bindings.add(binding, typ);
                    }

                    match split {
                        Some(ir::Split::Bits(pieces)) => {
                            f += &make_binary_concatenation_deconstruction(
                                binding,
                                pieces,
                                &mut bindings,
                                self.emit_comments,
                            );
                        }
                        Some(ir::Split::Fields(fields)) => {
                            let mut shift = 0;
                            for (symbol, bit_width) in fields {
                                w!(
                                    f,
                                    "let val = ({binding} >> {shift}) & ((1 << {bit_width}) - 1);"
                                );
                                let bit_vector = rust::bitvector_typename(*bit_width);
                                w!(f, "let {symbol} = {bit_vector}::new(val);");

                                bindings.add(symbol, &ir::Ty::Bits(*bit_width));

                                shift += bit_width;
                            }
                        }
                        None => (),
                    }
                }
            }
        }

        let mut args = vec!["parser: &mut Parser".to_string()];
        if needs_label {
            args.push("l: &mut dyn LabelResolverTrait".into());
        }

        let args = args.join(", ");
        let invocation_args = if needs_label { "parser, l" } else { "parser " };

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

    fn emit_dispatcher_function(&self) -> String {
        let mut f = String::new();

        w!(f, "/// Assembles a single instruction.");
        w!(f, "///");
        w!(
            f,
            "/// The caller has to pass a trimmed line, i.e. the result of `str::trim()`:"
        );
        w!(
            f,
            "/// there are no leading spaces and no comments, the line is not split."
        );
        w!(
            f,
            "pub fn assemble(s: &str, ctx: &Context, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {{"
        );
        w!(f, "let mut p = Parser::new(s);");
        w!(
            f,
            "let code = assemble_aux(&mut p, ctx, l).map_err(|e| e.explain_missing_operand(s))?;"
        );
        // the parsers of instructions read what they need and stop
        w!(f, "p.expect_end()?;");
        w!(f, "Ok(code)");
        w!(f, "}}");

        w!(
            f,
            "fn assemble_aux(p: &mut Parser, ctx: &Context, l: &mut dyn LabelResolverTrait) -> crate::Result<u32> {{"
        );
        w!(f, "let ident = p.consume_instruction();");
        // byte-string patterns let the compiler branch on the length and single bytes
        w!(f, "match ident.as_bytes() {{");
        for (mnemonic, (parser, needs)) in &self.mnemonic2parser {
            let args = needs.arguments("p");
            w!(f, "b\"{mnemonic}\" => {parser}({args}),");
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

        for (name, code) in &self.referenced_csrs {
            w!(f, "#[allow(non_upper_case_globals)]");
            w!(f, "const {name}: csreg = csreg::new(0x{code:x});");
        }

        f
    }
}

fn emit_instruction_encoder(encoder: &ir::Encoder, emit_comments: bool) -> crate::Result<String> {
    let mut f = String::new();
    let mut bindings = ParserBindings::default();

    for (param, pieces) in &encoder.splits {
        f += &make_binary_concatenation_deconstruction(param, pieces, &mut bindings, emit_comments);
    }

    if emit_comments {
        w!(f, "// instruction assembling");
    }

    match &encoder.body {
        ir::Body::Single { guards, word } => {
            f += &emit_guards(guards);
            f += &format!("Ok({})\n", emit_word(word));
        }
        ir::Body::Verbatim {
            guards, variable, ..
        } => {
            f += &emit_guards(guards);
            f += &format!("Ok({variable}.val)\n");
        }
        ir::Body::Switch {
            selectors,
            cases,
            ladder,
            fallback,
        } => {
            let tuple = |items: Vec<String>| {
                if items.len() > 1 {
                    format!("({})", items.join(", "))
                } else {
                    items.concat()
                }
            };
            let scrutinee = tuple(
                selectors
                    .iter()
                    .map(|s| {
                        if s.unsigned {
                            format!("{}.val", s.param)
                        } else {
                            s.param.clone()
                        }
                    })
                    .collect(),
            );
            let pattern = |case: &ir::Case| {
                tuple(
                    case.patterns
                        .iter()
                        .map(|p| p.as_ref().map_or("_".to_owned(), rust::pattern))
                        .collect(),
                )
            };

            if *ladder {
                for (i, case) in cases.iter().enumerate() {
                    // If a later case has the same pattern, the guards which
                    // differ select the case rather than report an error.
                    let next = cases[i + 1..].iter().find(|c| c.patterns == case.patterns);
                    let (selecting, checked): (Vec<ir::Guard>, Vec<ir::Guard>) =
                        case.guards.iter().cloned().partition(|guard| {
                            next.is_some_and(|next| !next.guards.contains(guard))
                        });

                    let mut condition = format!("matches!({}, {})", scrutinee, pattern(case));
                    for guard in &selecting {
                        condition += &format!(" && ({})", rust::condition(&guard.expr));
                    }

                    w!(f, "if {} {{", condition);
                    if !checked.is_empty() {
                        w!(f, "{}", emit_guards(&checked));
                    }
                    w!(f, "return Ok({});", emit_word(&case.word));
                    w!(f, "}}");
                }
                w!(f, "err!(\"invalid encoding\")");
            } else {
                w!(f, "match {} {{", scrutinee);
                for case in cases {
                    if !case.guards.is_empty() {
                        w!(f, "{} => {{", pattern(case));
                        w!(f, "{}", emit_guards(&case.guards));
                        w!(f, "Ok({})", emit_word(&case.word));
                        w!(f, "}},");
                    } else {
                        w!(f, "{} => Ok({}),", pattern(case), emit_word(&case.word));
                    }
                }
                if *fallback {
                    w!(f, "_ => err!(\"invalid encoding\"),");
                }
                w!(f, "}}");
            }
        }
        ir::Body::FirstMet { cases, message } => {
            for case in cases {
                w!(f, "if {} {{", rust::condition(&case.when.expr));
                if !case.guards.is_empty() {
                    w!(f, "{}", emit_guards(&case.guards));
                }
                w!(f, "  return Ok({})", emit_word(&case.word));
                w!(f, "}}");
            }

            w!(f, "err!(\"{message}\")");
        }
    }

    let mut params: Vec<String> = encoder
        .params
        .iter()
        .map(|(name, typ)| format!("{name}: {}", rust::typename(typ)))
        .collect();
    if encoder.needs_context() {
        params.push("ctx: &Context".into());
    }

    let mut s = format!(
        "pub(crate) fn {}({}) -> crate::Result<u32> {{\n",
        encoder.name,
        params.join(", ")
    );

    s += &f;
    w!(s, "}}");

    Ok(s)
}

fn emit_word(word: &[ir::Field]) -> String {
    let fields: Vec<String> = word
        .iter()
        .map(|field| {
            let lo = field.lo;

            match &field.source {
                ir::Source::Constant(bv) => {
                    if lo > 0 {
                        format!("({}_u32 << {lo})", rust::bitvector_value(bv))
                    } else {
                        format!("{}_u32", rust::bitvector_value(bv))
                    }
                }
                ir::Source::Function { function, args } => {
                    format!("({function}({}).val << {lo})", args.join(", "))
                }
                ir::Source::Variable(name) => format!("({name}.val << {lo})"),
                ir::Source::Raw(name) => name.clone(),
                ir::Source::Slice { variable, from } => {
                    let mask = (1_u64 << field.width) - 1;
                    let bits = format!("(({variable}.val >> {from}) & 0b{mask:b})");
                    if lo > 0 {
                        format!("({bits} << {lo})")
                    } else {
                        bits
                    }
                }
            }
        })
        .collect();

    fields.join(" |\n") + "\n"
}

struct ParserBinding {
    binding: RustSymbol,
    typ: RustTypename,
}

#[derive(Default)]
struct ParserBindings(Vec<ParserBinding>);

impl ParserBindings {
    fn add(&mut self, binding: &str, typ: &ir::Ty) {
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

/**
    Generate code for deconstruction of assignement like:

    (name : bitvector(5)) @ 0b111 = binding
*/
fn make_binary_concatenation_deconstruction(
    binding: &str,
    pieces: &[ir::Piece],
    bindings: &mut ParserBindings,
    emit_comments: bool,
) -> String {
    let mut f = String::new();

    if emit_comments {
        w!(f, "// deconstruction of `{binding}`");
    }

    let subword = |offset: usize| {
        if offset > 0 {
            format!("{binding}.val >> {offset}")
        } else {
            format!("{binding}.val")
        }
    };

    for piece in pieces {
        match piece {
            ir::Piece::Constant { lo, bits } => {
                // concrete value
                let lo = *lo;
                let bit_width = bits.bit_width;
                let typ = rust::bitvector_typename(bit_width);

                w!(f, "let actual = {typ}::from_subword({});", subword(lo));
                w!(f, "let expected = {};", rust::bitvector_new(bits));
                w!(f, "if actual != expected {{");
                let hi = lo + bit_width - 1;
                let expected = rust::bitvector_value(bits);
                let got = format!("got 0b{{:0{bit_width}b}}");
                let range = if bit_width > 1 {
                    format!("bits [{hi}:{lo}]")
                } else {
                    format!("bit #{lo}")
                };
                let verb = if bit_width > 1 { "have" } else { "has" };
                let details = format!("{range} {verb} to be {expected}, {got}");

                // zeros at the bottom make the value a multiple of a power of two
                let message = if lo == 0 && bits.val == 0 {
                    let multiple = 1_u64 << bit_width;

                    format!("immediate must be a multiple of {multiple} ({details})")
                } else {
                    details
                };

                w!(f, "  return err!(\"{message}\", actual.val);");
                w!(f, "}}");
            }
            ir::Piece::Variable { lo, width, name } => {
                let typ = rust::bitvector_typename(*width);

                w!(f, "let {name} = {typ}::from_subword({});", subword(*lo));

                bindings.add(name, &ir::Ty::Bits(*width));
            }
        }
    }

    f
}

/// Formats the generated file, so it doesn't differ from the output of `cargo fmt`.
pub(super) fn format_file(path: &Path) -> crate::Result<()> {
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
        bindings.add("rd", &ir::Ty::Bits(5));
        bindings.add("rs1", &ir::Ty::Bits(5));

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
        let bits = |lo, bit_width| ir::Piece::Constant {
            lo,
            bits: crate::model::BitVector { val: 0, bit_width },
        };
        let variable = |lo| ir::Piece::Variable {
            lo,
            width: 5,
            name: "uimm".to_owned(),
        };
        let deconstruct = |pieces: &[ir::Piece]| {
            let mut bindings = ParserBindings::default();

            make_binary_concatenation_deconstruction("tmp", pieces, &mut bindings, false)
        };

        // `(uimm : bitvector(5)) @ 0b00` has zeros at the bottom
        let code = deconstruct(&[bits(0, 2), variable(2)]);
        assert!(
            code.contains("immediate must be a multiple of 4 (bits [1:0] have to be 0b00, got")
        );

        let code = deconstruct(&[bits(0, 1), variable(1)]);
        assert!(code.contains("immediate must be a multiple of 2 (bit #0 has to be 0b0, got"));

        // constant bits above the bottom
        let code = deconstruct(&[variable(0), bits(5, 1)]);
        assert!(code.contains("\"bit #5 has to be 0b0, got"));
        assert!(!code.contains("multiple"));
    }
}
