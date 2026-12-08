use crate::generator::rust;
use crate::ir::Constant;
use crate::ir::Expr;
use crate::ir::Op;
use crate::ir::Rhs;
use crate::model::BitVector;
use crate::model::FunctionInvocation;
use crate::model::Value;
use crate::model::rewrite;
use crate::sail::Sail;
use log::debug;
use std::collections::HashMap;

pub struct Condition {
    /// What has to be true
    pub expr: Expr,

    /// An error message when the condition is not met
    pub error_msg: String,

    /// What the condition is about, used to merge alternatives in messages
    kind: Kind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Kind {
    Plain,
    /// Several conditions joined with `and` or `or`, its message needs
    /// parentheses when it's a part of another message
    Compound,
    /// At least one of the extensions is enabled
    AnyOfExtensions(Vec<String>),
    /// The argument is equal to one of the values
    AnyOfValues {
        variable: String,
        values: Vec<String>,
    },
    /// The argument of type `bool` is true
    BoolArgument(String),
}

/// The condition that at least one of the extensions is enabled.
fn any_of_extensions(labels: &[&str]) -> Condition {
    let names: Vec<String> = labels
        .iter()
        .map(|label| label.strip_prefix("Ext_").unwrap_or(label).to_owned())
        .collect();

    Condition {
        expr: Expr::AnyEnabled(labels.iter().map(|&label| label.to_owned()).collect()),
        error_msg: extensions_message(&names),
        kind: Kind::AnyOfExtensions(names),
    }
}

/// The condition that the context is in the 32-bit or 64-bit mode.
fn mode_condition(bits: u32) -> Condition {
    let other = match bits {
        32 => 64,
        _ => 32,
    };

    Condition {
        expr: Expr::Mode(bits),
        error_msg: format!("requires {bits}-bit mode (the context is {other}-bit)"),
        kind: Kind::Plain,
    }
}

fn compare(variable: &str, op: Op, rhs: Rhs) -> Expr {
    Expr::Compare {
        variable: variable.to_owned(),
        unsigned: false,
        op,
        rhs,
    }
}

/// The condition that the argument is equal to `rhs`, which is shown as `value`.
fn equality(variable: &str, value: &str, rhs: Rhs) -> Condition {
    Condition {
        expr: compare(variable, Op::Eq, rhs),
        error_msg: format!("argument `{variable}` must be {value}"),
        kind: Kind::AnyOfValues {
            variable: variable.to_owned(),
            values: vec![value.to_owned()],
        },
    }
}

/// The condition that the argument of the type `bool` is true.
fn bool_argument(variable: &str) -> Condition {
    Condition {
        expr: Expr::Flag(variable.to_owned()),
        error_msg: format!("argument `{variable}` must be true"),
        kind: Kind::BoolArgument(variable.to_owned()),
    }
}

/// The condition which is never met.
fn never() -> Condition {
    Condition {
        expr: Expr::Never,
        error_msg: "the instruction is not available".to_owned(),
        kind: Kind::Plain,
    }
}

fn extensions_message(names: &[String]) -> String {
    match names {
        [name] => format!("required extension {name}"),
        _ => format!("required at least one of extension: {}", names.join(" or ")),
    }
}

/// Functions whose result depends on the state of a hart at run time, e.g. on
/// `vtype`, `vl` or `menvcfg`. The assembler can't know it, so a condition which
/// uses one of them is deliberately not checked.
const RUNTIME_DEPENDENT_FUNCTIONS: [&str; 6] = [
    // the vector configuration
    "get_sew",
    "get_lmul_pow",
    // these check `vl`, `vstart` and the vector configuration
    "zvk_check_encdec",
    "zvknhab_check_encdec",
    "zvk_valid_reg_overlap",
    // reads `menvcfg`, `henvcfg` and `senvcfg`
    "zicfiss_xSSE",
];

/// Prefix of functions reading fields of `misa`, which can be changed at run time.
const MISA_GETTER_PREFIX: &str = "_get_Misa_";

fn is_runtime_dependent(name: &str) -> bool {
    RUNTIME_DEPENDENT_FUNCTIONS.contains(&name) || name.starts_with(MISA_GETTER_PREFIX)
}

/// Tells if the value uses a function which depends on the state of a hart.
fn depends_on_runtime_state(value: &Value) -> bool {
    match value {
        Value::FunctionInvocation(FunctionInvocation { name, args }) => {
            is_runtime_dependent(name) || args.iter().any(depends_on_runtime_state)
        }
        Value::Cast(inner, _) => depends_on_runtime_state(inner),
        Value::If(cond, then, otherwise) => [cond, then, otherwise]
            .into_iter()
            .any(|value| depends_on_runtime_state(value)),
        Value::Tuple(values) => values.iter().any(depends_on_runtime_state),
        _ => false,
    }
}

/// How the result of a translation is used: the assembler must never reject
/// what Sail accepts, so a part which can't be translated is
/// - met in a place where the condition is required (`Over`),
/// - not met in a place where the condition is negated (`Under`), because then
///   a not met condition makes the negation true.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Over,
    Under,
}

impl Mode {
    fn negated(self) -> Mode {
        match self {
            Mode::Over => Mode::Under,
            Mode::Under => Mode::Over,
        }
    }
}

