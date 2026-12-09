//! Compares the binary encodings of instructions from the Sail model (the
//! intermediate model) with the field `encoding` of riscv-unified-db.
//!
//! Only the bits which do not depend on operands are compared. Instructions
//! known to one source only are ignored, see `issues.md`.

use crate::err;
use crate::ir;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::Path;
use yaml_rust2::Yaml;
use yaml_rust2::YamlLoader;

/// The bits of an instruction word which are fixed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Pattern {
    /// 16 or 32
    len: usize,
    /// The fixed bits
    mask: u32,
    /// The values of the fixed bits, the others are zero
    value: u32,
}

impl std::fmt::Display for Pattern {
    /// The most significant bit first, `-` for a bit which is not fixed
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for i in (0..self.len).rev() {
            let c = match (self.mask >> i & 1, self.value >> i & 1) {
                (0, _) => '-',
                (_, 0) => '0',
                _ => '1',
            };
            write!(f, "{c}")?;
        }

        Ok(())
    }
}

impl Pattern {
    /// The bits which are fixed in both patterns, to the same values.
    fn merge(self, other: Pattern) -> Pattern {
        let mask = self.mask & other.mask & !(self.value ^ other.value);
        Pattern {
            len: self.len,
            mask,
            value: self.value & mask,
        }
    }

    /// Whether this pattern fixes at least the bits of `other`, to the same values.
    fn covers(&self, other: &Pattern) -> bool {
        self.len == other.len
            && other.mask & !self.mask == 0
            && (self.value ^ other.value) & other.mask == 0
    }
}

#[derive(Debug, Default)]
pub struct Report {
    /// Instructions present in both sources
    pub compared: usize,
    /// Differences, the encodings are not the same
    pub errors: Vec<String>,
    /// The model fixes more bits than unified-db, e.g. `aq` and `rl` of `lr.w`
    pub specialised: Vec<String>,
}

