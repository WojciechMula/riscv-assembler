use crate::model::BinaryConcatenation;
use crate::model::BitVector;
use crate::model::Builtin;
use crate::model::Value;
use crate::sail::Parser;
use crate::sail::Token;

impl Parser<'_> {
    /// Parses `a @ b @ c`, whose operands may be string concatenations.
    pub fn expression(&mut self) -> crate::Result<Value> {
        let expr = self.string_concatenation()?;

        if !matches!(self.peek(), Token::BinConcat) {
            return Ok(expr);
        }

        let mut exprs = vec![expr];
        while self.try_consume(Token::BinConcat) {
            exprs.push(self.string_concatenation()?);
        }

        Ok(Value::BinaryConcatenation(BinaryConcatenation(exprs)))
    }

    /// Parses `a ^ b ^ c`. This operator binds tighter than `@`, as in Sail.
    fn string_concatenation(&mut self) -> crate::Result<Value> {
        let expr = self.cast_expression()?;

        if !matches!(self.peek(), Token::BinXor) {
            return Ok(expr);
        }

        let mut exprs = vec![expr];
        while self.try_consume(Token::BinXor) {
            exprs.push(self.cast_expression()?);
        }

        Ok(Value::StringConcatenation(exprs))
    }

    fn cast_expression(&mut self) -> crate::Result<Value> {
        let expr = self.single_expression()?;
        if self.try_consume(Token::Colon) {
            let typ = self.ty()?;

            Ok(Value::Cast(Box::new(expr), typ))
        } else {
            Ok(expr)
        }
    }

    fn single_expression(&mut self) -> crate::Result<Value> {
        let token = self.peek();
        match token {
            Token::End => fail!("unexpected end of input"),
            Token::Number(val) => {
                let val = Value::Integer(*val as i64);
                self.consume();
                Ok(val)
            }
            Token::String(s) => {
                let val = Value::String(s.clone());
                self.consume();

                Ok(val)
            }
            Token::True => {
                self.consume();
                Ok(Value::Boolean(true))
            }
            Token::False => {
                self.consume();
                Ok(Value::Boolean(false))
            }
            Token::Binary(_) => {
                let val = convert_to_binvector(token)?;
                self.consume();
                Ok(val)
            }
            // `operator <_u(a, b)` is an invocation of the function `<_u`
            Token::Operator => {
                self.consume();
                self.invocation()
            }
            Token::If => {
                self.consume();
                let cond = self.expression()?;
                self.word("then")?;
                let then = self.expression()?;
                self.word("else")?;
                let otherwise = self.expression()?;

                Ok(Value::If(
                    Box::new(cond),
                    Box::new(then),
                    Box::new(otherwise),
                ))
            }
            Token::Struct => {
                self.consume();
                let val = self.struct_value()?;
                Ok(Value::Struct(val))
            }
            Token::Identifier(ident) => {
                let ident = ident.to_owned();
                if matches!(self.lookahead(1), Token::OpenParen) {
                    let call = self.invocation()?;
                    Ok(call)
                } else if matches!(self.lookahead(1), Token::OpenSquareParen) {
                    // ident[hi .. lo]
                    let ident = ident.to_owned();
                    self.consume();
                    self.expect(Token::OpenSquareParen)?;
                    let hi = self.number()?;
                    self.expect(Token::RangeSeparator)?;
                    let lo = self.number()?;
                    self.expect(Token::CloseSquareParen)?;

                    let fun = Builtin::SubVector {
                        binding: ident,
                        lo: lo.try_into()?,
                        hi: hi.try_into()?,
                    };

                    Ok(fun.into())
                } else {
                    self.consume();
                    Ok(Value::Symbol(ident))
                }
            }
            Token::OpenParen => {
                self.consume();

                let mut exprs = self.separated(Token::CloseParen, Self::expression)?;

                match exprs.len() {
                    0 => Ok(Value::Unit),
                    1 => Ok(exprs.pop().unwrap()),
                    _ => Ok(Value::Tuple(exprs)),
                }
            }
            Token::OpenSquareParen => {
                self.consume();
                let array = self.separated(Token::CloseSquareParen, Self::expression)?;
                Ok(Value::Tuple(array))
            }
            _ => {
                fail!("while parsing expression: unexpected token {token:?}")
            }
        }
    }
}