enum Translation {
    /// Always met
    True,
    /// Never met
    False,
    Check(Condition),
}

/// Inlined functions can call each other, this protects from endless recursion.
const MAX_DEPTH: usize = 16;

/// Translates a Sail guard into conditions which all have to be met.
///
/// A part which can't be translated is "unknown", see `Mode`. Functions defined
/// in Sail are replaced with their bodies, `if` and `match` are expressed with
/// `and_bool`, `or_bool` and `not`.
pub fn translate_condition(cond: &Value, sail: &Sail) -> crate::Result<Vec<Condition>> {
    let translator = Translator { sail };
    let mut result = Vec::new();
    translator.conjuncts(cond, 0, &mut result)?;

    Ok(result)
}

struct Translator<'a> {
    sail: &'a Sail,
}

impl Translator<'_> {
    /// Collects the conditions which are joined with `and_bool`.
    fn conjuncts(
        &self,
        cond: &Value,
        depth: usize,
        result: &mut Vec<Condition>,
    ) -> crate::Result<()> {
        let cond = strip_casts(cond);

        if let Ok(FunctionInvocation { name, args }) = cond.as_fn_call() {
            if name == "and_bool" {
                for arg in args {
                    self.conjuncts(arg, depth, result)?;
                }

                return Ok(());
            }
        }

        if depth < MAX_DEPTH && self.leaf(cond)?.is_none() {
            if let Some(expanded) = self.expand(cond)? {
                return self.conjuncts(&expanded, depth + 1, result);
            }
        }

        match self.translate(cond, Mode::Over, depth)? {
            Translation::True => (),
            Translation::False => result.push(never()),
            Translation::Check(condition) => result.push(condition),
        }

        Ok(())
    }

    fn translate(&self, cond: &Value, mode: Mode, depth: usize) -> crate::Result<Translation> {
        let cond = strip_casts(cond);

        if let Value::Boolean(value) = cond {
            return Ok(if *value {
                Translation::True
            } else {
                Translation::False
            });
        }

        if let Value::Symbol(variable) = cond {
            return Ok(Translation::Check(bool_argument(variable)));
        }

        if let Ok(FunctionInvocation { name, args }) = cond.as_fn_call() {
            let parts = |mode| {
                args.iter()
                    .map(|arg| self.translate(arg, mode, depth))
                    .collect::<crate::Result<Vec<_>>>()
            };

            match (name.as_str(), args.len()) {
                ("and_bool", _) => return Ok(and(parts(mode)?)),
                ("or_bool", _) => return Ok(or(parts(mode)?)),
                ("not", 1) => return Ok(not(self.translate(&args[0], mode.negated(), depth)?)),
                _ => (),
            }
        }

        if let Some(condition) = self.leaf(cond)? {
            return Ok(Translation::Check(condition));
        }

        if depth < MAX_DEPTH {
            if let Some(expanded) = self.expand(cond)? {
                return self.translate(&expanded, mode, depth + 1);
            }
        }

        if depends_on_runtime_state(cond) {
            debug!("run-time condition {cond:?} is ignored");
        } else {
            debug!("unknown condition {cond:?} is not checked");
        }

        Ok(match mode {
            Mode::Over => Translation::True,
            Mode::Under => Translation::False,
        })
    }

    /// Translates a condition which is not composed of others.
    fn leaf(&self, cond: &Value) -> crate::Result<Option<Condition>> {
        if let Some(condition) = self.label_comparison(cond)? {
            return Ok(Some(condition));
        }

        Ok(resolve_arch_condition(cond).or_else(|| resolve_runtime_cond(cond)))
    }

    /// Translates `eq_anything(argument, LABEL)` and `neq_anything(argument, LABEL)`.
    fn label_comparison(&self, cond: &Value) -> crate::Result<Option<Condition>> {
        let Ok(FunctionInvocation { name, args }) = cond.as_fn_call() else {
            return Ok(None);
        };
        let ("eq_anything" | "neq_anything", [Value::Symbol(variable), Value::Symbol(label)]) =
            (name.as_str(), args.as_slice())
        else {
            return Ok(None);
        };
        let Some(typename) = self.sail.enum_of_label(label)? else {
            return Ok(None);
        };

        let rhs = Rhs::Constant(Constant::Label {
            typename: typename.to_string(),
            label: label.clone(),
        });
        Ok(Some(if name == "eq_anything" {
            equality(variable, label, rhs)
        } else {
            Condition {
                expr: compare(variable, Op::Ne, rhs),
                error_msg: format!("argument `{variable}` must not be {label}"),
                kind: Kind::Plain,
            }
        }))
    }

    /// Replaces `if`, `match` and a call of a function defined in Sail with an
    /// equivalent expression.
    fn expand(&self, value: &Value) -> crate::Result<Option<Value>> {
        let call = |name: &str, args: Vec<Value>| {
            Value::FunctionInvocation(FunctionInvocation {
                name: name.to_owned(),
                args,
            })
        };
        let not = |value: &Value| call("not", vec![value.clone()]);

        match value {
            // e.g. what to do with a reserved encoding depends on a platform
            // parameter, but it's never accepted
            Value::Match(_, arms) if arms.iter().all(|arm| rejects(&arm.value)) => {
                Ok(Some(Value::Boolean(false)))
            }
            Value::If(cond, then, otherwise) => Ok(Some(call(
                "or_bool",
                vec![
                    call("and_bool", vec![(**cond).clone(), (**then).clone()]),
                    call("and_bool", vec![not(cond), (**otherwise).clone()]),
                ],
            ))),
            Value::Match(scrutinee, arms) => {
                let equals = |pattern: &Value| match pattern {
                    Value::Integer(_) => {
                        call("eq_int", vec![(**scrutinee).clone(), pattern.clone()])
                    }
                    _ => call("eq_anything", vec![(**scrutinee).clone(), pattern.clone()]),
                };

                let mut previous = Vec::new();
                let mut alternatives = Vec::new();
                for arm in arms {
                    let guard = match &arm.pattern {
                        Some(pattern) => {
                            let guard = equals(pattern);
                            previous.push(guard.clone());

                            guard
                        }
                        None => not(&call("or_bool", previous.clone())),
                    };

                    alternatives.push(call("and_bool", vec![guard, arm.value.clone()]));
                }

                Ok(Some(call("or_bool", alternatives)))
            }
            Value::FunctionInvocation(FunctionInvocation { name, args }) => {
                if is_runtime_dependent(name) || !self.sail.is_function(name) {
                    return Ok(None);
                }

                // functions which can't be parsed are unknown
                let Ok(function) = self.sail.get_function(name) else {
                    return Ok(None);
                };
                if function.params.len() != args.len() {
                    return Ok(None);
                }

                let arguments: HashMap<&str, Value> = function
                    .params
                    .iter()
                    .zip(args)
                    .map(|(param, arg)| {
                        let arg = if param.register {
                            call(REGISTER_BITS, vec![arg.clone()])
                        } else {
                            arg.clone()
                        };

                        (param.name.as_str(), arg)
                    })
                    .collect();

                Ok(Some(rewrite(&function.body, &|v| match v {
                    Value::Symbol(symbol) => arguments.get(symbol.as_str()).cloned(),
                    _ => None,
                })))
            }
            _ => Ok(None),
        }
    }
}

