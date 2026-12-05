use crate::model::Enum;
use crate::sail::Parser;
use crate::sail::Token;

impl Parser<'_> {
    pub fn enumeration(&mut self) -> crate::Result<Enum> {
        let name = self.identifier()?;

        self.expect(Token::Equals)?;
        self.expect(Token::OpenCurlyParen)?;
        let labels = self.separated(Token::CloseCurlyParen, Parser::identifier)?;

        Ok(Enum { name, labels })
    }
}
