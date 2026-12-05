use super::parse_expression;
use crate::err;
use crate::model::Mapping;
use crate::model::MappingSignature;
use crate::model::Pair;
use crate::model::Value;
use crate::sail::Parser;
use crate::sail::Token;
use log::warn;

pub fn parse_mapping(p: &mut Parser, sig: MappingSignature) -> crate::Result<Mapping> {
    let mut result = Mapping {
        name: p.identifier()?,
        signature: sig.clone(),
        pairs: Vec::new(),
    };

    p.expect(Token::Equals)?;
    p.expect(Token::OpenCurlyParen)?;

    loop {
        let separator = if matches!(p.peek(), Token::Forwards | Token::Backwards) {
            p.consume();

            Token::ForwardArrow
        } else {
            Token::Bidrectional
        };

        let lhs = parse_expression(p)?;

        let mut lhs_cond = Value::Unit;
        if p.try_consume(Token::If) {
            let braced = skip_braced_expr(p)?;
            if !braced {
                lhs_cond = parse_expression(p)?;
            }
        }

        p.expect(separator.clone())?;

        let rhs = parse_expression(p)?;

        let mut rhs_cond = Value::Unit;
        if p.try_consume(Token::If) {
            let braced = skip_braced_expr(p)?;
            if !braced {
                rhs_cond = parse_expression(p)?;
            }
        }

        let cond = if !lhs_cond.is_unit() && !rhs_cond.is_unit() {
            if lhs_cond != rhs_cond {
                panic!("{lhs_cond:?} {rhs_cond:?}");
            }

            Some(lhs_cond)
        } else {
            None
        };

        if separator == Token::Bidrectional {
            result.pairs.push(Pair { lhs, rhs, cond });
        } else {
            warn!("ignoring forward/backward mapping: {lhs:?}");
        }

        let token = p.peek();
        match token {
            Token::Comma => {
                p.consume();
            }
            Token::CloseCurlyParen => {
                p.consume();
                break;
            }
            _ => {
                return err!("expected ',' or '}}', got `{token:?}`");
            }
        }
    }

    Ok(result)
}

fn skip_braced_expr(p: &mut Parser) -> crate::Result<bool> {
    if !p.try_consume(Token::OpenCurlyParen) {
        return Ok(false);
    }

    let mut level = 1;

    while level > 0 {
        let token = p.peek();
        match token {
            Token::None => return err!("unexpected end of input"),
            Token::OpenCurlyParen => {
                level += 1;
            }
            Token::CloseCurlyParen => {
                level -= 1;
            }
            _ => (),
        }

        p.consume();
    }

    Ok(true)
}