fn convert_to_binvector(token: &Token) -> crate::Result<Value> {
    let Token::Binary(bin_image) = token else {
        return fail!("expected binary token, got `{token:?}`");
    };

    let Some(bits) = bin_image.strip_prefix("0b") else {
        return fail!("`{token:?}` does not contain valid string");
    };

    let mut bit_width = 0;
    let mut val = 0_u64;
    for byte in bits.bytes() {
        match byte {
            b'0' => {
                val <<= 1;
                bit_width += 1;
            }
            b'1' => {
                val <<= 1;
                val |= 1;
                bit_width += 1;
            }
            b'_' => (),
            _ => {
                return fail!("`{bits}` is not a valid binary number");
            }
        }
    }

    Ok(Value::BitVector(BitVector { val, bit_width }))
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::model::FunctionInvocation;
    use crate::sail::Sail;

    #[test]
    fn test_parse_operator_invocation() {
        let sail = Sail::new("operator <_u(a, 1)".to_owned()).unwrap();

        let got = sail.parser(0).expression().unwrap();

        let want = FunctionInvocation {
            name: "<_u".to_owned(),
            args: vec![Value::Symbol("a".to_owned()), Value::Integer(1)],
        };
        assert_eq!(got, Value::FunctionInvocation(want));
    }

    #[test]
    fn test_parse_parentheses() {
        let parse = |input: &str| {
            let sail = Sail::new(input.to_owned()).unwrap();

            sail.parser(0).expression().unwrap()
        };
        let call = |args| {
            let name = "f".to_owned();

            Value::FunctionInvocation(FunctionInvocation { name, args })
        };
        let a = || Value::Symbol("a".to_owned());

        assert_eq!(parse("()"), Value::Unit);
        assert_eq!(parse("( )"), Value::Unit);
        assert_eq!(parse("(a)"), a());
        assert_eq!(parse("((), a)"), Value::Tuple(vec![Value::Unit, a()]));
        assert_eq!(parse("f()"), call(vec![]));
        assert_eq!(parse("f(())"), call(vec![]));
        assert_eq!(parse("f(a)"), call(vec![a()]));
    }

    #[test]
    fn test_parse_concatenations() {
        let parse = |input: &str| {
            let sail = Sail::new(input.to_owned()).unwrap();
            let mut parser = sail.parser(0);
            let result = parser.expression().unwrap();

            // the whole input is consumed
            assert_eq!(*parser.peek(), Token::End, "input = {input:?}");

            result
        };
        let sym = |s: &str| Value::Symbol(s.to_owned());
        let strings = |v| Value::StringConcatenation(v);
        let bits = |v| Value::BinaryConcatenation(BinaryConcatenation(v));

        assert_eq!(parse("a"), sym("a"));
        assert_eq!(
            parse("a ^ b ^ c"),
            strings(vec![sym("a"), sym("b"), sym("c")])
        );
        assert_eq!(parse("a @ b @ c"), bits(vec![sym("a"), sym("b"), sym("c")]));
        assert_eq!(
            parse("a ^ b @ c"),
            bits(vec![strings(vec![sym("a"), sym("b")]), sym("c")])
        );
        assert_eq!(
            parse("a @ b ^ c"),
            bits(vec![sym("a"), strings(vec![sym("b"), sym("c")])])
        );
    }

    #[test]
    fn test_parse_if() {
        let sail = Sail::new("if f() then a else b @ c".to_owned()).unwrap();
        let mut parser = sail.parser(0);

        let got = parser.expression().unwrap();

        let call = Value::FunctionInvocation(FunctionInvocation {
            name: "f".to_owned(),
            args: vec![],
        });
        let sym = |s: &str| Value::Symbol(s.to_owned());
        let otherwise = Value::BinaryConcatenation(BinaryConcatenation(vec![sym("b"), sym("c")]));
        let want = Value::If(Box::new(call), Box::new(sym("a")), Box::new(otherwise));
        assert_eq!(got, want);
        assert_eq!(*parser.peek(), Token::End);
    }

    #[test]
    fn test_parse_booleans() {
        for (input, want) in [("true", true), ("false", false)] {
            let sail = Sail::new(input.to_owned()).unwrap();

            let got = sail.parser(0).expression().unwrap();

            assert_eq!(got, Value::Boolean(want));
        }
    }
}
