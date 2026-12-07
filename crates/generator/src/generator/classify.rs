//! Finds the extension an instruction belongs to.

use crate::ir;
use std::collections::BTreeMap;
use std::collections::BTreeSet;

/// The extension of a mnemonic, if the conditions of all its variants name
/// exactly one. An instruction available in any of several extensions, requiring
/// several of them or none, is not assigned.
pub fn extension(
    variants: &[ir::Variant],
    encoders: &BTreeMap<&str, &ir::Encoder>,
) -> Option<String> {
    let mut found = BTreeSet::new();
    for variant in variants {
        let cases = encoder_cases(variant, encoders[variant.encoder.as_str()]);

        for guard in variant.guards.iter().chain(cases.into_iter().flatten()) {
            names(&guard.expr, &mut found);
        }
    }

    if found.len() == 1 {
        found.pop_first().map(str::to_owned)
    } else {
        None
    }
}

/// The cases of the encoder which the variant can reach, each given by the
/// guards which have to be met. At least one of the cases has to apply.
pub fn encoder_cases<'a>(
    variant: &ir::Variant,
    encoder: &'a ir::Encoder,
) -> Vec<Vec<&'a ir::Guard>> {
    match &encoder.body {
        ir::Body::Single { guards, .. } | ir::Body::Verbatim { guards, .. } => {
            vec![guards.iter().collect()]
        }
        ir::Body::Switch {
            selectors, cases, ..
        } => {
            // the values of selectors which don't depend on the operands
            let known: Vec<Option<&ir::Constant>> = selectors
                .iter()
                .map(|selector| {
                    let index = encoder
                        .params
                        .iter()
                        .position(|(name, _)| *name == selector.param)?;

                    known_value(variant, variant.args.get(index)?)
                })
                .collect();

            cases
                .iter()
                .filter(|case| {
                    case.patterns.iter().zip(&known).all(|pair| match pair {
                        (Some(pattern), Some(value)) => pattern == *value,
                        _ => true,
                    })
                })
                .map(|case| case.guards.iter().collect())
                .collect()
        }
        ir::Body::FirstMet { cases, .. } => cases
            .iter()
            .map(|case| std::iter::once(&case.when).chain(&case.guards).collect())
            .collect(),
    }
}

/// The value of an argument which doesn't depend on the operands.
pub fn known_value<'a>(variant: &'a ir::Variant, arg: &'a ir::Arg) -> Option<&'a ir::Constant> {
    match arg {
        ir::Arg::Constant(value) => Some(value),
        ir::Arg::Var(var) => variant
            .constants
            .iter()
            .find(|(name, _)| name == var)
            .map(|(_, value)| value),
        _ => None,
    }
}

/// Collects the extensions named by the expression.
fn names<'a>(expr: &'a ir::Expr, result: &mut BTreeSet<&'a str>) {
    match expr {
        ir::Expr::AnyEnabled(labels) => result.extend(labels.iter().map(String::as_str)),
        ir::Expr::Supported(label) => {
            result.insert(label);
        }
        ir::Expr::Not(inner) => names(inner, result),
        ir::Expr::All(parts) | ir::Expr::Any(parts) => {
            for part in parts {
                names(part, result);
            }
        }
        ir::Expr::Mode(_)
        | ir::Expr::Compare { .. }
        | ir::Expr::BitTest { .. }
        | ir::Expr::Flag(_)
        | ir::Expr::Never => (),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn guard(labels: &[&str]) -> ir::Guard {
        ir::Guard {
            expr: ir::Expr::AnyEnabled(labels.iter().map(|&s| s.to_owned()).collect()),
            message: String::new(),
        }
    }

    fn label(label: &str) -> ir::Constant {
        ir::Constant::Label {
            typename: "op".to_owned(),
            label: label.to_owned(),
        }
    }

    fn variant(op: &str, guards: Vec<ir::Guard>) -> ir::Variant {
        ir::Variant {
            constructor: "C".to_owned(),
            constants: vec![("op".to_owned(), label(op))],
            steps: Vec::new(),
            guards,
            encoder: "encode".to_owned(),
            args: vec![ir::Arg::Var("op".to_owned())],
            requirements: Vec::new(),
            modes: Vec::new(),
        }
    }

    fn extension_of(variants: &[ir::Variant]) -> Option<String> {
        let case = |op: &str, labels: &[&str]| ir::Case {
            patterns: vec![Some(label(op))],
            guards: vec![guard(labels)],
            word: Vec::new(),
        };
        let encoder = ir::Encoder {
            name: "encode".to_owned(),
            params: vec![("op".to_owned(), ir::Ty::Named("op".to_owned()))],
            splits: Vec::new(),
            body: ir::Body::Switch {
                selectors: vec![ir::Selector {
                    param: "op".to_owned(),
                    unsigned: false,
                }],
                cases: vec![case("ONE", &["Ext_A"]), case("TWO", &["Ext_A", "Ext_B"])],
                ladder: false,
                fallback: false,
            },
        };

        extension(variants, &BTreeMap::from([("encode", &encoder)]))
    }

    #[test]
    fn test_only_reachable_cases_count() {
        assert_eq!(
            extension_of(&[variant("ONE", vec![])]),
            Some("Ext_A".to_owned())
        );
    }

    #[test]
    fn test_alternative_extensions_are_not_assigned() {
        assert_eq!(extension_of(&[variant("TWO", vec![])]), None);
    }

    #[test]
    fn test_several_requirements_are_not_assigned() {
        let variants = [variant("ONE", vec![guard(&["Ext_C"])])];

        assert_eq!(extension_of(&variants), None);
    }
}