/// Marks an argument as the bits of a register, see `Parameter::register`.
const REGISTER_BITS: &str = "Regidx";

/// Tells if the value of a condition means that something is not allowed.
fn rejects(value: &Value) -> bool {
    match strip_casts(value) {
        Value::Boolean(false) => true,
        Value::FunctionInvocation(FunctionInvocation { name, .. }) => name == "reserved_behavior",
        _ => false,
    }
}

fn strip_casts(cond: &Value) -> &Value {
    match cond {
        Value::Cast(inner, _) => strip_casts(inner),
        _ => cond,
    }
}

fn and(parts: Vec<Translation>) -> Translation {
    let mut checks = Vec::new();
    for part in parts {
        match part {
            Translation::False => return Translation::False,
            Translation::True => (),
            Translation::Check(condition) => checks.push(condition),
        }
    }

    match combine(checks, Expr::All, " and ") {
        Some(condition) => Translation::Check(condition),
        None => Translation::True,
    }
}

fn or(parts: Vec<Translation>) -> Translation {
    let mut checks = Vec::new();
    for part in parts {
        match part {
            Translation::True => return Translation::True,
            Translation::False => (),
            Translation::Check(condition) => checks.push(condition),
        }
    }

    if checks.is_empty() {
        return Translation::False;
    }

    Translation::Check(combine_alternatives(checks))
}

fn not(part: Translation) -> Translation {
    match part {
        Translation::True => Translation::False,
        Translation::False => Translation::True,
        Translation::Check(condition) => Translation::Check(negate(condition)),
    }
}

fn negate(condition: Condition) -> Condition {
    let error_msg = match &condition.kind {
        Kind::BoolArgument(variable) => format!("argument `{variable}` must be false"),
        _ => format!("not ({})", condition.error_msg),
    };

    Condition {
        expr: Expr::Not(Box::new(condition.expr)),
        error_msg,
        kind: Kind::Plain,
    }
}

fn combine(
    mut parts: Vec<Condition>,
    join: fn(Vec<Expr>) -> Expr,
    word: &str,
) -> Option<Condition> {
    if parts.len() <= 1 {
        return parts.pop();
    }

    let message = |c: &Condition| match c.kind {
        Kind::Compound => format!("({})", c.error_msg),
        _ => c.error_msg.clone(),
    };
    let error_msg = parts.iter().map(message).collect::<Vec<_>>().join(word);

    Some(Condition {
        expr: join(parts.into_iter().map(|c| c.expr).collect()),
        error_msg,
        kind: Kind::Compound,
    })
}

/// Combines conditions of which at least one has to be met. When all of them
/// are about extensions, the result is one condition on all these extensions,
/// and when all of them are about the values of one argument, on all the values.
fn combine_alternatives(parts: Vec<Condition>) -> Condition {
    let extensions = merged_extensions(&parts);
    let values = merged_values(&parts);

    let mut result = combine(parts, Expr::Any, " or ").expect("a condition has parts");
    if let Some(names) = extensions {
        result.error_msg = extensions_message(&names);
        result.kind = Kind::AnyOfExtensions(names);
    } else if let Some((variable, values)) = values {
        result.error_msg = format!("argument `{variable}` must be {}", values.join(" or "));
        result.kind = Kind::AnyOfValues { variable, values };
    }

    result
}

