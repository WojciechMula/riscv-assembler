use crate::err;
use crate::model::Mapping;
use crate::model::MappingSignature;
use crate::model::Pair;
use crate::model::Value;
use crate::model::rewrite;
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

        // a condition may be given on just one side
        let cond = match (lhs_cond, rhs_cond) {
            (Some(lhs), Some(rhs)) if lhs != rhs => {
                return err!("different conditions on both sides: {lhs:?} and {rhs:?}");
            }
            (lhs, rhs) => lhs.or(rhs),
        };

        if separator == Token::Bidrectional {
            Ok(Some(Pair { lhs, rhs, cond }))
        } else {
            warn!("ignoring forward/backward mapping: {lhs:?}");

            Ok(None)
        }
    }

    /// Parses an optional `if <condition>`.
    fn condition(&mut self) -> crate::Result<Option<Value>> {
        if !self.try_consume(Token::If) {
            return Ok(None);
        }

        if self.try_consume(Token::OpenCurlyParen) {
            self.block().map(Some)
        } else {
            self.expression().map(Some)
        }
    }

    /// Parses the rest of `{ let a = x; let b = y; expression }` and returns
    /// the expression with all the bindings substituted.
    fn block(&mut self) -> crate::Result<Value> {
        let mut bindings = Vec::new();
        while matches!(self.peek(), Token::Identifier(ident) if ident == "let") {
            self.consume();
            let name = self.identifier()?;
            self.expect(Token::Equals)?;
            bindings.push((name, self.expression()?));
            self.expect(Token::Semicolon)?;
        }

        let mut result = self.expression()?;
        self.expect(Token::CloseCurlyParen)?;

        // the later bindings may refer to the earlier ones
        for (name, value) in bindings.iter().rev() {
            result = rewrite(&result, &|v| match v {
                Value::Symbol(symbol) if symbol == name => Some(value.clone()),
                _ => None,
            });
        }

        Ok(result)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::sail::Sail;

    fn pair(input: &str) -> crate::Result<Option<Pair>> {
        let sail = Sail::new(input.to_owned()).unwrap();

        sail.parser(0).pair()
    }

    fn condition(input: &str) -> Option<Value> {
        pair(input).unwrap().unwrap().cond
    }

    #[test]
    fn test_conditions() {
        let want = Some(Value::Symbol("c".to_owned()));

        assert_eq!(condition("A <-> B"), None);
        assert_eq!(condition("A if c <-> B"), want);
        assert_eq!(condition("A <-> B if c"), want);
        assert_eq!(condition("A if c <-> B if c"), want);
        assert!(pair("A if c <-> B if d").is_err());
    }

    #[test]
    fn test_braced_condition() {
        let got = condition("A if { let x = f(); let y = g(x); h(x, y) } <-> B");
        let want = condition("A if h(f(), g(f())) <-> B");

        assert!(want.is_some());
        assert_eq!(got, want);
    }
}
