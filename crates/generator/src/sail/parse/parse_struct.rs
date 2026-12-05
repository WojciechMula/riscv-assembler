use crate::model::Struct;
use crate::model::StructSignature;
use crate::sail::Parser;
use crate::sail::Token;

impl Parser<'_> {
    pub fn struct_value(&mut self) -> crate::Result<Struct> {
        let typename = self.identifier()?;

        self.expect(Token::OpenCurlyParen)?;
        let values = self.separated(Token::CloseCurlyParen, |p| {
            let name = p.identifier()?;
            p.expect(Token::Equals)?;

            Ok((name, p.expression()?))
        })?;

        Ok(Struct {
            typename,
            values: values.into_iter().collect(),
        })
    }

    pub fn struct_signature(&mut self) -> crate::Result<StructSignature> {
        let name = self.identifier()?;

        self.expect(Token::Equals)?;
        self.expect(Token::OpenCurlyParen)?;
        let fields = self.separated(Token::CloseCurlyParen, |p| {
            let name = p.identifier()?;
            p.expect(Token::Colon)?;

            Ok((name, p.ty()?))
        })?;

        Ok(StructSignature {
            name,
            fields: fields.into_iter().collect(),
        })
    }
}
