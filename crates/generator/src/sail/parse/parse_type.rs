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
            let mut vals = Vec::<Type>::new();
            loop {
                vals.push(parse_type(p)?);

                let token = p.peek();
                match token {
                    Token::Comma => {
                        p.consume();
                        continue;
                    }
                    Token::CloseParen => {
                        p.consume();
                        break;
                    }
                    _ => return err!("unexpected token `{token:?}`"),
                }
            }

            Ok(Type::Tuple(vals))
        }
        // Sets of integers, such as `{1, 2, 4, 8}`, and generative ranges, such as
        // `{('q : Int), ('q > 0 & 'q < 8). int('q)}`. Their values are not needed.
        Token::OpenCurlyParen => {
            p.skip_braces()?;

            Ok(Type::Set)
        }
        _ => err!("unexpected token `{token:?}`"),
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::sail::Sail;

    #[test]
    fn test_parse_set() {
        let cases = [
            "{1, 2, 4, 8}",
            "{('q : Int), ('q > 0 & 'q < 8). int('q)}",
            "{('n : Int), is_fp_bits('n). bits('n)}",
        ];

        for input in cases {
            let sail = Sail::new(format!("{input} next"));
            let mut parser = sail.parser(0);

            let got = parse_type(&mut parser).unwrap();

            assert_eq!(got, Type::Set, "input = '{input}'");
            assert_eq!(parser.identifier().unwrap(), "next");
        }
    }
}
