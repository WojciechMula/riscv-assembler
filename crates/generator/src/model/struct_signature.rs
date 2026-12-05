use super::Type;
use crate::sail::Parser;
use crate::sail::Token;
use std::collections::BTreeMap;

#[derive(Default, Debug, PartialEq, Eq, Clone)]
pub struct StructSignature {
    pub name: String,
    pub fields: BTreeMap<String, Type>,
}

impl StructSignature {
    pub fn parse(p: &mut Parser) -> crate::Result<Self> {
        let name = p.identifier()?;

        p.expect(Token::Equals)?;
        p.expect(Token::OpenCurlyParen)?;
        let fields = p.separated(Token::CloseCurlyParen, |p| {
            let name = p.identifier()?;
            p.expect(Token::Colon)?;

            Ok((name, Type::parse(p)?))
        })?;

        Ok(Self {
            name,
            fields: fields.into_iter().collect(),
        })
    }
}
