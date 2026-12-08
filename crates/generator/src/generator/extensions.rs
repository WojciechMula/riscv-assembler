use crate::err;
use crate::generator::collect_string_mappings;
use crate::model::FunctionInvocation;
use crate::model::Value;
use crate::sail::Sail;
use std::collections::BTreeSet;
use std::collections::HashMap;

macro_rules! w {
    ($f:expr, $($args:expr),*) => {
        $f.push_str(format!($($args),*).as_str());
        $f.push('\n')
    };
    ($target:expr) => {
        $f.push('\n')
    };
}

const ENUM_NAME: &str = "extension";
const ENABLED_FUNCTION: &str = "currentlyEnabled";
const SUPPORTED_FUNCTION: &str = "hartSupports";

type EnumerationLabel = String;

/// The condition for an extension to be enabled, expressed with other
/// extensions. A part of the Sail condition which doesn't concern extensions,
/// e.g. a bit of `misa` or the state of `mstatus`, can't be known to
/// the assembler and it is left out, see `Rule::from_value`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
enum Rule {
    Const(bool),
    /// `hartSupports(ext)`: the bit of the extension in `Context`, provided that
    /// the rule for the extension to be supported is met
    Supported(String),
    /// `xlen == bits`
    Xlen(i64),
    /// `currentlyEnabled(ext)`
    Enabled(String),
    And(Vec<Rule>),
    Or(Vec<Rule>),
    Not(Box<Rule>),
}

#[derive(Default, serde::Serialize)]
pub struct Extensions {
    extensions: Vec<(EnumerationLabel, String)>,
    /// `currentlyEnabled`; `None` when nothing is known about the condition
    rules: Vec<Option<Rule>>,
    /// Requirements for a bit of an extension to count, from `hartSupports`
    support_rules: Vec<Option<Rule>>,
}

impl Rule {
    /// Returns `None` for an unknown condition, which is treated as met:
    /// - unknown operands of `and_bool` are dropped,
    /// - an `or_bool` with an unknown operand is unknown as a whole,
    /// - the negation of an unknown condition is unknown.
    fn from_value(value: &Value) -> Option<Self> {
        Self::parse(value, true)
    }

