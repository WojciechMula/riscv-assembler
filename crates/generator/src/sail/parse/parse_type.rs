use crate::err;
use crate::model::Type;
use crate::sail::Parser;
use crate::sail::Token;

pub fn parse_type(p: &mut Parser) -> crate::Result<Type> {
    let token = p.peek();
    match token {
        Token::Unit => {
            p.consume();

            Ok(Type::Unit)
        }
        Token::Identifier(ident) => match ident.as_str() {
            "bitvector" | "bits" => {
                p.consume();
                p.expect(Token::OpenParen)?;
                let size = p.number()?;
                p.expect(Token::CloseParen)?;

                Ok(Type::BitVector(size as usize))
            }
            "word" => {
                p.consume();
                Ok(Type::BitVector(32))
            }
            "half" => {
                p.consume();
                Ok(Type::BitVector(16))
            }
            "string" => {
                p.consume();

                Ok(Type::String)
            }
            "bool" => {
                p.consume();

                Ok(Type::Boolean)
            }
            _ => {
                let ident = ident.clone();
                p.consume();

                Ok(Type::Ident(ident))
            }
        },
        Token::OpenParen => {
            p.consume();
            let types = p.separated(Token::CloseParen, parse_type)?;

            Ok(Type::Tuple(types))
        }
        // Sets of integers, such as `{1, 2, 4, 8}`, and generative ranges, such as
        // `{('q : Int), ('q > 0 & 'q < 8). int('q)}`. Their values are not needed.
        // Note: a generative range of bitvectors would also be reported as an integer,
        // but none is used by instructions.
        Token::OpenCurlyParen => {
            p.skip_braces()?;

            Ok(Type::Integer)
        }
        _ => err!("unexpected token `{token:?}`"),
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::sail::Sail;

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

            let got = parse_type(&mut parser).unwrap();

            assert_eq!(got, Type::Integer, "input = '{input}'");
            assert_eq!(parser.identifier().unwrap(), "next");
        }
    }
}
