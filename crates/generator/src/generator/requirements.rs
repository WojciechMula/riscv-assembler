//! Describes in words what an instruction requires.

use crate::generator::classify::encoder_cases;
use crate::generator::classify::known_value;
use crate::ir;
use std::collections::BTreeMap;
use std::collections::BTreeSet;

pub struct Requirements {
    /// All of them have to be met
    pub texts: Vec<String>,
    /// The modes, 32 or 64, in which they can be met
    pub modes: Vec<u32>,
    /// The labels of the extensions they name
    pub extensions: BTreeSet<String>,
}

/// The requirements of a variant. They come from the same guards which the
/// assembler checks. The values which don't depend on the operands are
/// substituted, so only the choices of the user remain.
pub fn requirements(variant: &ir::Variant, encoder: &ir::Encoder) -> Requirements {
    // the guards of the parser refer to the constants of the variant
    let constants: Scope = variant
        .constants
        .iter()
        .map(|(name, value)| (name.as_str(), Binding::Value(value)))
        .collect();

    // the guards of the encoder refer to its parameters
    let params: Scope = encoder
        .params
        .iter()
        .zip(&variant.args)
        .filter_map(|((param, _), arg)| {
            let binding = match (known_value(variant, arg), arg) {
                (Some(value), _) => Binding::Value(value),
                (None, ir::Arg::Var(operand)) => Binding::Name(operand),
                _ => return None,
            };

            Some((param.as_str(), binding))
        })
        .collect();

    let mut result: Vec<Term> = variant
        .guards
        .iter()
        .map(|guard| specialize(&guard.expr, &constants))
        .collect();

    // the conditions common for all cases, then the alternatives of the rest
    let mut cases: Vec<Vec<Term>> = encoder_cases(variant, encoder)
        .into_iter()
        .map(|case| {
            case.into_iter()
                .map(|guard| specialize(&guard.expr, &params))
                .collect()
        })
        .collect();

    if cases.is_empty() {
        // no encoding exists for the values of the variant
        result.push(Term::False);
    } else if let Some((first, others)) = cases.split_first() {
        let common: Vec<Term> = first
            .iter()
            .filter(|term| others.iter().all(|case| case.contains(term)))
            .cloned()
            .collect();

        for case in &mut cases {
            case.retain(|term| !common.contains(term));
        }

        result.extend(common);
        result.push(any(cases.into_iter().map(all).collect()));
    }

    let term = all(result);
    let modes = [32, 64]
        .into_iter()
        .filter(|&xlen| term.possible(xlen))
        .collect();
    let mut extensions = BTreeSet::new();
    term.collect_extensions(&mut extensions);
    let texts = match term {
        Term::True => Vec::new(),
        Term::All(parts) => parts.iter().map(|part| part.text(false)).collect(),
        term => vec![term.text(false)],
    };

    Requirements {
        texts,
        modes,
        extensions,
    }
}

type Scope<'a> = BTreeMap<&'a str, Binding<'a>>;

