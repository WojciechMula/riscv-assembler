use crate::Error;
use crate::bitvector::BitVector;
use crate::err;

pub struct Parser<'a> {
    original: &'a str,
    string: &'a str,
}

pub struct ParserState {
    consumed: usize,
}

impl<'a> Parser<'a> {
    pub fn new(s: &'a str) -> Self {
        Self {
            original: s,
            string: s,
        }
    }

    pub const fn column(&self) -> usize {
        self.original.len() - self.string.len()
    }

    pub fn save(&self) -> ParserState {
        ParserState {
            consumed: self.original.len() - self.string.len(),
        }
    }

    pub fn restore(&mut self, s: ParserState) {
        self.string = &self.original[s.consumed..];
    }

    pub fn skip_ws(&mut self) {
        self.string = self.string.trim_start();
    }

    /// Checks that nothing but spaces is left. Comments are not recognized, they
    /// have to be removed before the line is assembled.
    pub fn expect_end(&mut self) -> crate::Result<()> {
        self.skip_ws();

        if self.string.is_empty() {
            Ok(())
        } else {
            Err(Error::Generic(
                self.column(),
                format!("unexpected `{}`", self.string),
            ))
        }
    }

    pub fn expect(&mut self, literal: &str) -> crate::Result<()> {
        match self.string.strip_prefix(literal) {
            Some(suffix) => {
                self.string = suffix;
                Ok(())
            }
            None => Err(Error::Expected(self.column(), literal.to_string())),
        }
    }

    /// A number equal to zero, such as `0`, `-0` or `0x0`.
    ///
    /// Nothing is consumed on failure, so that another variant of the
    /// instruction, which reads any number, gets further and reports the error.
    pub fn expect_zero(&mut self) -> crate::Result<()> {
        let state = self.save();

        match self.try_number() {
            Ok(Some(0)) => Ok(()),
            _ => {
                self.restore(state);

                Err(Error::Expected(self.column(), "0".to_string()))
            }
        }
    }

    pub fn expect_comma(&mut self) -> crate::Result<()> {
        self.skip_ws();
        self.expect(",")?;
        self.skip_ws();

        Ok(())
    }

    pub fn try_consume(&mut self, prefix: &str) -> bool {
        match self.string.strip_prefix(prefix) {
            Some(suffix) => {
                self.string = suffix;
                true
            }
            None => false,
        }
    }

    pub fn expect_label(&mut self) -> crate::Result<&str> {
        let s = match self
            .string
            .char_indices()
            .find(|(_, chr)| !(chr.is_ascii_alphanumeric() || *chr == '_'))
        {
            Some((index, _)) => {
                let (ident, rest) = self.string.split_at(index);
                self.string = rest;

                ident
            }
            None => {
                let res = self.string;
                self.string = "";

                res
            }
        };

        if s.is_empty() {
            err!("expected a label")
        } else {
            Ok(s)
        }
    }

    pub fn expect_alpha_num(&mut self) -> crate::Result<&str> {
        let s = match self
            .string
            .char_indices()
            .find(|(_, chr)| !chr.is_ascii_alphanumeric())
        {
            Some((index, _)) => {
                let (ident, rest) = self.string.split_at(index);
                self.string = rest;

                ident
            }
            None => {
                let res = self.string;
                self.string = "";

                res
            }
        };

        if s.is_empty() {
            err!("expected an alpha-numeric string")
        } else {
            Ok(s)
        }
    }

    pub fn consume_instruction(&mut self) -> &str {
        match self
            .string
            .char_indices()
            .find(|(_, chr)| !(chr.is_ascii_alphanumeric() || *chr == '.'))
        {
            Some((index, _)) => {
                let (ident, rest) = self.string.split_at(index);
                self.string = rest.trim_start();

                ident
            }
            None => {
                let res = self.string;
                self.string = "";

                res
            }
        }
    }

    pub fn expect_unsigned_immediate<const N: usize>(&mut self) -> crate::Result<BitVector<N>> {
        let s = self.expect_alpha_num()?;
        let v = parse_u64(s)?;
        let max = (1_u64 << N) - 1;
        if v <= max {
            Ok(BitVector::<N>::new(v as u32))
        } else {
            err!("{v} is outside the range 0..{max}")
        }
    }

