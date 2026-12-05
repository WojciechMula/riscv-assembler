use crate::model::Type;
use crate::model::Union;
use crate::sail::Parser;
use crate::sail::Token;

pub fn parse_union(p: &mut Parser) -> crate::Result<Union> {
    p.identifier()?;
    p.expect(Token::Equals)?;
    p.expect(Token::OpenCurlyParen)?;

    let variants = p.separated(Token::CloseCurlyParen, |p| {
        let name = p.identifier()?;
        p.expect(Token::Colon)?;

        Ok((name, Type::parse(p)?))
    })?;

    Ok(Union(variants.into_iter().collect()))
}