/// Names of extensions, when all the conditions are about extensions.
fn merged_extensions(parts: &[Condition]) -> Option<Vec<String>> {
    let mut names = Vec::<String>::new();
    for part in parts {
        let Kind::AnyOfExtensions(part_names) = &part.kind else {
            return None;
        };

        for name in part_names {
            if !names.contains(name) {
                names.push(name.clone());
            }
        }
    }

    Some(names)
}

/// The argument and its values, when all the conditions are about one argument.
fn merged_values(parts: &[Condition]) -> Option<(String, Vec<String>)> {
    let Kind::AnyOfValues { variable, .. } = &parts.first()?.kind else {
        return None;
    };

    let mut values = Vec::<String>::new();
    for part in parts {
        let Kind::AnyOfValues {
            variable: other,
            values: part_values,
        } = &part.kind
        else {
            return None;
        };
        if other != variable {
            return None;
        }

        for value in part_values {
            if !values.contains(value) {
                values.push(value.clone());
            }
        }
    }

    Some((variable.clone(), values))
}

pub fn resolve_arch_condition(cond: &Value) -> Option<Condition> {
    let FunctionInvocation { name, args } = cond.as_fn_call().ok()?;

    match (name.as_str(), args.len()) {
        ("eq_int", 2) => {
            if is_symbol(&args[0], "xlen") {
                match args[1].as_integer().unwrap_or(0) {
                    32 => return Some(mode_condition(32)),
                    64 => return Some(mode_condition(64)),
                    _ => (),
                }
            }
        }
        ("gteq_int", 2) => {
            if is_symbol(&args[0], "xlen") && args[1].as_integer().unwrap_or(0) == 64 {
                return Some(mode_condition(64));
            }
        }
        ("currentlyEnabled", 1) => {
            if let Value::Symbol(sym) = &args[0] {
                return Some(any_of_extensions(&[sym]));
            }
        }
        ("lteq_int" | "lt_int", 2) => {
            if let (Value::Symbol(variable), Some(factor)) = (&args[0], xlen_bytes_factor(&args[1]))
            {
                let (op, text) = if name == "lt_int" {
                    (Op::Lt, "be less than")
                } else {
                    (Op::Le, "not exceed")
                };

                return Some(Condition {
                    expr: compare(variable, op, Rhs::XlenBytes(factor)),
                    error_msg: match factor {
                        1 => format!("argument `{variable}` must {text} XLEN/8 bytes"),
                        _ => format!("argument `{variable}` must {text} {factor}*XLEN/8 bytes"),
                    },
                    kind: Kind::Plain,
                });
            }
        }
        ("hartSupports", 1) => {
            if let Value::Symbol(sym) = &args[0] {
                let name = sym.strip_prefix("Ext_").unwrap_or(sym);

                return Some(Condition {
                    expr: Expr::Supported(sym.clone()),
                    error_msg: extensions_message(&[name.to_owned()]),
                    kind: Kind::AnyOfExtensions(vec![name.to_owned()]),
                });
            }
        }
        ("in32BitMode", 0) => return Some(mode_condition(32)),
        ("haveSingleFPU", 0) => return Some(any_of_extensions(&["Ext_F", "Ext_Zfinx"])),
        ("haveDoubleFPU", 0) => return Some(any_of_extensions(&["Ext_D", "Ext_Zdinx"])),
        ("haveHalfMin", 0) => {
            return Some(any_of_extensions(&[
                "Ext_Zfh",
                "Ext_Zhinx",
                "Ext_Zfhmin",
                "Ext_Zhinxmin",
            ]));
        }
        ("haveHalfFPU", 0) => return Some(any_of_extensions(&["Ext_Zfh", "Ext_Zhinx"])),
        _ => (),
    }

    None
}

/// The factor of `xlen_bytes` or `mult_atom(xlen_bytes, factor)`.
fn xlen_bytes_factor(value: &Value) -> Option<u32> {
    if is_symbol(value, "xlen_bytes") {
        return Some(1);
    }

    match value.as_fn_call() {
        Ok(FunctionInvocation { name, args }) if name == "mult_atom" => match args.as_slice() {
            [bytes, Value::Integer(n)] if is_symbol(bytes, "xlen_bytes") => u32::try_from(*n).ok(),
            _ => None,
        },
        _ => None,
    }
}

/// Registers which are defined in `sail_types.rs`
pub const REGISTER_CONSTANTS: [&str; 5] = ["zreg", "sp", "ra", "t0", "x1"];

/// Names which are not arguments of an instruction
const SYSTEM_PARAMETERS: [&str; 5] = ["xlen", "flen", "vlen", "elen", "xlen_bytes"];

