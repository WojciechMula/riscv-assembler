use crate::model::Union;
use crate::sail::Parser;
use crate::sail::Token;

impl Parser<'_> {
    pub fn union(&mut self) -> crate::Result<Union> {
        self.identifier()?;
        self.expect(Token::Equals)?;
        self.expect(Token::OpenCurlyParen)?;

        let variants = self.separated(Token::CloseCurlyParen, |p| {
            let name = p.identifier()?;
            p.expect(Token::Colon)?;

            Ok((name, p.ty()?))
        })?;

        Ok(Union(variants.into_iter().collect()))
    }
}
