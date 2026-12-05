use super::parse_expression;
use crate::model::Mapping;
use crate::model::MappingSignature;
use crate::model::Pair;
use crate::model::Value;
use crate::sail::Parser;
use crate::sail::Token;
use log::warn;

pub fn parse_mapping(p: &mut Parser, sig: MappingSignature) -> crate::Result<Mapping> {
    let name = p.identifier()?;

    p.expect(Token::Equals)?;
    p.expect(Token::OpenCurlyParen)?;
    let pairs = p.separated(Token::CloseCurlyParen, parse_pair)?;

    Ok(Mapping {
        name,
        signature: sig,
        pairs: pairs.into_iter().flatten().collect(),
    })
}

/// Parses a single mapping entry, returns `None` for one-directional entries.
fn parse_pair(p: &mut Parser) -> crate::Result<Option<Pair>> {
    let separator = if matches!(p.peek(), Token::Forwards | Token::Backwards) {
        p.consume();

        Token::ForwardArrow
    } else {
        Token::Bidrectional
    };

    let lhs = parse_expression(p)?;

    let lhs_cond = parse_condition(p)?;

    p.expect(separator.clone())?;

    let rhs = parse_expression(p)?;

    let rhs_cond = parse_condition(p)?;

    let cond = if !lhs_cond.is_unit() && !rhs_cond.is_unit() {
        if lhs_cond != rhs_cond {
            panic!("{lhs_cond:?} {rhs_cond:?}");
        }

        Some(lhs_cond)
    } else {
        None
    };

    if separator == Token::Bidrectional {
        Ok(Some(Pair { lhs, rhs, cond }))
    } else {
        warn!("ignoring forward/backward mapping: {lhs:?}");

        Ok(None)
    }
}

/// Parses an optional `if <condition>`. Returns `Value::Unit` if there's no
/// condition, or it's a braced block, which gets skipped.
fn parse_condition(p: &mut Parser) -> crate::Result<Value> {
    if !p.try_consume(Token::If) || p.skip_braces()? {
        return Ok(Value::Unit);
    }

    parse_expression(p)
}
