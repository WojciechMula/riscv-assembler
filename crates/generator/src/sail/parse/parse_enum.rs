use crate::model::Enum;
use crate::sail::Parser;
use crate::sail::Token;

pub fn parse_enum(p: &mut Parser) -> crate::Result<Enum> {
    let name = p.identifier()?;

    p.expect(Token::Equals)?;
    p.expect(Token::OpenCurlyParen)?;
    let labels = p.separated(Token::CloseCurlyParen, Parser::identifier)?;

    Ok(Enum { name, labels })
}