/// The argument whose bits are accessed, and whether it's a register.
fn bits_of(value: &Value) -> Option<(&String, bool)> {
    match value {
        Value::Symbol(variable) => Some((variable, false)),
        Value::FunctionInvocation(FunctionInvocation { name, args }) if name == REGISTER_BITS => {
            match args.as_slice() {
                [Value::Symbol(variable)] => Some((variable, true)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// A literal, or `zeros(n)`.
fn bitvector_constant(value: &Value) -> Option<BitVector> {
    match value {
        Value::BitVector(bv) => Some(bv.clone()),
        Value::FunctionInvocation(FunctionInvocation { name, args }) if name == "zeros" => {
            match args.as_slice() {
                [Value::Integer(width @ 1..=64)] => BitVector::try_new(0, *width as usize).ok(),
                _ => None,
            }
        }
        _ => None,
    }
}

pub fn resolve_runtime_cond(cond: &Value) -> Option<Condition> {
    let FunctionInvocation { name, args } = cond.as_fn_call().ok()?;

    fn value(expr: Expr, error_msg: String) -> Option<Condition> {
        Some(Condition {
            expr,
            error_msg,
            kind: Kind::Plain,
        })
    }

    match (name.as_str(), args.len()) {
        ("neq_bits", 2) => {
            if let Value::Symbol(variable) = &args[0] {
                if let Some(bv) = bitvector_constant(&args[1]) {
                    let forbidden = if bv.val == 0 {
                        "zero".to_owned()
                    } else {
                        rust::bitvector_value(&bv)
                    };

                    return value(
                        compare(variable, Op::Ne, Rhs::Constant(Constant::Bits(bv))),
                        format!("argument `{variable}` must not be {forbidden}"),
                    );
                }
            }
        }
        ("eq_anything", 2) => {
            if let (Value::Symbol(variable), Value::Symbol(constant)) = (&args[0], &args[1]) {
                // only registers are known, other values are enumeration labels
                if REGISTER_CONSTANTS.contains(&constant.as_str()) {
                    let name = if constant == "zreg" { "x0" } else { constant };

                    return Some(equality(
                        variable,
                        name,
                        Rhs::Constant(Constant::Name(constant.clone())),
                    ));
                }
            }
        }
        ("eq_int" | "neq_int" | "lteq_int" | "gteq_int" | "lt_int" | "gt_int", 2) => {
            if let (Value::Symbol(variable), Value::Integer(n)) = (&args[0], &args[1]) {
                // system parameters, e.g. `xlen`, are not arguments
                if !SYSTEM_PARAMETERS.contains(&variable.as_str()) {
                    if name == "eq_int" {
                        return Some(equality(variable, &n.to_string(), Rhs::Int(*n)));
                    }

                    let (op, text) = match name.as_str() {
                        "neq_int" => (Op::Ne, "must not be"),
                        "lteq_int" => (Op::Le, "must be at most"),
                        "gteq_int" => (Op::Ge, "must be at least"),
                        "lt_int" => (Op::Lt, "must be less than"),
                        _ => (Op::Gt, "must be greater than"),
                    };

                    return value(
                        compare(variable, op, Rhs::Int(*n)),
                        format!("argument `{variable}` {text} {n}"),
                    );
                }
            }
        }
        ("<_u", 2) => {
            if let (Value::Symbol(variable), Value::Integer(n)) = (&args[0], &args[1]) {
                return value(
                    Expr::Compare {
                        variable: variable.clone(),
                        unsigned: true,
                        op: Op::Lt,
                        rhs: Rhs::Int(*n),
                    },
                    format!("argument `{variable}` must be less than {n}"),
                );
            }
        }
        ("eq_bits", 2) => {
            if let (Value::FunctionInvocation(access), Value::BitVector(bv)) = (&args[0], &args[1])
            {
                if let ("bitvector_access", [accessed, Value::Integer(bit)]) =
                    (access.name.as_str(), access.args.as_slice())
                    && let Some((variable, register)) = bits_of(accessed)
                {
                    return value(
                        Expr::BitTest {
                            variable: variable.clone(),
                            bit: *bit,
                            value: bv.val,
                            register,
                        },
                        format!(
                            "bit #{bit} of argument `{variable}` has to be {}",
                            rust::bitvector_value(bv)
                        ),
                    );
                }
            }
        }
        ("neq_anything", 2) => {
            if let Value::Symbol(variable) = &args[0] {
                if let Value::Symbol(constant) = &args[1] {
                    let name = if constant == "zreg" { "x0" } else { constant };

                    return value(
                        compare(
                            variable,
                            Op::Ne,
                            Rhs::Constant(Constant::Name(constant.clone())),
                        ),
                        format!("argument `{variable}` must not be {name}"),
                    );
                }
            }
        }
        _ => (),
    }

    None
}

fn is_symbol(v: &Value, expected: &str) -> bool {
    if let Ok(name) = v.as_symbol() {
        name == expected
    } else {
        false
    }
}

fn is_extension_condition(cond: &Value) -> bool {
    let Ok(FunctionInvocation { name, .. }) = cond.as_fn_call() else {
        return false;
    };

    matches!(
        name.as_str(),
        "currentlyEnabled" | "haveSingleFPU" | "haveDoubleFPU" | "haveHalfMin" | "haveHalfFPU"
    )
}

/**
    Function simplifies condition having mixed preconditions
    regarding ISA extensions and others.
*/
pub fn simplify_condition(cond: &Value) -> Value {
    rewrite(cond, &|v| simplify_aux(v))
}

fn simplify_aux(v: &Value) -> Option<Value> {
    if is_extension_condition(v) {
        return Some(Value::Unit);
    }

    let FunctionInvocation { name, args } = v.as_fn_call().ok()?;
    if !matches!(name.as_str(), "and_bool" | "or_bool") {
        return None;
    }

    let mut newargs: Vec<Value> = args.iter().filter(|v| !v.is_unit()).cloned().collect();

    match newargs.len() {
        0 => Some(Value::Unit),
        1 => Some(newargs.pop().unwrap()),
        _ => Some(Value::FunctionInvocation(FunctionInvocation {
            name: name.clone(),
            args: newargs,
        })),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn empty_sail() -> Sail {
        Sail::new(String::new()).unwrap()
    }

    fn call(name: &str, args: Vec<Value>) -> Value {
        Value::FunctionInvocation(FunctionInvocation {
            name: name.to_owned(),
            args,
        })
    }

    fn ext(name: &str) -> Value {
        call(
            "currentlyEnabled",
            vec![Value::Symbol(format!("Ext_{name}"))],
        )
    }

    /// Something which can't be translated
    fn unknown() -> Value {
        call("get_sew", vec![])
    }

    fn exprs(cond: &Value) -> Vec<String> {
        translate_condition(cond, &empty_sail())
            .unwrap()
            .into_iter()
            .map(|c| rust::condition(&c.expr))
            .collect()
    }

    #[test]
    fn test_nested_and_gives_separate_checks() {
        let cond = call(
            "and_bool",
            vec![
                ext("D"),
                call("and_bool", vec![ext("Zfa"), call("in32BitMode", vec![])]),
            ],
        );

        assert_eq!(
            exprs(&cond),
            [
                "is_extension_enabled(ctx, Extension::Ext_D)",
                "is_extension_enabled(ctx, Extension::Ext_Zfa)",
                "ctx.is_32bit()"
            ]
        );
    }

    #[test]
    fn test_unknown_operand_of_and_is_dropped() {
        let cond = call("and_bool", vec![ext("D"), unknown()]);

        assert_eq!(
            exprs(&cond),
            ["is_extension_enabled(ctx, Extension::Ext_D)"]
        );
        assert!(exprs(&unknown()).is_empty());
    }

    #[test]
    fn test_or_with_unknown_operand_is_unknown() {
        let cond = call("or_bool", vec![ext("D"), unknown()]);

        assert!(exprs(&cond).is_empty());
    }

    #[test]
    fn test_unknown_is_dropped_before_or_is_considered() {
        let branch = |name| call("and_bool", vec![ext(name), unknown()]);
        let cond = call("or_bool", vec![branch("Zve32x"), branch("Zve64x")]);

        assert_eq!(
            exprs(&cond),
            [
                "(is_extension_enabled(ctx, Extension::Ext_Zve32x)) || (is_extension_enabled(ctx, Extension::Ext_Zve64x))"
            ]
        );
    }

    #[test]
    fn test_not() {
        assert_eq!(
            exprs(&call("not", vec![ext("D")])),
            ["!(is_extension_enabled(ctx, Extension::Ext_D))"]
        );
        assert!(exprs(&call("not", vec![unknown()])).is_empty());
    }

    #[test]
    fn test_uses_context() {
        let runtime = call(
            "neq_anything",
            vec![Value::Symbol("rd".into()), Value::Symbol("zreg".into())],
        );
        let both = call("and_bool", vec![runtime.clone(), ext("D")]);

        let flags: Vec<_> = translate_condition(&both, &empty_sail())
            .unwrap()
            .iter()
            .map(|c| c.expr.uses_context())
            .collect();
        assert_eq!(flags, [false, true]);
    }

    fn messages(cond: &Value) -> Vec<String> {
        translate_condition(cond, &empty_sail())
            .unwrap()
            .into_iter()
            .map(|c| c.error_msg)
            .collect()
    }

    #[test]
    fn test_message_of_alternative_extensions() {
        let cond = call("or_bool", vec![ext("Zkne"), ext("Zknd")]);
        assert_eq!(
            messages(&cond),
            ["required at least one of extension: Zkne or Zknd"]
        );

        // chains are merged, duplicates are dropped
        let nested = call(
            "or_bool",
            vec![ext("A"), call("or_bool", vec![ext("B"), ext("A")])],
        );
        assert_eq!(
            messages(&nested),
            ["required at least one of extension: A or B"]
        );

        // helpers and extensions are alternatives as well
        let cond = call("or_bool", vec![call("haveHalfFPU", vec![]), ext("Zvfh")]);
        assert_eq!(
            messages(&cond),
            ["required at least one of extension: Zfh or Zhinx or Zvfh"]
        );
    }

    #[test]
    fn test_message_of_single_extension() {
        assert_eq!(messages(&ext("Zkne")), ["required extension Zkne"]);
        assert_eq!(
            messages(&call("haveSingleFPU", vec![])),
            ["required at least one of extension: F or Zfinx"]
        );
    }

    #[test]
    fn test_message_of_mixed_alternatives() {
        let cond = call(
            "or_bool",
            vec![
                ext("A"),
                call(
                    "eq_int",
                    vec![Value::Symbol("xlen".into()), Value::Integer(32)],
                ),
            ],
        );

        assert_eq!(
            messages(&cond),
            ["required extension A or requires 32-bit mode (the context is 64-bit)"]
        );
    }

    #[test]
    fn test_message_of_values_of_argument() {
        let symbol = |name: &str| Value::Symbol(name.to_owned());
        let width_is = |n| call("eq_int", vec![symbol("width"), Value::Integer(n)]);

        assert_eq!(messages(&width_is(4)), ["argument `width` must be 4"]);

        let cond = call(
            "or_bool",
            vec![width_is(4), call("or_bool", vec![width_is(8), width_is(4)])],
        );
        assert_eq!(messages(&cond), ["argument `width` must be 4 or 8"]);

        let registers = call(
            "or_bool",
            ["ra", "t0"]
                .map(|r| call("eq_anything", vec![symbol("rs1"), symbol(r)]))
                .to_vec(),
        );
        assert_eq!(messages(&registers), ["argument `rs1` must be ra or t0"]);

        // different arguments are not merged
        let other = call("eq_int", vec![symbol("size"), Value::Integer(2)]);
        let mixed = call("or_bool", vec![width_is(4), other]);
        assert_eq!(
            messages(&mixed),
            ["argument `width` must be 4 or argument `size` must be 2"]
        );
    }

    #[test]
    fn test_comparisons_of_arguments() {
        let symbol = |name: &str| Value::Symbol(name.to_owned());
        let compare = |function: &str, variable: &str, n| {
            exprs(&call(function, vec![symbol(variable), Value::Integer(n)]))
        };

        assert_eq!(compare("lteq_int", "width", 8), ["width <= 8"]);
        assert_eq!(compare("<_u", "rnum", 11), ["rnum.val < 11"]);
        // system parameters are not arguments
        assert!(compare("lteq_int", "flen", 64).is_empty());
        assert!(compare("neq_int", "xlen", 32).is_empty());

        let bit = call(
            "eq_bits",
            vec![
                call("bitvector_access", vec![symbol("shamt"), Value::Integer(5)]),
                Value::BitVector(crate::model::BitVector {
                    val: 0,
                    bit_width: 1,
                }),
            ],
        );
        assert_eq!(exprs(&bit), ["((shamt.val >> 5) & 1) == 0"]);
        assert_eq!(messages(&bit), ["bit #5 of argument `shamt` has to be 0b0"]);
    }

    #[test]
    fn test_message_of_mode() {
        let xlen = |function: &str, bits| {
            call(
                function,
                vec![Value::Symbol("xlen".into()), Value::Integer(bits)],
            )
        };

        assert_eq!(
            messages(&xlen("eq_int", 64)),
            ["requires 64-bit mode (the context is 32-bit)"]
        );
        assert_eq!(
            messages(&xlen("gteq_int", 64)),
            ["requires 64-bit mode (the context is 32-bit)"]
        );
        assert_eq!(
            messages(&call("in32BitMode", vec![])),
            ["requires 32-bit mode (the context is 64-bit)"]
        );
    }

    #[test]
    fn test_message_of_forbidden_values() {
        let symbol = |name: &str| Value::Symbol(name.to_owned());
        let zero = Value::BitVector(crate::model::BitVector {
            val: 0,
            bit_width: 6,
        });
        let five = Value::BitVector(crate::model::BitVector {
            val: 5,
            bit_width: 6,
        });

        let cond = |function: &str, value| call(function, vec![symbol("x"), value]);

        assert_eq!(
            messages(&cond("neq_bits", zero)),
            ["argument `x` must not be zero"]
        );
        assert_eq!(
            messages(&cond("neq_bits", call("zeros", vec![Value::Integer(6)]))),
            ["argument `x` must not be zero"]
        );
        assert_eq!(
            messages(&cond("neq_bits", five)),
            ["argument `x` must not be 0b000101"]
        );
        assert_eq!(
            messages(&cond("neq_anything", symbol("zreg"))),
            ["argument `x` must not be x0"]
        );
        assert_eq!(
            messages(&cond("neq_anything", symbol("sp"))),
            ["argument `x` must not be sp"]
        );
    }

    #[test]
    fn test_runtime_dependent_conditions() {
        let symbol = |name: &str| Value::Symbol(name.to_owned());

        // directly, as an argument and under a cast
        assert!(depends_on_runtime_state(&unknown()));
        let limit = call("lteq_int", vec![unknown(), Value::Integer(32)]);
        assert!(depends_on_runtime_state(&limit));
        let cast = Value::Cast(Box::new(limit), crate::model::Type::Boolean);
        assert!(depends_on_runtime_state(&cast));

        let helper = call(
            "zvk_check_encdec",
            vec![Value::Integer(128), Value::Integer(4)],
        );
        assert!(depends_on_runtime_state(&helper));

        // a function of arguments only
        let pure = call(
            "valid_load_encdec",
            vec![symbol("width"), symbol("is_unsigned")],
        );
        assert!(!depends_on_runtime_state(&pure));
        assert!(!depends_on_runtime_state(&symbol("get_sew")));
    }

    #[test]
    fn test_messages_of_nested_conditions_have_parentheses() {
        let width_is = |n| {
            call(
                "eq_int",
                vec![Value::Symbol("width".to_owned()), Value::Integer(n)],
            )
        };
        let cond = call(
            "or_bool",
            vec![
                call("and_bool", vec![width_is(2), ext("A")]),
                call("and_bool", vec![width_is(4), ext("B")]),
            ],
        );

        assert_eq!(
            messages(&cond),
            [
                "(argument `width` must be 2 and required extension A) or (argument `width` must be 4 and required extension B)"
            ]
        );
    }

    #[test]
    fn test_hart_supports_is_checked() {
        let cond = call("hartSupports", vec![Value::Symbol("Ext_V".to_owned())]);

        assert_eq!(
            exprs(&cond),
            ["is_extension_supported(ctx, Extension::Ext_V)"]
        );
        assert_eq!(messages(&cond), ["required extension V"]);
    }

    fn exprs_with(code: &str, cond: &Value) -> Vec<String> {
        let sail = Sail::new(code.to_owned()).unwrap();

        translate_condition(cond, &sail)
            .unwrap()
            .into_iter()
            .map(|c| rust::condition(&c.expr))
            .collect()
    }

    fn symbol(name: &str) -> Value {
        Value::Symbol(name.to_owned())
    }

    #[test]
    fn test_function_is_inlined() {
        let code = "function valid (width : word_width, is_unsigned : bool) = \
                    or_bool(lt_int(width, xlen_bytes), and_bool(not(is_unsigned), lteq_int(width, xlen_bytes)))";

        // the parameters are replaced with the arguments
        let cond = call("valid", vec![symbol("size"), symbol("flag")]);

        assert_eq!(
            exprs_with(code, &cond),
            ["(size < ctx.xlen_bytes()) || ((!flag) && (size <= ctx.xlen_bytes()))"]
        );
    }

    #[test]
    fn test_inlined_conjuncts_are_separate_checks() {
        let code = "function both x = and_bool(eq_int(x, 1), eq_anything(rd, zreg))";
        let cond = call("both", vec![symbol("rs")]);

        assert_eq!(exprs_with(code, &cond), ["rs == 1", "rd == zreg"]);
    }

    #[test]
    fn test_match_and_if() {
        let code = "function width_valid width : word_width = match width { \
                      4 => true, 8 => gteq_int(xlen, 64), _ => false }\n\
                    function pick c = if c then currentlyEnabled(Ext_A) else currentlyEnabled(Ext_B)";

        let cond = call("width_valid", vec![symbol("w")]);
        assert_eq!(
            exprs_with(code, &cond),
            ["(w == 4) || ((w == 8) && (ctx.is_64bit()))"]
        );

        let cond = call("pick", vec![symbol("flag")]);
        assert_eq!(
            exprs_with(code, &cond),
            [
                "((flag) && (is_extension_enabled(ctx, Extension::Ext_A))) || ((!flag) && (is_extension_enabled(ctx, Extension::Ext_B)))"
            ]
        );
    }

    #[test]
    fn test_match_on_enumeration() {
        let code = "enum mode = { M_A, M_B }\n\
                    function allowed (m : mode) = match m { M_A => currentlyEnabled(Ext_A), _ => true }";
        let cond = call("allowed", vec![symbol("mode")]);

        assert_eq!(
            exprs_with(code, &cond),
            [
                "((mode == mode::M_A) && (is_extension_enabled(ctx, Extension::Ext_A))) || (!(mode == mode::M_A))"
            ]
        );
    }

    #[test]
    fn test_unknown_part_under_negation() {
        // `not(A and unknown)` is true when `unknown` is false, so it can't
        // require `not A`
        let both = call("and_bool", vec![ext("A"), unknown()]);
        assert!(exprs(&call("not", vec![both])).is_empty());

        // but `not(not(A and unknown))` requires A
        let both = call("and_bool", vec![ext("A"), unknown()]);
        let twice = call("not", vec![call("not", vec![both])]);
        assert_eq!(
            exprs(&twice),
            ["!(!(is_extension_enabled(ctx, Extension::Ext_A)))"]
        );
    }

    #[test]
    fn test_bits_of_register_parameter() {
        let code = "function even (Regidx(r) : regidx) = eq_bits(bitvector_access(r, 0), 0b0)";
        let cond = call("even", vec![symbol("rd")]);

        assert_eq!(exprs_with(code, &cond), ["((rd.0 >> 0) & 1) == 0"]);
    }

    #[test]
    fn test_match_which_always_rejects() {
        // the setting isn't known, but each choice rejects
        let code = "function f x = match setting { \
                      A => reserved_behavior(\"message\"), B => false }";
        let cond = call("f", vec![symbol("x")]);

        assert_eq!(exprs_with(code, &cond), ["false"]);
    }

    #[test]
    fn test_multiple_of_xlen_bytes() {
        let limit = call(
            "lteq_int",
            vec![
                symbol("width"),
                call("mult_atom", vec![symbol("xlen_bytes"), Value::Integer(2)]),
            ],
        );

        assert_eq!(exprs(&limit), ["width <= 2 * ctx.xlen_bytes()"]);
    }

    #[test]
    fn test_functions_which_can_not_be_inlined_are_unknown() {
        // run-time state, a recursion, a function with patterns, a missing one
        let code = "function get_sew () = 8\n\
                    function again () = again()\n\
                    function with_pattern Fregidx(r) : fregidx = true";

        for name in ["get_sew", "again", "with_pattern", "missing"] {
            let cond = call(name, vec![]);

            assert!(exprs_with(code, &cond).is_empty(), "{name}");
        }
    }
}
