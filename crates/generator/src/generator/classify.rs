//! Finds the extension an instruction belongs to.

use crate::generator::requirements::Requirements;
use crate::ir;
use std::collections::BTreeSet;

/// The extension of a mnemonic, if the requirements of all its variants name
/// exactly one. An instruction available in any of several extensions, requiring
/// several of them or none, is not assigned.
pub fn extension(requirements: &[Requirements]) -> Option<String> {
    let mut found: BTreeSet<&String> = requirements.iter().flat_map(|r| &r.extensions).collect();

    if found.len() == 1 {
        found.pop_first().cloned()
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

#[cfg(test)]
mod test {
    use super::*;
    use crate::generator::requirements::requirements;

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

        let found: Vec<_> = variants
            .iter()
            .map(|variant| requirements(variant, &encoder))
            .collect();

        extension(&found)
    }

    #[test]
    fn test_only_reachable_cases_count() {
        assert_eq!(
            extension_of(&[variant("ONE", vec![])]),
            Some("Ext_A".to_owned())
        );
    }

    #[test]
    fn test_branches_excluded_by_constants_do_not_count() {
        let is_one = ir::Expr::Compare {
            variable: "op".to_owned(),
            unsigned: false,
            op: ir::Op::Eq,
            rhs: ir::Rhs::Constant(label("ONE")),
        };
        // (op == ONE and A) or (op != ONE and C)
        let choice = ir::Guard {
            expr: ir::Expr::Any(vec![
                ir::Expr::All(vec![is_one.clone(), guard(&["Ext_A"]).expr]),
                ir::Expr::All(vec![
                    ir::Expr::Not(Box::new(is_one)),
                    guard(&["Ext_C"]).expr,
                ]),
            ]),
            message: String::new(),
        };

        assert_eq!(
            extension_of(&[variant("ONE", vec![choice])]),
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
