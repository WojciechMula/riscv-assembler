use crate::model::Struct;
use crate::sail::Parser;
use crate::sail::Token;
use crate::sail::parse::parse_expression;

pub fn parse_struct(p: &mut Parser) -> crate::Result<Struct> {
    let typename = p.identifier()?;

    p.expect(Token::OpenCurlyParen)?;
    let values = p.separated(Token::CloseCurlyParen, |p| {
        let name = p.identifier()?;
        p.expect(Token::Equals)?;

        Ok((name, parse_expression(p)?))
    })?;

    Ok(Struct {
        typename,
        values: values.into_iter().collect(),
    })
}