    /// A literal `true` or `false` in `hartSupports` describes the hart which
    /// the dump was made for, it isn't a requirement, so such literals are
    /// unknown if `literals` is false.
    fn parse(value: &Value, literals: bool) -> Option<Self> {
        match value {
            Value::Boolean(b) => literals.then_some(Rule::Const(*b)),
            Value::Cast(inner, _) => Self::parse(inner, literals),
            Value::FunctionInvocation(FunctionInvocation { name, args }) => {
                match (name.as_str(), args.as_slice()) {
                    ("hartSupports", [Value::Symbol(ext)]) => Some(Rule::Supported(ext.clone())),
                    ("currentlyEnabled", [Value::Symbol(ext)]) => Some(Rule::Enabled(ext.clone())),
                    ("and_bool", _) => {
                        Self::and(args.iter().filter_map(|arg| Self::parse(arg, literals)))
                    }
                    ("or_bool", _) => Self::or(args.iter().map(|arg| Self::parse(arg, literals))),
                    ("not", [arg]) => Some(Self::parse(arg, literals)?.negate()),
                    ("eq_int", [Value::Symbol(xlen), Value::Integer(bits)]) if xlen == "xlen" => {
                        Some(Rule::Xlen(*bits))
                    }
                    ("neq_int", [Value::Symbol(xlen), Value::Integer(bits)]) if xlen == "xlen" => {
                        Some(Rule::Xlen(*bits).negate())
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn and(parts: impl Iterator<Item = Rule>) -> Option<Rule> {
        let mut parts: Vec<_> = parts.collect();
        if parts.is_empty() {
            return None;
        }

        if parts.contains(&Rule::Const(false)) {
            return Some(Rule::Const(false));
        }

        parts.retain(|part| *part != Rule::Const(true));
        match parts.len() {
            0 => Some(Rule::Const(true)),
            1 => parts.pop(),
            _ => Some(Rule::And(parts)),
        }
    }

    fn or(parts: impl Iterator<Item = Option<Rule>>) -> Option<Rule> {
        let mut parts = parts.collect::<Option<Vec<_>>>()?;

        if parts.contains(&Rule::Const(true)) {
            return Some(Rule::Const(true));
        }

        parts.retain(|part| *part != Rule::Const(false));
        match parts.len() {
            0 => Some(Rule::Const(false)),
            1 => parts.pop(),
            _ => Some(Rule::Or(parts)),
        }
    }

    fn negate(self) -> Rule {
        match self {
            Rule::Const(b) => Rule::Const(!b),
            Rule::Not(inner) => *inner,
            other => Rule::Not(Box::new(other)),
        }
    }

    /// Describes the rule for a person, e.g. `Ext_Zca and (Ext_C or not 64-bit mode)`.
    /// A chain of the same operator, such as `a and (b and c)`, is written `a and b and c`.
    fn describe(&self) -> String {
        match self {
            Rule::Const(b) => b.to_string(),
            Rule::Supported(ext) | Rule::Enabled(ext) => ext.clone(),
            Rule::Xlen(bits) => format!("{bits}-bit mode"),
            Rule::And(_) => self.describe_chain(" and ", |rule| matches!(rule, Rule::And(_))),
            Rule::Or(_) => self.describe_chain(" or ", |rule| matches!(rule, Rule::Or(_))),
            Rule::Not(inner) => match **inner {
                Rule::And(_) | Rule::Or(_) => format!("not ({})", inner.describe()),
                _ => format!("not {}", inner.describe()),
            },
        }
    }

    fn describe_chain(&self, word: &str, same_kind: fn(&Rule) -> bool) -> String {
        let mut operands = Vec::new();
        self.collect_chain(same_kind, &mut operands);

        let operands: Vec<_> = operands
            .into_iter()
            .map(|operand| match operand {
                Rule::And(_) | Rule::Or(_) => format!("({})", operand.describe()),
                _ => operand.describe(),
            })
            .collect();

        operands.join(word)
    }

    /// Gathers the operands of this rule and of all its operands of the same kind.
    fn collect_chain<'a>(&'a self, same_kind: fn(&Rule) -> bool, result: &mut Vec<&'a Rule>) {
        match self {
            Rule::And(parts) | Rule::Or(parts) => {
                for part in parts {
                    if same_kind(part) {
                        part.collect_chain(same_kind, result);
                    } else {
                        result.push(part);
                    }
                }
            }
            _ => result.push(self),
        }
    }

    fn rust(&self) -> String {
        let join = |parts: &[Rule], operator: &str| {
            let parts: Vec<_> = parts
                .iter()
                .map(|part| format!("({})", part.rust()))
                .collect();

            parts.join(operator)
        };

        match self {
            Rule::Const(b) => b.to_string(),
            Rule::Supported(ext) => format!("is_extension_supported(ctx, Extension::{ext})"),
            Rule::Xlen(32) => "ctx.is_32bit()".to_owned(),
            Rule::Xlen(64) => "ctx.is_64bit()".to_owned(),
            Rule::Xlen(_) => "false".to_owned(),
            Rule::Enabled(ext) => format!("is_extension_enabled(ctx, Extension::{ext})"),
            Rule::And(parts) => join(parts, " && "),
            Rule::Or(parts) => join(parts, " || "),
            Rule::Not(inner) => format!("!({})", inner.rust()),
        }
    }
}

/// Adds to `set` the extensions which have to be there to meet the rule. A
/// choice between several extensions is not made.
fn satisfy(rule: &Rule, set: &BTreeSet<String>, xlen: u32, added: &mut Vec<String>) {
    match rule {
        Rule::Supported(ext) | Rule::Enabled(ext) => added.push(ext.clone()),
        Rule::And(parts) => {
            for part in parts {
                satisfy(part, set, xlen, added);
            }
        }
        Rule::Or(parts) if !holds(rule, set, xlen) => {
            let mut possible = parts
                .iter()
                .filter(|part| !matches!(part, Rule::Const(_) | Rule::Xlen(_) | Rule::Not(_)));

            if let (Some(part), None) = (possible.next(), possible.next()) {
                satisfy(part, set, xlen, added);
            }
        }
        _ => (),
    }
}

fn holds(rule: &Rule, set: &BTreeSet<String>, xlen: u32) -> bool {
    match rule {
        Rule::Const(b) => *b,
        Rule::Supported(ext) | Rule::Enabled(ext) => set.contains(ext),
        Rule::Xlen(bits) => *bits == i64::from(xlen),
        Rule::And(parts) => parts.iter().all(|part| holds(part, set, xlen)),
        Rule::Or(parts) => parts.iter().any(|part| holds(part, set, xlen)),
        Rule::Not(inner) => !holds(inner, set, xlen),
    }
}

impl Extensions {
    pub fn labels(&self) -> impl Iterator<Item = &str> {
        self.extensions.iter().map(|(label, _)| label.as_str())
    }

    pub fn contains(&self, label: &str) -> bool {
        self.extensions.iter().any(|(l, _)| l == label)
    }

    /// The set extended with all extensions required by its members, e.g. `V`
    /// requires `Zve64d`, which requires further ones.
    pub fn with_required(&self, mut set: BTreeSet<String>, xlen: u32) -> BTreeSet<String> {
        loop {
            let mut added = Vec::new();
            for ((label, _), (rule, support_rule)) in self
                .extensions
                .iter()
                .zip(self.rules.iter().zip(&self.support_rules))
            {
                if set.contains(label) {
                    for rule in rule.iter().chain(support_rule) {
                        satisfy(rule, &set, xlen, &mut added);
                    }
                }
            }

            let size = set.len();
            set.extend(added);
            if set.len() == size {
                return set;
            }
        }
    }

    pub fn new(sail: &Sail) -> crate::Result<Self> {
        let enumeration = sail.get_enum(ENUM_NAME)?;
        let mut mappings = collect_string_mappings(sail, ENUM_NAME)?;

        let n = mappings.len();
        if n != 1 {
            return err!(
                "expected exactly one mapping {ENUM_NAME} <-> string, found {n} mapping(s)"
            );
        }

        let mapping = mappings.pop().unwrap();
        let mut tmp = HashMap::<String, String>::new();
        for pair in &mapping.pairs {
            let label = pair.value.as_symbol()?;
            let name = pair.text.as_string()?;

            tmp.insert(label.clone(), name.clone());
        }

        let mut rules: HashMap<_, _> = sail
            .get_function_clauses(ENABLED_FUNCTION)?
            .into_iter()
            .collect();
        let mut support_rules: HashMap<_, _> = sail
            .get_function_clauses(SUPPORTED_FUNCTION)?
            .into_iter()
            .collect();

        let mut result = Self::default();
        for label in enumeration.labels {
            let Some(name) = tmp.remove(&label) else {
                return err!("no name for extension '{label}'");
            };
            let Some(rule) = rules.remove(&label) else {
                return err!("no {ENABLED_FUNCTION} clause for extension '{label}'");
            };

            let Some(support_rule) = support_rules.remove(&label) else {
                return err!("no {SUPPORTED_FUNCTION} clause for extension '{label}'");
            };

            result.extensions.push((label, name));
            result.rules.push(Rule::from_value(&rule));
            result.support_rules.push(Rule::parse(&support_rule, false));
        }

        Ok(result)
    }

    pub fn rust(&self) -> String {
        let mut f = String::new();

        let count = self.extensions.len();
        let words = count.div_ceil(64);

        w!(f, "#[derive(Debug, Clone, Copy, PartialEq, Eq)]");
        w!(f, "#[allow(non_camel_case_types)]");
        w!(f, "pub enum Extension {{");
        for (label, _) in &self.extensions {
            w!(f, "{label},");
        }
        w!(f, "}}");

        w!(f, "impl Extension {{");
        w!(f, "pub const ALL: [Extension; {count}] = [");
        for (label, _) in &self.extensions {
            w!(f, "Extension::{label},");
        }
        w!(f, "];");
        w!(
            f,
            "/// What the hart must support for the extension to count, e.g. `Ext_F` for `D`."
        );
        w!(f, "pub const fn requirements(self) -> &'static str {{");
        w!(f, "match self {{");
        for ((label, _), rule) in self.extensions.iter().zip(&self.support_rules) {
            let text = rule.as_ref().map_or(String::new(), Rule::describe);

            w!(f, "Extension::{label} => \"{text}\",");
        }
        w!(f, "}}");
        w!(f, "}}");
        w!(f, "}}");

        w!(
            f,
            "/// A bit vector, the bit of an extension says if the hart supports it"
        );
        w!(f, "#[derive(Default, Debug, Clone)]");
        w!(f, "pub struct Extensions {{");
        w!(f, "bits: [u64; {words}],");
        w!(f, "}}");

        w!(f, "impl Extensions {{");
        {
            w!(
                f,
                "pub fn new(extensions: &[&String]) -> crate::Result<Self> {{"
            );
            w!(f, "let mut res = Self::default();");
            w!(f, "for ext in extensions {{");
            w!(f, "match ext.to_lowercase().as_str() {{");
            for (label, name) in &self.extensions {
                w!(f, "\"{name}\" => res.set(Extension::{label}, true),");
            }
            w!(f, "_ => return err!(\"unknown extension '{{ext}}'\"),");
            w!(f, "}}");
            w!(f, "}}");
            w!(f, "Ok(res)");
            w!(f, "}}");
        }

        {
            let masks: Vec<String> = (0..words)
                .map(|word| {
                    let used = (count - word * 64).min(64);
                    let mask = if used == 64 {
                        u64::MAX
                    } else {
                        (1_u64 << used) - 1
                    };

                    format!("{mask:#x}")
                })
                .collect();

            w!(f, "pub const fn all() -> Self {{");
            w!(f, "Self {{ bits: [{}] }}", masks.join(", "));
            w!(f, "}}");
        }

        w!(f, "pub const fn has(&self, ext: Extension) -> bool {{");
        w!(f, "let index = ext as usize;");
        w!(f, "(self.bits[index / 64] >> (index % 64)) & 1 == 1");
        w!(f, "}}");

        w!(
            f,
            "pub fn set(&mut self, ext: Extension, supported: bool) {{"
        );
        w!(f, "let index = ext as usize;");
        w!(f, "let mask = 1_u64 << (index % 64);");
        w!(f, "if supported {{");
        w!(f, "self.bits[index / 64] |= mask;");
        w!(f, "}} else {{");
        w!(f, "self.bits[index / 64] &= !mask;");
        w!(f, "}}");
        w!(f, "}}");
        w!(f, "}}");

        w!(
            f,
            "/// Tells if the bit of the extension is set and its requirements are met,"
        );
        w!(
            f,
            "/// as `hartSupports` does in Sail. For instance `D` needs `F`."
        );
        w!(
            f,
            "pub fn is_extension_supported(ctx: &Context, ext: Extension) -> bool {{"
        );
        w!(f, "let bit = ctx.extensions.has(ext);");
        w!(f, "match ext {{");
        for ((label, _), rule) in self.extensions.iter().zip(&self.support_rules) {
            let expr = rule
                .as_ref()
                .map_or("bit".to_owned(), |rule| format!("bit && ({})", rule.rust()));

            w!(f, "Extension::{label} => {expr},");
        }
        w!(f, "}}");
        w!(f, "}}");

        w!(
            f,
            "/// Tells if the extension is enabled, as `currentlyEnabled` does in Sail."
        );
        w!(
            f,
            "/// The state of the hart, such as `misa`, is not known and assumed to allow it."
        );
        w!(
            f,
            "pub fn is_extension_enabled(ctx: &Context, ext: Extension) -> bool {{"
        );
        w!(f, "match ext {{");
        for ((label, _), rule) in self.extensions.iter().zip(&self.rules) {
            let expr = rule.as_ref().map_or("true".to_owned(), Rule::rust);

            w!(f, "Extension::{label} => {expr},");
        }
        w!(f, "}}");
        w!(f, "}}");

        f
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::sail::Sail;

    /// The rule of the clause `Ext_X` in `function currentlyEnabled`
    fn rule(clause: &str) -> Option<Rule> {
        let code = format!("function currentlyEnabled Ext_X = {clause}");
        let sail = Sail::new(code).unwrap();
        let clauses = sail.get_function_clauses(ENABLED_FUNCTION).unwrap();

        Rule::from_value(&clauses[0].1)
    }

    fn supported(ext: &str) -> Rule {
        Rule::Supported(ext.to_owned())
    }

    fn enabled(ext: &str) -> Rule {
        Rule::Enabled(ext.to_owned())
    }

    #[test]
    fn test_implication() {
        let got = rule("or_bool(hartSupports(Ext_Zba), currentlyEnabled(Ext_B))");

        assert_eq!(
            got,
            Some(Rule::Or(vec![supported("Ext_Zba"), enabled("Ext_B")]))
        );
        assert_eq!(
            got.unwrap().rust(),
            "(is_extension_supported(ctx, Extension::Ext_Zba)) || (is_extension_enabled(ctx, Extension::Ext_B))"
        );
    }

    #[test]
    fn test_unknown_parts_are_dropped() {
        // the state of `misa` and `mstatus` is not known
        let got = rule(
            "and_bool(hartSupports(Ext_M), and_bool(eq_bits(_get_Misa_M(misa), 0b1), \
             if inVirtualPrivilege() then neq_bits(x, 0b00) else true))",
        );

        assert_eq!(got, Some(supported("Ext_M")));
        assert_eq!(rule("eq_bits(_get_Misa_M(misa), 0b1)"), None);
    }

    #[test]
    fn test_or_with_unknown_operand_is_unknown() {
        assert_eq!(rule("or_bool(hartSupports(Ext_A), get_sew())"), None);
    }

    #[test]
    fn test_not_and_constants() {
        let got = rule(
            "and_bool(hartSupports(Ext_Zca), or_bool(currentlyEnabled(Ext_C), not(hartSupports(Ext_C))))",
        );
        let want = Rule::And(vec![
            supported("Ext_Zca"),
            Rule::Or(vec![
                enabled("Ext_C"),
                Rule::Not(Box::new(supported("Ext_C"))),
            ]),
        ]);
        assert_eq!(got, Some(want));

        assert_eq!(
            rule("and_bool(true, hartSupports(Ext_F))"),
            Some(supported("Ext_F"))
        );
        assert_eq!(
            rule("or_bool(false : bool, hartSupports(Ext_F))"),
            Some(supported("Ext_F"))
        );
        assert_eq!(
            rule("and_bool(false, hartSupports(Ext_F))"),
            Some(Rule::Const(false))
        );
        assert_eq!(rule("not(false)"), Some(Rule::Const(true)));
    }

    /// The rule of the clause `Ext_X` in `function hartSupports`
    fn support_rule(clause: &str) -> Option<Rule> {
        let code = format!("function hartSupports Ext_X = {clause}");
        let sail = Sail::new(code).unwrap();
        let clauses = sail.get_function_clauses(SUPPORTED_FUNCTION).unwrap();

        Rule::parse(&clauses[0].1, false)
    }

    #[test]
    fn test_literals_of_support_are_not_requirements() {
        // describes the hart the dump was made for
        assert_eq!(support_rule("true"), None);
        assert_eq!(support_rule("false"), None);
        assert_eq!(
            support_rule("and_bool(true, hartSupports(Ext_F))"),
            Some(supported("Ext_F"))
        );
        // the literal is not a requirement, xlen is
        assert_eq!(
            support_rule("and_bool(false : bool, eq_int(xlen, 32))"),
            Some(Rule::Xlen(32))
        );
    }

    #[test]
    fn test_xlen() {
        assert_eq!(
            support_rule("neq_int(xlen, 32)"),
            Some(Rule::Xlen(32).negate())
        );
        assert_eq!(Rule::Xlen(64).rust(), "ctx.is_64bit()");
        assert_eq!(Rule::Xlen(32).negate().rust(), "!(ctx.is_32bit())");
        // anything else is unknown
        assert_eq!(support_rule("eq_int(other, 32)"), None);
    }

    #[test]
    fn test_describe() {
        let got = support_rule(
            "and_bool(hartSupports(Ext_Zca), or_bool(hartSupports(Ext_C), not(eq_int(xlen, 64))))",
        );

        assert_eq!(
            got.unwrap().describe(),
            "Ext_Zca and (Ext_C or not 64-bit mode)"
        );
    }

    #[test]
    fn test_describe_chains() {
        let got = support_rule(
            "and_bool(hartSupports(Ext_A), and_bool(hartSupports(Ext_B), and_bool(hartSupports(Ext_C), hartSupports(Ext_D))))",
        );
        assert_eq!(
            got.unwrap().describe(),
            "Ext_A and Ext_B and Ext_C and Ext_D"
        );

        // a different operator still needs parentheses
        let got = support_rule(
            "and_bool(hartSupports(Ext_A), and_bool(or_bool(hartSupports(Ext_B), or_bool(hartSupports(Ext_C), hartSupports(Ext_D))), hartSupports(Ext_E)))",
        );
        assert_eq!(
            got.unwrap().describe(),
            "Ext_A and (Ext_B or Ext_C or Ext_D) and Ext_E"
        );
    }
}
