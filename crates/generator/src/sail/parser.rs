use super::Token;
use logos::Span;

pub struct Parser<'a> {
    tokens: &'a [(Token, Span)],
    current: usize,
}

impl<'a> Parser<'a> {
    pub fn new(tokens: &'a [(Token, Span)], pos: usize) -> Self {
        Self {
            tokens,
            current: pos,
        }
    }

    pub fn expect(&mut self, token: Token) -> crate::Result<()> {
        let curr = self.peek();
        if *curr == token {
            self.consume();
            Ok(())
        } else {
            fail!("expected {token:?}, got {curr:?}")
        }
    }

    /// Consumes a word which is not a keyword of the lexer, such as `then`.
    pub fn word(&mut self, expected: &str) -> crate::Result<()> {
        match self.identifier() {
            Ok(word) if word == expected => Ok(()),
            _ => fail!("expected `{expected}`"),
        }
    }

    pub fn number(&mut self) -> crate::Result<u64> {
        let curr = self.peek();
        if let Token::Number(val) = curr {
            let val = *val;
            self.consume();

            Ok(val)
        } else {
            fail!("expected number, got {curr:?}")
        }
    }

    pub fn identifier(&mut self) -> crate::Result<String> {
        let curr = self.peek();
        if let Token::Identifier(ident) = curr {
            let val = ident.to_owned();
            self.consume();

            Ok(val)
        } else {
            fail!("expected identifier, got {curr:?}")
        }
    }

    fn get(&self, index: usize) -> &Token {
        self.tokens
            .get(index)
            .map(|(token, _)| token)
            .unwrap_or(&Token::End)
    }

    pub fn lookahead(&self, n: usize) -> &Token {
        self.get(self.current + n)
    }

    pub fn peek(&self) -> &Token {
        self.get(self.current)
    }

    pub fn try_consume(&mut self, token: Token) -> bool {
        if *self.peek() == token {
            self.consume();

            true
        } else {
            false
        }
    }

    /// The index of the current token
    pub fn position(&self) -> usize {
        self.current
    }

    pub fn consume(&mut self) {
        self.current += 1;
    }

    /// Parses comma-separated items up to and including the `close` token.
    /// The items may be followed by a single trailing comma.
    pub fn separated<T>(
        &mut self,
        close: Token,
        mut item: impl FnMut(&mut Self) -> crate::Result<T>,
    ) -> crate::Result<Vec<T>> {
        let mut result = Vec::new();

        while !self.try_consume(close.clone()) {
            result.push(item(self)?);

            if !self.try_consume(Token::Comma) {
                self.expect(close)?;
                break;
            }
        }

        Ok(result)
    }

    /// Skips a balanced `{ ... }` block, if there is one.
    pub fn skip_braces(&mut self) -> crate::Result<bool> {
        if !self.try_consume(Token::OpenCurlyParen) {
            return Ok(false);
        }

        let mut level = 1;
        while level > 0 {
            match self.peek() {
                Token::End => return fail!("unexpected end of input"),
                Token::OpenCurlyParen => level += 1,
                Token::CloseCurlyParen => level -= 1,
                _ => (),
            }

            self.consume();
        }

        Ok(true)
    }

    /// Skips the rest of a parenthesized fragment, including the closing paren.
    pub fn skip_parens(&mut self) -> crate::Result<()> {
        let mut level = 1;
        while level > 0 {
            match self.peek() {
                Token::End => return fail!("unexpected end of input"),
                Token::OpenParen => level += 1,
                Token::CloseParen => level -= 1,
                _ => (),
            }

            self.consume();
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::sail::Sail;

    fn numbers(input: &str) -> crate::Result<Vec<u64>> {
        let sail = Sail::new(input.to_owned()).unwrap();

        sail.parser(0).separated(Token::CloseParen, Parser::number)
    }

    #[test]
    fn test_separated() {
        assert_eq!(numbers(")").unwrap(), Vec::<u64>::new());
        assert_eq!(numbers("1)").unwrap(), vec![1]);
        assert_eq!(numbers("1, 2)").unwrap(), vec![1, 2]);
        assert_eq!(numbers("1, 2,)").unwrap(), vec![1, 2]);

        assert!(numbers("1 2)").is_err());
        assert!(numbers("1,, 2)").is_err());
        assert!(numbers(",)").is_err());
        assert!(numbers("1, 2").is_err());
    }
}
