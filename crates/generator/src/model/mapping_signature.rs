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

    /// The type of the non-bitvector side and the width of the bitvector side
    /// of a mapping to or from bit vectors. Mappings to strings don't count.
    pub fn binary_value_type_and_width(&self) -> crate::Result<(&Type, usize)> {
        match (&self.lhs, &self.rhs) {
            (Type::String, _) | (_, Type::String) => err!("unexpected string side in {self:?}"),
            (Type::BitVector(_), Type::BitVector(_)) => {
                err!("expected exactly one bitvector side in {self:?}")
            }
            (Type::BitVector(width), value) | (value, Type::BitVector(width)) => {
                Ok((value, *width))
            }
            _ => err!("expected a bitvector side in {self:?}"),
        }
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