    fn expect_i64(&mut self) -> crate::Result<(bool, u64)> {
        let (s, positive) = if let Some(suffix) = self.string.strip_prefix("+") {
            (suffix, true)
        } else if let Some(suffix) = self.string.strip_prefix("-") {
            (suffix, false)
        } else {
            (self.string, true)
        };

        self.string = s;
        let s = self.expect_alpha_num()?;
        let v = parse_u64(s)?;

        Ok((positive, v))
    }

    /// Parses a number if the input starts with a sign or a decimal digit (which
    /// covers the `0x` and `0b` prefixes too), otherwise returns `None`.
    pub fn try_number(&mut self) -> crate::Result<Option<i64>> {
        if !self.starts_like_number() {
            return Ok(None);
        }

        let (positive, magnitude) = self.expect_i64()?;
        let magnitude = i64::try_from(magnitude)
            .map_err(|_| Error::Generic(self.column(), format!("{magnitude} is too large")))?;

        Ok(Some(if positive { magnitude } else { -magnitude }))
    }

    pub fn expect_signed_immediate<const N: usize>(&mut self) -> crate::Result<BitVector<N>> {
        let (positive, magnitude) = self.expect_i64()?;

        // the largest magnitudes of a positive and of a negative number
        let max = (1_u64 << (N - 1)) - 1;
        let min = max + 1;

        let (limit, sign) = if positive { (max, "") } else { (min, "-") };
        if magnitude > limit {
            return err!("{sign}{magnitude} is outside the range -{min}..{max}");
        }

        let v = if positive {
            magnitude as i64
        } else {
            -(magnitude as i64)
        };

        Ok(BitVector::<N>::new_safe(v as u32))
    }

    /// A number which is either signed or unsigned, e.g. -2^19..2^20-1 for N=20.
    pub fn expect_signed_or_unsigned_immediate<const N: usize>(
        &mut self,
    ) -> crate::Result<BitVector<N>> {
        let (positive, magnitude) = self.expect_i64()?;

        let min = 1_u64 << (N - 1);
        let max = (1_u64 << N) - 1;

        let (limit, sign) = if positive { (max, "") } else { (min, "-") };
        if magnitude > limit {
            return err!("{sign}{magnitude} is outside the range -{min}..{max}");
        }

        let v = if positive {
            magnitude as i64
        } else {
            -(magnitude as i64)
        };

        Ok(BitVector::<N>::new_safe(v as u32))
    }

    /// If the input starts like a number, then it has to be a valid one, errors
    /// are not hidden. Anything else means that the number was left out.
    fn starts_like_number(&self) -> bool {
        self.string
            .starts_with(|c: char| c == '+' || c == '-' || c.is_ascii_digit())
    }

    pub fn optional_signed<const N: usize>(&mut self) -> crate::Result<BitVector<N>> {
        if self.starts_like_number() {
            self.expect_signed_immediate::<N>()
        } else {
            Ok(BitVector::<N>::zero())
        }
    }

    pub fn optional_unsigned_nonzero<const N: usize>(&mut self) -> crate::Result<BitVector<N>> {
        if self.starts_like_number() {
            self.expect_unsigned_immediate::<N>()
        } else {
            Ok(BitVector::<N>::zero())
        }
    }

    /// A number in range -15..16, which is encoded as the number minus 1.
    pub fn simm5_plus_1(&mut self) -> crate::Result<BitVector<5>> {
        let (positive, magnitude) = self.expect_i64()?;

        let (limit, sign) = if positive { (16, "") } else { (15, "-") };
        if magnitude > limit {
            return err!("{sign}{magnitude}: expected number in range -15..16");
        }

        let v = if positive {
            magnitude as i64
        } else {
            -(magnitude as i64)
        };

        Ok(BitVector::<5>::new_safe((v - 1) as u32))
    }
}

pub fn parse_u64(s: &str) -> crate::Result<u64> {
    let initial = s;
    let (s, radix) = determine_number_base(s);
    match u64::from_str_radix(s, radix) {
        Ok(v) => Ok(v),
        Err(_) => err!("'{initial}': expected a number"),
    }
}

/// The bases are written as for GNU as: `0x` or `0X` for hexadecimal, `0b` or
/// `0B` for binary and a leading zero for octal numbers.
fn determine_number_base(s: &str) -> (&str, u32) {
    match s.as_bytes() {
        [b'0', b'x' | b'X', ..] => (&s[2..], 16),
        [b'0', b'b' | b'B', ..] => (&s[2..], 2),
        [b'0', _, ..] => (&s[1..], 8),
        _ => (s, 10),
    }
}