#[derive(Clone, Copy)]
enum Binding<'a> {
    /// The value is known
    Value(&'a ir::Constant),
    /// It's the operand of this name
    Name(&'a str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Term {
    True,
    False,
    /// `RV32` or `RV64`
    Mode(u32),
    /// The label of an extension
    Extension(String),
    /// A condition on operands
    Atom(String),
    Not(Box<Term>),
    All(Vec<Term>),
    Any(Vec<Term>),
}

impl Term {
    /// Tells if some extensions and operands satisfy the term in the mode.
    fn possible(&self, xlen: u32) -> bool {
        match self {
            Term::True | Term::Extension(_) | Term::Atom(_) => true,
            Term::False => false,
            Term::Mode(bits) => *bits == xlen,
            Term::Not(inner) => !matches!(**inner, Term::Mode(bits) if bits == xlen),
            Term::All(parts) => parts.iter().all(|part| part.possible(xlen)),
            Term::Any(parts) => parts.iter().any(|part| part.possible(xlen)),
        }
    }

    fn collect_extensions(&self, result: &mut BTreeSet<String>) {
        match self {
            Term::Extension(label) => {
                result.insert(label.clone());
            }
            Term::Not(inner) => inner.collect_extensions(result),
            Term::All(parts) | Term::Any(parts) => {
                for part in parts {
                    part.collect_extensions(result);
                }
            }
            Term::True | Term::False | Term::Mode(_) | Term::Atom(_) => (),
        }
    }

    /// `nested` terms made of several parts are put in parentheses.
    fn text(&self, nested: bool) -> String {
        let join = |parts: &[Term], word: &str| {
            let text = parts
                .iter()
                .map(|part| part.text(true))
                .collect::<Vec<_>>()
                .join(word);

            if nested { format!("({text})") } else { text }
        };

        match self {
            Term::True => "nothing".to_owned(),
            Term::False => "never available".to_owned(),
            Term::Mode(bits) => format!("RV{bits}"),
            Term::Extension(label) => label.strip_prefix("Ext_").unwrap_or(label).to_owned(),
            Term::Atom(text) => text.clone(),
            Term::Not(inner) => format!("not {}", inner.text(true)),
            Term::All(parts) => join(parts, " and "),
            Term::Any(parts) => join(parts, " or "),
        }
    }
}

/// A conjunction without constants, nested conjunctions and repetitions.
fn all(parts: Vec<Term>) -> Term {
    let mut result = Vec::new();
    for part in parts {
        let items = match part {
            Term::True => continue,
            Term::False => return Term::False,
            Term::All(inner) => inner,
            other => vec![other],
        };
        for item in items {
            if !result.contains(&item) {
                result.push(item);
            }
        }
    }

    match result.len() {
        0 => Term::True,
        1 => result.remove(0),
        _ => Term::All(result),
    }
}

/// An alternative without constants, nested alternatives and repetitions.
fn any(parts: Vec<Term>) -> Term {
    let mut result = Vec::new();
    for part in parts {
        let items = match part {
            Term::False => continue,
            Term::True => return Term::True,
            Term::Any(inner) => inner,
            other => vec![other],
        };
        for item in items {
            if !result.contains(&item) {
                result.push(item);
            }
        }
    }

    match result.len() {
        0 => Term::False,
        1 => result.remove(0),
        _ => Term::Any(result),
    }
}

fn boolean(value: bool) -> Term {
    if value { Term::True } else { Term::False }
}

fn extension(label: &str) -> Term {
    Term::Extension(label.to_owned())
}

fn constant(value: &ir::Constant) -> String {
    match value {
        ir::Constant::Bits(bv) => bv.val.to_string(),
        ir::Constant::Bool(flag) => flag.to_string(),
        ir::Constant::Int(n) => n.to_string(),
        ir::Constant::Label { label, .. } => label.clone(),
        ir::Constant::Name(name) if name == "zreg" => "x0".to_owned(),
        ir::Constant::Name(name) => name.clone(),
        ir::Constant::Struct { typename, .. } => typename.clone(),
    }
}

fn number(value: &ir::Constant) -> Option<i64> {
    match value {
        ir::Constant::Bits(bv) => i64::try_from(bv.val).ok(),
        ir::Constant::Int(n) => Some(*n),
        _ => None,
    }
}

fn holds(op: ir::Op, lhs: i64, rhs: i64) -> bool {
    match op {
        ir::Op::Eq => lhs == rhs,
        ir::Op::Ne => lhs != rhs,
        ir::Op::Lt => lhs < rhs,
        ir::Op::Le => lhs <= rhs,
        ir::Op::Gt => lhs > rhs,
        ir::Op::Ge => lhs >= rhs,
    }
}

fn comparison(variable: &str, op: ir::Op, rhs: &ir::Rhs, scope: &Scope) -> Term {
    let name = match scope.get(variable) {
        Some(Binding::Value(value)) => {
            match (rhs, number(value)) {
                (ir::Rhs::Int(rhs), Some(lhs)) => return boolean(holds(op, lhs, *rhs)),
                (ir::Rhs::XlenBytes(factor), Some(lhs)) => {
                    let factor = i64::from(*factor);
                    return match (holds(op, lhs, 4 * factor), holds(op, lhs, 8 * factor)) {
                        (true, true) => Term::True,
                        (false, false) => Term::False,
                        (true, false) => Term::Mode(32),
                        (false, true) => Term::Mode(64),
                    };
                }
                (ir::Rhs::Constant(rhs), _) if matches!(op, ir::Op::Eq | ir::Op::Ne) => {
                    return boolean((*value == rhs) == (op == ir::Op::Eq));
                }
                _ => (),
            }
            variable
        }
        Some(Binding::Name(name)) => name,
        None => variable,
    };

    let op = match op {
        ir::Op::Eq => "=",
        ir::Op::Ne => "≠",
        ir::Op::Lt => "<",
        ir::Op::Le => "≤",
        ir::Op::Gt => ">",
        ir::Op::Ge => "≥",
    };
    let rhs = match rhs {
        ir::Rhs::Constant(value) => constant(value),
        ir::Rhs::Int(n) => n.to_string(),
        ir::Rhs::XlenBytes(1) => "XLEN/8".to_owned(),
        ir::Rhs::XlenBytes(factor) => format!("{factor}*XLEN/8"),
    };

    Term::Atom(format!("{name} {op} {rhs}"))
}

fn specialize(expr: &ir::Expr, scope: &Scope) -> Term {
    let name = |variable: &str| match scope.get(variable) {
        Some(Binding::Name(name)) => (*name).to_owned(),
        _ => variable.to_owned(),
    };
    let parts = |parts: &[ir::Expr]| parts.iter().map(|p| specialize(p, scope)).collect();

    match expr {
        ir::Expr::AnyEnabled(labels) => any(labels.iter().map(|l| extension(l)).collect()),
        ir::Expr::Supported(label) => extension(label),
        ir::Expr::Mode(bits) => Term::Mode(*bits),
        ir::Expr::Compare {
            variable, op, rhs, ..
        } => comparison(variable, *op, rhs, scope),
        ir::Expr::BitTest {
            variable,
            bit,
            value,
            ..
        } => match scope.get(variable.as_str()) {
            Some(Binding::Value(known)) if number(known).is_some() => {
                boolean(number(known).is_some_and(|n| (n >> bit) & 1 == i64::from(*value != 0)))
            }
            _ => Term::Atom(format!("{}[{bit}] = {value}", name(variable))),
        },
        ir::Expr::Flag(variable) => match scope.get(variable.as_str()) {
            Some(Binding::Value(ir::Constant::Bool(flag))) => boolean(*flag),
            _ => Term::Atom(name(variable)),
        },
        ir::Expr::Never => Term::False,
        ir::Expr::Not(inner) => match specialize(inner, scope) {
            Term::True => Term::False,
            Term::False => Term::True,
            Term::Not(inner) => *inner,
            term => Term::Not(Box::new(term)),
        },
        ir::Expr::All(inner) => all(parts(inner)),
        ir::Expr::Any(inner) => any(parts(inner)),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn guard(expr: ir::Expr) -> ir::Guard {
        ir::Guard {
            expr,
            message: String::new(),
        }
    }

    fn enabled(labels: &[&str]) -> ir::Expr {
        ir::Expr::AnyEnabled(labels.iter().map(|&s| s.to_owned()).collect())
    }

    fn compare(variable: &str, op: ir::Op, rhs: ir::Rhs) -> ir::Expr {
        ir::Expr::Compare {
            variable: variable.to_owned(),
            unsigned: false,
            op,
            rhs,
        }
    }

    fn describe(constants: Vec<(String, ir::Constant)>, body: ir::Body) -> Vec<String> {
        analyse(constants, body).texts
    }

    fn analyse(constants: Vec<(String, ir::Constant)>, body: ir::Body) -> Requirements {
        let encoder = ir::Encoder {
            name: "encode".to_owned(),
            params: vec![("width".to_owned(), ir::Ty::Int)],
            splits: Vec::new(),
            body,
        };
        let variant = ir::Variant {
            constructor: "C".to_owned(),
            constants,
            steps: Vec::new(),
            guards: Vec::new(),
            encoder: "encode".to_owned(),
            args: vec![ir::Arg::Var("size".to_owned())],
            requirements: Vec::new(),
            modes: Vec::new(),
        };

        requirements(&variant, &encoder)
    }

    fn single(exprs: Vec<ir::Expr>) -> ir::Body {
        ir::Body::Single {
            guards: exprs.into_iter().map(guard).collect(),
            word: Vec::new(),
        }
    }

    #[test]
    fn test_all_requirements_are_listed() {
        let body = single(vec![
            enabled(&["Ext_Zkne", "Ext_Zknd"]),
            ir::Expr::Mode(64),
            compare("width", ir::Op::Lt, ir::Rhs::Int(11)),
        ]);

        assert_eq!(
            describe(Vec::new(), body),
            ["Zkne or Zknd", "RV64", "size < 11"]
        );
    }

    #[test]
    fn test_constants_are_substituted() {
        let body = || single(vec![compare("width", ir::Op::Le, ir::Rhs::XlenBytes(1))]);
        let size = |n| vec![("size".to_owned(), ir::Constant::Int(n))];

        assert_eq!(describe(size(8), body()), ["RV64"]);
        assert_eq!(describe(size(4), body()), Vec::<String>::new());
        assert_eq!(describe(size(16), body()), ["never available"]);
    }

    #[test]
    fn test_modes() {
        let modes = |exprs| analyse(Vec::new(), single(exprs)).modes;
        let low = compare("width", ir::Op::Lt, ir::Rhs::Int(32));

        assert_eq!(modes(vec![]), [32, 64]);
        assert_eq!(modes(vec![ir::Expr::Mode(64)]), [64]);
        assert_eq!(
            modes(vec![ir::Expr::Not(Box::new(ir::Expr::Mode(64)))]),
            [32]
        );
        // some operands work in the 32-bit mode
        assert_eq!(
            modes(vec![ir::Expr::Any(vec![ir::Expr::Mode(64), low])]),
            [32, 64]
        );
        assert_eq!(modes(vec![ir::Expr::Never]), Vec::<u32>::new());
    }

    #[test]
    fn test_no_encoding_case() {
        let body = ir::Body::Switch {
            selectors: Vec::new(),
            cases: Vec::new(),
            ladder: false,
            fallback: true,
        };

        assert_eq!(describe(Vec::new(), body), ["never available"]);
    }

    #[test]
    fn test_common_conditions_of_cases() {
        let case = |mode| ir::ConditionalCase {
            when: guard(ir::Expr::Mode(mode)),
            guards: vec![guard(enabled(&["Ext_Zbb"]))],
            word: Vec::new(),
        };
        let body = ir::Body::FirstMet {
            cases: vec![case(32), case(64)],
            message: String::new(),
        };

        assert_eq!(describe(Vec::new(), body), ["Zbb", "RV32 or RV64"]);
    }
}
