use crate::model::Mapping;
use crate::model::MappingSignature;
use crate::model::Pair;
use crate::model::Value;
use crate::sail::Parser;
use crate::sail::Token;
use log::warn;

impl Parser<'_> {
    pub fn mapping_signature(&mut self) -> crate::Result<MappingSignature> {
        // ident : lhs <-> rhs
        self.identifier()?;
        self.expect(Token::Colon)?;

        let lhs = self.ty()?;
        self.expect(Token::Bidrectional)?;
        let rhs = self.ty()?;

        Ok(MappingSignature { lhs, rhs })
    }

    pub fn mapping(&mut self, sig: MappingSignature) -> crate::Result<Mapping> {
        let name = self.identifier()?;

        self.expect(Token::Equals)?;
        self.expect(Token::OpenCurlyParen)?;
        let pairs = self.separated(Token::CloseCurlyParen, Self::pair)?;

        Ok(Mapping {
            name,
            signature: sig,
            pairs: pairs.into_iter().flatten().collect(),
        })
    }

    /// Parses a single mapping entry, returns `None` for one-directional entries.
    fn pair(&mut self) -> crate::Result<Option<Pair>> {
        let separator = if matches!(self.peek(), Token::Forwards | Token::Backwards) {
            self.consume();

            Token::ForwardArrow
        } else {
            Token::Bidrectional
        };

        let lhs = self.expression()?;

        let lhs_cond = self.condition()?;

        self.expect(separator.clone())?;

        let rhs = self.expression()?;

        let rhs_cond = self.condition()?;

        let cond = if !lhs_cond.is_unit() && !rhs_cond.is_unit() {
            if lhs_cond != rhs_cond {
                panic!("{lhs_cond:?} {rhs_cond:?}");
            }

            Some(lhs_cond)
        } else {
            None
        };

        if separator == Token::Bidrectional {
            Ok(Some(Pair { lhs, rhs, cond }))
        } else {
            warn!("ignoring forward/backward mapping: {lhs:?}");

            Ok(None)
        }
    }

    /// Parses an optional `if <condition>`. Returns `Value::Unit` if there's no
    /// condition, or it's a braced block, which gets skipped.
    fn condition(&mut self) -> crate::Result<Value> {
        if !self.try_consume(Token::If) || self.skip_braces()? {
            return Ok(Value::Unit);
        }

        self.expression()
    }
}
