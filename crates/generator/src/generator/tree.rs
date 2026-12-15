//! Arranges the rules of the decoder into a decision tree.
//!
//! The tree gives the same result as trying the rules one by one, in the order
//! of the clauses, which is what Sail does. To keep that, every list of rules
//! keeps their relative order, and a rule which does not fix the bits tested
//! by a node goes to each branch it can match.

use crate::ir;

/// The bits which choose the instruction: the opcode of a 32-bit word, and the
/// quadrant and `funct3` of a 16-bit one. A converter which fixes them is
/// expanded into one rule per value, so that the tree can test these bits.
const DISPATCH_16: u32 = 0b11 | (0b111 << 13);
const DISPATCH_32: u32 = 0x7f;

/// Lists with so few rules are not worth a switch.
const SMALL: usize = 2;

pub fn build(rules: &[ir::DecoderRule], converters: &[ir::Converter], width: usize) -> ir::Node {
    let dispatch = if width == 16 {
        DISPATCH_16
    } else {
        DISPATCH_32
    };

    let mut expanded = Vec::new();
    for rule in rules {
        expand(rule.clone(), converters, dispatch, &mut expanded);
    }

    node(expanded, 0)
}

/// Replaces a converter of the table, which fixes some of the dispatch bits, with
/// its values: one rule for each.
fn expand(
    rule: ir::DecoderRule,
    converters: &[ir::Converter],
    dispatch: u32,
    result: &mut Vec<ir::DecoderRule>,
) {
    for (i, binding) in rule.bindings.iter().enumerate() {
        let ir::BindingSource::Convert {
            function,
            word_lo,
            width,
        } = &binding.source
        else {
            continue;
        };

        let converter = converters.iter().find(|c| &c.name == function).unwrap();
        let Some(table) = &converter.table else {
            continue;
        };

        let field = (((1_u64 << width) - 1) << word_lo) as u32;
        if field & dispatch == 0 {
            continue;
        }

        for (bits, value) in table {
            let mut new = rule.clone();
            new.mask |= field;
            new.value |= (bits.val as u32) << word_lo;
            new.bindings[i].source = ir::BindingSource::Constant(value.clone());

            expand(new, converters, dispatch, result);
        }

        return;
    }

    result.push(rule);
}

fn node(rules: Vec<ir::DecoderRule>, tested: u32) -> ir::Node {
    let untested = |rule: &ir::DecoderRule| rule.mask & !tested;

    if rules.len() <= SMALL || rules.iter().all(|r| untested(r) == 0) {
        return ir::Node::Leaf { tested, rules };
    }

    // the bits fixed by the most rules, extended to a run
    let mut counts = [0_usize; 32];
    for rule in &rules {
        for (bit, count) in counts.iter_mut().enumerate() {
            *count += (untested(rule) >> bit & 1) as usize;
        }
    }

    let best = *counts.iter().max().unwrap();
    let first = counts.iter().position(|&c| c == best).unwrap();
    let mut mask = 0_u32;
    for (bit, _) in counts.iter().enumerate().skip(first) {
        if counts[bit] != best {
            break;
        }
        mask |= 1 << bit;
    }

    // at least one rule has to fix all the bits, or the node does not help
    let pivot = rules
        .iter()
        .find(|r| untested(r) >> first & 1 == 1)
        .unwrap();
    let mask = mask & untested(pivot);

    let fixes = |rule: &ir::DecoderRule| untested(rule) & mask == mask;

    let mut values: Vec<u32> = rules
        .iter()
        .filter(|r| fixes(r))
        .map(|r| r.value & mask)
        .collect();
    values.sort_unstable();
    values.dedup();

    let mut arms = Vec::new();
    for value in values {
        // a rule which fixes only a part of the bits has to agree with them
        let candidates = rules
            .iter()
            .filter(|r| {
                if fixes(r) {
                    r.value & mask == value
                } else {
                    (r.value ^ value) & untested(r) & mask == 0
                }
            })
            .cloned()
            .collect();

        arms.push((value, node(candidates, tested | mask)));
    }

    // the other values can be matched only by rules which do not fix all the bits;
    // as they may fix some, the bits are not marked as tested
    let rest = rules.iter().filter(|r| !fixes(r)).cloned().collect();

    ir::Node::Switch {
        mask,
        arms,
        otherwise: Box::new(node(rest, tested)),
    }
}
