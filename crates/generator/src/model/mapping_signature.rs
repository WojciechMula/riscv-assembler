use super::Type;
use crate::err;
use crate::sail::Parser;
use crate::sail::Token;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MappingSignature {
    pub lhs: Type,
    pub rhs: Type,
}

impl MappingSignature {
    pub fn parse(p: &mut Parser) -> crate::Result<Self> {
        // ident : lhs <-> rhs
        p.identifier()?;
        p.expect(Token::Colon)?;

        let lhs = Type::parse(p)?;
        p.expect(Token::Bidrectional)?;
        let rhs = Type::parse(p)?;

        Ok(Self { lhs, rhs })
    }

    /// The type of the non-string side of a mapping to or from strings.
    pub fn string_value_type(&self) -> crate::Result<&Type> {
        match (self.lhs.is_string(), self.rhs.is_string()) {
            (true, false) => Ok(&self.rhs),
            (false, true) => Ok(&self.lhs),
            _ => err!("expected exactly one string side in {self:?}"),
        }
    }
}