/// Compares the instructions with the same name.
pub fn check(assembler: &ir::Assembler, udb: &Path) -> crate::Result<Report> {
    let sail = sail_patterns(assembler);
    let udb = udb_patterns(udb)?;

    let mut report = Report::default();
    for (name, expected) in &udb {
        let Some(got) = sail.get(name) else {
            continue;
        };

        report.compared += 1;
        let all = |patterns: &BTreeSet<Pattern>| {
            patterns
                .iter()
                .map(Pattern::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        };

        for u in expected {
            if !got.iter().any(|s| s.covers(u)) {
                report.errors.push(format!(
                    "{name}: unified-db {u} is not matched by Sail ({})",
                    all(got)
                ));
            }
        }

        for s in got {
            match expected.iter().find(|u| s.covers(u)) {
                None => report.errors.push(format!(
                    "{name}: Sail {s} is not matched by unified-db ({})",
                    all(expected)
                )),
                Some(u) if s.mask != u.mask => report
                    .specialised
                    .push(format!("{name}: Sail {s}, unified-db {u}")),
                Some(_) => (),
            }
        }
    }

    Ok(report)
}

// --- Sail --------------------------------------------------------------------

fn sail_patterns(assembler: &ir::Assembler) -> BTreeMap<String, BTreeSet<Pattern>> {
    let encoders: BTreeMap<&str, &ir::Encoder> = assembler
        .encoders
        .iter()
        .map(|e| (e.name.as_str(), e))
        .collect();

    let mut result = BTreeMap::new();
    for mnemonic in &assembler.mnemonics {
        let patterns: &mut BTreeSet<Pattern> = result.entry(mnemonic.name.clone()).or_default();
        for variant in &mnemonic.variants {
            let encoder = encoders[variant.encoder.as_str()];
            patterns.extend(variant_patterns(assembler, variant, encoder));
        }
    }

    result
}

/// What is known about a value which is passed to an encoder.
#[derive(Debug, Clone)]
enum Known {
    Number(u64),
    Label {
        typename: String,
        label: String,
    },
    /// The labels of the fields of a structure
    Labels(Vec<String>),
}

type Env = BTreeMap<String, Known>;

fn known(constant: &ir::Constant) -> Option<Known> {
    match constant {
        ir::Constant::Bits(bv) => Some(Known::Number(bv.val)),
        ir::Constant::Bool(b) => Some(Known::Number(*b as u64)),
        ir::Constant::Int(n) => Some(Known::Number(*n as u64)),
        ir::Constant::Label { typename, label } => Some(Known::Label {
            typename: typename.clone(),
            label: label.clone(),
        }),
        ir::Constant::Name(name) => match name.as_str() {
            "zreg" | "x0" => Some(Known::Number(0)),
            "x1" | "ra" => Some(Known::Number(1)),
            "sp" => Some(Known::Number(2)),
            "t0" => Some(Known::Number(5)),
            _ => None,
        },
        ir::Constant::Struct { fields, .. } => fields
            .iter()
            .map(|(_, c)| match c {
                ir::Constant::Label { label, .. } => Some(label.clone()),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()
            .map(Known::Labels),
    }
}

fn subword(value: u64, lo: usize, width: usize) -> u64 {
    (value >> lo) & ((1_u64 << width) - 1)
}

/// The parameters of the encoder which do not depend on operands.
fn constant_parameters(variant: &ir::Variant, encoder: &ir::Encoder) -> Env {
    let mut env = Env::new();
    for (arg, (name, _)) in variant.args.iter().zip(&encoder.params) {
        let value = match arg {
            ir::Arg::Var(var) => variant
                .constants
                .iter()
                .find(|(n, _)| n == var)
                .and_then(|(_, c)| known(c)),
            ir::Arg::Constant(c) => known(c),
            ir::Arg::Truncated(bv) => Some(Known::Number(bv.val)),
            ir::Arg::Csr { code, .. } => Some(Known::Number(*code as u64)),
        };

        if let Some(value) = value {
            env.insert(name.clone(), value);
        }
    }

    for (param, pieces) in &encoder.splits {
        let Some(Known::Number(value)) = env.get(param).cloned() else {
            continue;
        };

        for piece in pieces {
            if let ir::Piece::Variable { lo, width, name } = piece {
                env.insert(name.clone(), Known::Number(subword(value, *lo, *width)));
            }
        }
    }

    env
}

/// The patterns of all the encodings the variant may use.
fn variant_patterns(
    assembler: &ir::Assembler,
    variant: &ir::Variant,
    encoder: &ir::Encoder,
) -> Vec<Pattern> {
    let env = constant_parameters(variant, encoder);

    let words: Vec<&ir::Word> = match &encoder.body {
        ir::Body::Single { word, .. } => vec![word],
        ir::Body::FirstMet { cases, .. } => cases.iter().map(|c| &c.word).collect(),
        ir::Body::Switch {
            selectors, cases, ..
        } => {
            let reachable: Vec<_> = cases
                .iter()
                .filter(|case| {
                    case.guards
                        .iter()
                        .all(|g| holds(&env, &g.expr) != Some(false))
                })
                .filter(|case| {
                    case.patterns
                        .iter()
                        .zip(selectors)
                        .all(|(pattern, selector)| {
                            match (pattern.as_ref().and_then(known), env.get(&selector.param)) {
                                (Some(Known::Number(a)), Some(Known::Number(b))) => a == *b,
                                (
                                    Some(Known::Label { label: a, .. }),
                                    Some(Known::Label { label: b, .. }),
                                ) => a == *b,
                                _ => true,
                            }
                        })
                })
                .collect();

            // some instructions, which are never available, match no case
            if reachable.is_empty() {
                cases.iter().map(|c| &c.word).collect()
            } else {
                reachable.iter().map(|c| &c.word).collect()
            }
        }
        // the whole word is an operand
        ir::Body::Verbatim { .. } => return Vec::new(),
    };

    words
        .into_iter()
        .map(|word| word_pattern(assembler, &env, word))
        .collect()
}

/// Evaluates a condition on the known values, `None` if it depends on something else.
fn holds(env: &Env, expr: &ir::Expr) -> Option<bool> {
    match expr {
        ir::Expr::Never => Some(false),
        ir::Expr::Not(inner) => holds(env, inner).map(|b| !b),
        ir::Expr::All(parts) => {
            let values: Vec<_> = parts.iter().map(|p| holds(env, p)).collect();
            if values.contains(&Some(false)) {
                Some(false)
            } else if values.iter().all(|v| *v == Some(true)) {
                Some(true)
            } else {
                None
            }
        }
        ir::Expr::Any(parts) => {
            let values: Vec<_> = parts.iter().map(|p| holds(env, p)).collect();
            if values.contains(&Some(true)) {
                Some(true)
            } else if values.iter().all(|v| *v == Some(false)) {
                Some(false)
            } else {
                None
            }
        }
        ir::Expr::Compare {
            variable, op, rhs, ..
        } => {
            let Some(Known::Number(a)) = env.get(variable) else {
                return None;
            };

            let b = match rhs {
                ir::Rhs::Constant(c) => match known(c)? {
                    Known::Number(n) => n,
                    Known::Label { .. } | Known::Labels(_) => return None,
                },
                ir::Rhs::Int(n) => *n as u64,
                ir::Rhs::XlenBytes(_) => return None,
            };

            Some(match op {
                ir::Op::Eq => a == &b,
                ir::Op::Ne => a != &b,
                ir::Op::Lt => *a < b,
                ir::Op::Le => *a <= b,
                ir::Op::Gt => *a > b,
                ir::Op::Ge => *a >= b,
            })
        }
        _ => None,
    }
}

fn word_pattern(assembler: &ir::Assembler, env: &Env, word: &ir::Word) -> Pattern {
    let mut pattern = Pattern {
        len: word.iter().map(|f| f.width).sum(),
        mask: 0,
        value: 0,
    };

    for field in word {
        let value = match &field.source {
            ir::Source::Constant(bv) => Some(bv.val),
            ir::Source::Function { function, args } => {
                let args: Option<Vec<&Known>> = args.iter().map(|a| env.get(a)).collect();
                args.and_then(|args| call(assembler, function, &args))
            }
            ir::Source::Slice { variable, from } => match env.get(variable) {
                Some(Known::Number(n)) => Some(subword(*n, *from, field.width)),
                _ => None,
            },
            ir::Source::Variable(name) | ir::Source::Raw(name) => match env.get(name) {
                Some(Known::Number(n)) => Some(*n),
                _ => None,
            },
        };

        if let Some(value) = value {
            let ones = ((1_u64 << field.width) - 1) as u32;
            pattern.mask |= ones << field.lo;
            pattern.value |= (value as u32 & ones) << field.lo;
        }
    }

    pattern
}

/// An encoding function applied to known values; `None` if it is not supported.
fn call(assembler: &ir::Assembler, function: &str, args: &[&Known]) -> Option<u64> {
    if let Some(e) = assembler
        .enums
        .iter()
        .find(|e| e.encoder.as_deref() == Some(function))
    {
        let [Known::Label { typename, label }] = args else {
            return None;
        };

        if *typename != e.name {
            return None;
        }

        return e
            .items
            .iter()
            .find(|(l, _)| l == label)
            .map(|(_, bv)| bv.val);
    }

    if let ("encdec_mul_op", [Known::Labels(labels)]) = (function, args) {
        let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
        return match labels[..] {
            ["Low", "Signed", "Signed"] => Some(0),
            ["High", "Signed", "Signed"] => Some(1),
            ["High", "Signed", "Unsigned"] => Some(2),
            ["High", "Unsigned", "Unsigned"] => Some(3),
            _ => None,
        };
    }

    let [Known::Number(n)] = args else {
        return None;
    };

    match function {
        "encdec_reg" | "encdec_vreg" | "encdec_freg" => Some(*n),
        "encdec_creg" | "encdec_cfreg" => Some(n & 7),
        "bool_bit" => Some(*n & 1),
        "encdec_nfields" => Some(n.wrapping_sub(1)),
        "width_enc" => [(1, 0), (2, 1), (4, 2), (8, 3)]
            .into_iter()
            .find_map(|(bytes, code)| (bytes == *n).then_some(code)),
        "width_enc_wide" => [(1, 0), (2, 1), (4, 2), (8, 3), (16, 4)]
            .into_iter()
            .find_map(|(bytes, code)| (bytes == *n).then_some(code)),
        "encdec_nfields_pow2" | "encdec_nreg" => [(1, 0), (2, 1), (4, 3), (8, 7)]
            .into_iter()
            .find_map(|(count, code)| (count == *n).then_some(code)),
        _ => None,
    }
}

// --- unified-db --------------------------------------------------------------

fn udb_patterns(directory: &Path) -> crate::Result<BTreeMap<String, BTreeSet<Pattern>>> {
    let mut result = BTreeMap::<String, BTreeSet<Pattern>>::new();
    let mut files = Vec::new();
    collect_yaml(&directory.join("inst"), &mut files)?;
    files.sort();

    for path in files {
        let text = std::fs::read_to_string(&path)?;
        let documents = match YamlLoader::load_from_str(&text) {
            Ok(documents) => documents,
            Err(e) => return err!("{}: {e}", path.display()),
        };

        let Some(document) = documents.first() else {
            continue;
        };

        let Some(name) = document["name"].as_str() else {
            continue;
        };

        // `amoadd.<%= size %>…` stands for many instructions
        if name.contains("<%") {
            continue;
        }

        let encoding = &document["encoding"];
        let matches: Vec<&Yaml> = if !encoding["match"].is_badvalue() {
            vec![&encoding["match"]]
        } else {
            ["RV32", "RV64"]
                .iter()
                .map(|key| &encoding[*key]["match"])
                .filter(|m| !m.is_badvalue())
                .collect()
        };

        for m in matches {
            let Some(text) = m.as_str() else {
                return err!("{}: `match` is not a string", path.display());
            };

            match parse_match(text) {
                Some(pattern) => {
                    result.entry(name.to_owned()).or_default().insert(pattern);
                }
                None => return err!("{}: invalid `match`: {text}", path.display()),
            }
        }
    }

    // The Sail model checks some bits with a guard (e.g. the top bit of a shift
    // amount in RV32), the file of unified-db has an encoding for each XLEN. Only
    // the bits fixed in both are compared.
    for patterns in result.values_mut() {
        if patterns.len() > 1 {
            let merged = patterns.iter().copied().reduce(Pattern::merge).unwrap();
            *patterns = BTreeSet::from([merged]);
        }
    }

    Ok(result)
}

fn collect_yaml(directory: &Path, files: &mut Vec<std::path::PathBuf>) -> crate::Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_yaml(&path, files)?;
        } else if path.extension().is_some_and(|e| e == "yaml") {
            files.push(path);
        }
    }

    Ok(())
}

/// E.g. `-----------------000-----0010011`
fn parse_match(text: &str) -> Option<Pattern> {
    let len = text.len();
    if len != 16 && len != 32 {
        return None;
    }

    let mut pattern = Pattern {
        len,
        mask: 0,
        value: 0,
    };

    for (i, c) in text.chars().rev().enumerate() {
        match c {
            '-' => (),
            '0' => pattern.mask |= 1 << i,
            '1' => {
                pattern.mask |= 1 << i;
                pattern.value |= 1 << i;
            }
            _ => return None,
        }
    }

    Some(pattern)
}