/// Tries the variants of an instruction one after another.
///
/// When all of them fail, the error of the variant which got furthest into the
/// input is the most helpful one: it is a missing extension or a wrong value
/// instead of a syntax error on the first character.
#[derive(Default)]
pub struct Alternatives {
    /// How far the variant got and its error
    furthest: Option<(usize, Error)>,
}

impl Alternatives {
    /// Returns the result of the variant, or `None` after restoring the parser. The
    /// variant has to consume the whole input.
    pub fn attempt<T>(
        &mut self,
        parser: &mut Parser,
        variant: impl FnOnce(&mut Parser) -> crate::Result<T>,
    ) -> Option<T> {
        let state = parser.save();

        // A variant which stops early (e.g. `fence`, when `fence rw, rw` was given)
        // is not a match: its leftover would hide the error of the longer variant.
        let result = variant(parser).and_then(|value| parser.expect_end().map(|_| value));

        match result {
            Ok(value) => Some(value),
            Err(error) => {
                let reached = parser.column();
                parser.restore(state);

                // on a tie the first variant wins
                if self
                    .furthest
                    .as_ref()
                    .is_none_or(|(best, _)| reached > *best)
                {
                    self.furthest = Some((reached, error));
                }

                None
            }
        }
    }

    /// The error to return when no variant succeeded.
    pub fn failure<T>(self) -> crate::Result<T> {
        match self.furthest {
            Some((_, error)) => Err(error),
            None => err!("invalid syntax"),
        }
    }
}

#[cfg(test)]
mod test_alternatives {
    use super::*;

    fn expect_a_then_b(parser: &mut Parser) -> crate::Result<u32> {
        parser.expect("a")?;
        parser.expect("b")?;

        Ok(1)
    }

    fn expect_a_then_c(parser: &mut Parser) -> crate::Result<u32> {
        parser.expect("a")?;
        parser.expect("c")?;

        Ok(2)
    }

    fn expect_x(parser: &mut Parser) -> crate::Result<u32> {
        parser.expect("x")?;

        Ok(3)
    }

    fn run(input: &str) -> crate::Result<u32> {
        let mut parser = Parser::new(input);
        let mut alternatives = Alternatives::default();

        for variant in [expect_x, expect_a_then_b, expect_a_then_c] {
            if let Some(value) = alternatives.attempt(&mut parser, variant) {
                return Ok(value);
            }
        }

        alternatives.failure()
    }

    #[test]
    fn test_first_successful_variant_wins() {
        assert_eq!(run("ab").ok().unwrap(), 1);
        assert_eq!(run("ac").ok().unwrap(), 2);
        assert_eq!(run("x").ok().unwrap(), 3);
    }

    #[test]
    fn test_error_of_the_furthest_variant() {
        // `a` is read by two variants, the first one of them reports `b`
        let err = run("az").err().unwrap();
        assert_eq!(err.to_string(), "expected 'b'");

        // nothing matches, so the first variant reports
        let err = run("q").err().unwrap();
        assert_eq!(err.to_string(), "expected 'x'");
    }

    #[test]
    fn test_no_variants() {
        let alternatives = Alternatives::default();

        assert_eq!(
            alternatives.failure::<u32>().err().unwrap().to_string(),
            "invalid syntax"
        );
    }
}

#[cfg(test)]
mod test_end {
    use super::*;

    fn end_of(input: &str, consume: &str) -> Option<String> {
        let mut parser = Parser::new(input);
        parser.expect(consume).unwrap();

        parser.expect_end().err().map(|e| e.to_string())
    }

    #[test]
    fn test_expect_end() {
        assert_eq!(end_of("x1", "x1"), None);
        assert_eq!(end_of("x1  ", "x1"), None);
        assert_eq!(end_of("x1 # c", "x1"), Some("unexpected `# c`".into()));
        assert_eq!(end_of("x1 x2", "x1"), Some("unexpected `x2`".into()));
        assert_eq!(end_of("x1, x2", "x1"), Some("unexpected `, x2`".into()));
    }

    #[test]
    fn test_column_of_junk() {
        let mut parser = Parser::new("add x1 junk");
        parser.expect("add x1").unwrap();

        assert_eq!(parser.expect_end().err().unwrap().column(), Some(7));
    }
}
