use crate::generator::rust;
use crate::model::FunctionInvocation;
use crate::model::Value;
use crate::model::rewrite;
use log::debug;

pub struct Condition {
    /// A rust code fragment using `Context` fields/methods
    pub rust_expr: String,

    /// An error message when the condition is not met
    pub error_msg: String,

    /// Whether `rust_expr` refers to `ctx`
    pub uses_context: bool,

    /// Names of extensions, if the condition is that at least one of them is
    /// enabled
    any_of_extensions: Option<Vec<String>>,

    /// An argument and values, if the condition is that the argument is equal
    /// to one of them
    any_of_values: Option<(String, Vec<String>)>,
}

/// The condition that at least one of the extensions is enabled.
fn any_of_extensions(labels: &[&str]) -> Condition {
    let names: Vec<String> = labels
        .iter()
        .map(|label| label.strip_prefix("Ext_").unwrap_or(label).to_owned())
        .collect();
    let rust_expr = labels
        .iter()
        .map(|label| format!("is_extension_enabled(ctx, Extension::{label})"))
        .collect::<Vec<_>>()
        .join(" || ");

    Condition {
        rust_expr,
        error_msg: extensions_message(&names),
        uses_context: true,
        any_of_extensions: Some(names),
        any_of_values: None,
    }
}

/// The condition that the context is in the 32-bit or 64-bit mode.
fn mode_condition(bits: u32) -> Condition {
    let (check, other) = match bits {
        32 => ("is_32bit", 64),
        _ => ("is_64bit", 32),
    };

    Condition {
        rust_expr: format!("ctx.{check}()"),
        error_msg: format!("requires {bits}-bit mode (the context is {other}-bit)"),
        uses_context: true,
        any_of_extensions: None,
        any_of_values: None,
    }
}

