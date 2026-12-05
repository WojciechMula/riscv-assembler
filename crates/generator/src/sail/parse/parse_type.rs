use crate::err;
use crate::model::Type;
use crate::sail::Parser;
use crate::sail::Token;

impl Parser<'_> {
    pub fn ty(&mut self) -> crate::Result<Type> {
        let token = self.peek();
        match token {
            Token::Unit => {
                self.consume();

                Ok(Type::Unit)
            }
            Token::Identifier(ident) => match ident.as_str() {
                "bitvector" | "bits" => {
                    self.consume();
                    self.expect(Token::OpenParen)?;
                    let size = self.number()?;
                    self.expect(Token::CloseParen)?;

                    Ok(Type::BitVector(size as usize))
                }
                "word" => {
                    self.consume();
                    Ok(Type::BitVector(32))
                }
                "half" => {
                    self.consume();
                    Ok(Type::BitVector(16))
                }
                "string" => {
                    self.consume();

                    Ok(Type::String)
                }
                "bool" => {
                    self.consume();

                    Ok(Type::Boolean)
                }
                // bounds, such as in `range(0, 2 ^ 'n - 1)`, are not needed
                "range" => {
                    self.consume();
                    self.expect(Token::OpenParen)?;
                    self.skip_parens()?;

                    Ok(Type::Integer)
                }
                _ => {
                    let ident = ident.clone();
                    self.consume();

                    Ok(Type::Ident(ident))
                }
            },
            Token::OpenParen => {
                self.consume();
                let types = self.separated(Token::CloseParen, Self::ty)?;

                Ok(Type::Tuple(types))
            }
            // Sets of integers, such as `{1, 2, 4, 8}`, and generative ranges, such as
            // `{('q : Int), ('q > 0 & 'q < 8). int('q)}`. Their values are not needed.
            // Note: a generative range of bitvectors would also be reported as an integer,
            // but none is used by instructions.
            Token::OpenCurlyParen => {
                self.skip_braces()?;

                Ok(Type::Integer)
            }
            _ => err!("unexpected token `{token:?}`"),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::sail::Sail;

    #[test]
    fn test_parse_range() {
        for input in ["range(0, 63)", "range(0, 2 ^ ('n - 1))"] {
            let sail = Sail::new(format!("{input} next")).unwrap();
            let mut parser = sail.parser(0);

            assert_eq!(parser.ty().unwrap(), Type::Integer, "input = '{input}'");
            assert_eq!(parser.identifier().unwrap(), "next");
        }
    }

    #[test]
    fn test_parse_integer_set() {
        let cases = [
            "{1, 2, 4, 8}",
            "{('q : Int), ('q > 0 & 'q < 8). int('q)}",
            "{('q : Int), nfields_range('q). int('q)}",
        ];

        for input in cases {
            let sail = Sail::new(format!("{input} next")).unwrap();
            let mut parser = sail.parser(0);

            let got = parser.ty().unwrap();

            assert_eq!(got, Type::Integer, "input = '{input}'");
            assert_eq!(parser.identifier().unwrap(), "next");
        }
    }
}