/// The condition that the argument is equal to the value.
fn equality(variable: &str, value: &str) -> Condition {
    Condition {
        rust_expr: format!("{variable} == {value}"),
        error_msg: format!("argument `{variable}` must be {value}"),
        uses_context: false,
        any_of_extensions: None,
        any_of_values: Some((variable.to_owned(), vec![value.to_owned()])),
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

/// Tells if the value uses a function which depends on the state of a hart.
fn depends_on_runtime_state(value: &Value) -> bool {
    match value {
        Value::FunctionInvocation(FunctionInvocation { name, args }) => {
            RUNTIME_DEPENDENT_FUNCTIONS.contains(&name.as_str())
                || args.iter().any(depends_on_runtime_state)
        }
        Value::Cast(inner, _) => depends_on_runtime_state(inner),
        Value::If(cond, then, otherwise) => [cond, then, otherwise]
            .into_iter()
            .any(|value| depends_on_runtime_state(value)),
        Value::Tuple(values) => values.iter().any(depends_on_runtime_state),
        _ => false,
    }
}

/// Translates a Sail guard into conditions which all have to be met.
///
/// A part which can't be translated is "unknown" and treated as met, so the
/// assembler never rejects what Sail accepts:
/// - unknown operands of `and_bool` are dropped,
/// - an `or_bool` with an unknown operand is unknown as a whole,
/// - the negation of an unknown condition is unknown.
pub fn translate_condition(cond: &Value) -> Vec<Condition> {
    let mut result = Vec::new();
    collect_conjuncts(cond, &mut result);

    result
}

fn collect_conjuncts(cond: &Value, result: &mut Vec<Condition>) {
    let cond = strip_casts(cond);
    match cond.as_fn_call() {
        Ok(FunctionInvocation { name, args }) if name == "and_bool" => {
            for arg in args {
                collect_conjuncts(arg, result);
            }
        }
        _ => result.extend(translate(cond)),
    }
}

fn strip_casts(cond: &Value) -> &Value {
    match cond {
        Value::Cast(inner, _) => strip_casts(inner),
        _ => cond,
    }
}

fn translate(cond: &Value) -> Option<Condition> {
    let cond = strip_casts(cond);

    if let Ok(FunctionInvocation { name, args }) = cond.as_fn_call() {
        match (name.as_str(), args.len()) {
            ("and_bool", _) => {
                let parts: Vec<_> = args.iter().filter_map(translate).collect();

                return combine(parts, " && ", " and ");
            }
            ("or_bool", _) => {
                let parts: Vec<_> = args.iter().map(translate).collect::<Option<_>>()?;

                return Some(combine_alternatives(parts));
            }
            ("not", 1) => {
                let inner = translate(&args[0])?;

                return Some(Condition {
                    rust_expr: format!("!({})", inner.rust_expr),
                    error_msg: format!("not ({})", inner.error_msg),
                    uses_context: inner.uses_context,
                    any_of_extensions: None,
                    any_of_values: None,
                });
            }
            _ => (),
        }
    }

    let resolved = resolve_arch_condition(cond).or_else(|| resolve_runtime_cond(cond));
    if resolved.is_none() {
        if depends_on_runtime_state(cond) {
            debug!("run-time condition {cond:?} is ignored");
        } else {
            debug!("unknown condition {cond:?} is not checked");
        }
    }

    resolved
}

fn combine(mut parts: Vec<Condition>, operator: &str, word: &str) -> Option<Condition> {
    if parts.len() <= 1 {
        return parts.pop();
    }

    let join = |f: &dyn Fn(&Condition) -> String, sep: &str| {
        parts.iter().map(f).collect::<Vec<_>>().join(sep)
    };

    Some(Condition {
        rust_expr: join(&|c| format!("({})", c.rust_expr), operator),
        error_msg: join(&|c| c.error_msg.clone(), word),
        uses_context: parts.iter().any(|c| c.uses_context),
        any_of_extensions: None,
        any_of_values: None,
    })
}

/// Combines conditions of which at least one has to be met. When all of them
/// are about extensions, the result is one condition on all these extensions.
fn combine_alternatives(parts: Vec<Condition>) -> Condition {
    let extensions = merged_extensions(&parts);
    let values = merged_values(&parts);

    let mut result = combine(parts, " || ", " or ").expect("a condition has parts");
    if let Some(names) = extensions {
        result.error_msg = extensions_message(&names);
        result.any_of_extensions = Some(names);
    } else if let Some((variable, values)) = values {
        result.error_msg = format!("argument `{variable}` must be {}", values.join(" or "));
        result.any_of_values = Some((variable, values));
    }

    result
}

/// Names of extensions, when all the conditions are about extensions.
fn merged_extensions(parts: &[Condition]) -> Option<Vec<String>> {
    let mut names = Vec::<String>::new();
    for part in parts {
        for name in part.any_of_extensions.as_ref()? {
            if !names.contains(name) {
                names.push(name.clone());
            }
        }
    }

    Some(names)
}

/// The argument and its values, when all the conditions are about one argument.
fn merged_values(parts: &[Condition]) -> Option<(String, Vec<String>)> {
    let (variable, _) = parts.first()?.any_of_values.as_ref()?;

    let mut values = Vec::<String>::new();
    for part in parts {
        let (other, part_values) = part.any_of_values.as_ref()?;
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
        ("lteq_int", 2) => {
            if let (Value::Symbol(variable), true) = (&args[0], is_symbol(&args[1], "xlen_bytes")) {
                return Some(Condition {
                    rust_expr: format!("{variable} <= ctx.xlen_bytes()"),
                    error_msg: format!("argument `{variable}` must not exceed XLEN/8 bytes"),
                    uses_context: true,
                    any_of_extensions: None,
                    any_of_values: None,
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

/// Registers which are defined in `sail_types.rs`
const REGISTER_CONSTANTS: [&str; 5] = ["zreg", "sp", "ra", "t0", "x1"];

/// Names which are not arguments of an instruction
const SYSTEM_PARAMETERS: [&str; 5] = ["xlen", "flen", "vlen", "elen", "xlen_bytes"];

pub fn resolve_runtime_cond(cond: &Value) -> Option<Condition> {
    let FunctionInvocation { name, args } = cond.as_fn_call().ok()?;

    fn value(rust_expr: String, error_msg: String) -> Option<Condition> {
        Some(Condition {
            rust_expr,
            error_msg,
            uses_context: false,
            any_of_extensions: None,
            any_of_values: None,
        })
    }

    match (name.as_str(), args.len()) {
        ("neq_bits", 2) => {
            if let Value::Symbol(variable) = &args[0] {
                if let Value::BitVector(bv) = &args[1] {
                    let forbidden = if bv.val == 0 {
                        "zero".to_owned()
                    } else {
                        rust::bitvector_value(bv)
                    };

                    return value(
                        format!("{variable} != {}", rust::constructor(&args[1])),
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

                    return Some(equality(variable, name));
                }
            }
        }
        ("eq_int" | "neq_int" | "lteq_int" | "gteq_int" | "lt_int" | "gt_int", 2) => {
            if let (Value::Symbol(variable), Value::Integer(n)) = (&args[0], &args[1]) {
                // system parameters, e.g. `xlen`, are not arguments
                if !SYSTEM_PARAMETERS.contains(&variable.as_str()) {
                    if name == "eq_int" {
                        return Some(equality(variable, &n.to_string()));
                    }

                    let (operator, text) = match name.as_str() {
                        "neq_int" => ("!=", "must not be"),
                        "lteq_int" => ("<=", "must be at most"),
                        "gteq_int" => (">=", "must be at least"),
                        "lt_int" => ("<", "must be less than"),
                        _ => (">", "must be greater than"),
                    };

                    return value(
                        format!("{variable} {operator} {n}"),
                        format!("argument `{variable}` {text} {n}"),
                    );
                }
            }
        }
        ("<_u", 2) => {
            if let (Value::Symbol(variable), Value::Integer(n)) = (&args[0], &args[1]) {
                return value(
                    format!("{variable}.val < {n}"),
                    format!("argument `{variable}` must be less than {n}"),
                );
            }
        }
        ("eq_bits", 2) => {
            if let (Value::FunctionInvocation(access), Value::BitVector(bv)) = (&args[0], &args[1])
            {
                if let ("bitvector_access", [Value::Symbol(variable), Value::Integer(bit)]) =
                    (access.name.as_str(), access.args.as_slice())
                {
                    return value(
                        format!("(({variable}.val >> {bit}) & 1) == {}", bv.val),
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
                        format!("{variable} != {constant}"),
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
        translate_condition(cond)
            .into_iter()
            .map(|c| c.rust_expr)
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

        let flags: Vec<_> = translate_condition(&both)
            .iter()
            .map(|c| c.uses_context)
            .collect();
        assert_eq!(flags, [false, true]);
    }

    fn messages(cond: &Value) -> Vec<String> {
        translate_condition(cond)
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
}
