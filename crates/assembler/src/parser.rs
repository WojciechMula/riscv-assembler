use crate::Error;
use crate::bitvector::BitVector;
use crate::err;
use std::cell::Cell;

/// Parses a single operand.
pub struct Parser<'a> {
    original: &'a str,
    string: &'a str,
    /// The offset of `original` in the whole line, so that errors point at the line
    base: usize,
}

impl<'a> Parser<'a> {
    #[cfg(test)]
    pub fn of_text(text: &'a str) -> Self {
        Self::in_line(text, 0, text.len())
    }

    /// A parser of `line[start..end]`
    fn in_line(line: &'a str, start: usize, end: usize) -> Self {
        let operand = &line[start..end];

        Self {
            original: operand,
            string: operand,
            base: start,
        }
    }

    pub const fn column(&self) -> usize {
        self.base + self.original.len() - self.string.len()
    }

    pub const fn at_end(&self) -> bool {
        self.string.is_empty()
    }

    pub fn skip_ws(&mut self) {
        self.string = self.string.trim_start();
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

    pub fn expect_unsigned_immediate<const N: usize>(&mut self) -> crate::Result<BitVector<N>> {
        let s = self.expect_alpha_num()?;
        let v = parse_u64(s)?;
        let max = (1_u64 << N) - 1;
        if v <= max {
            Ok(BitVector::<N>::new(v as u32))
        } else {
            err!("{} exceedes 2^{N})", v)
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

    pub fn expect_signed_immediate<const N: usize>(&mut self) -> crate::Result<BitVector<N>> {
        let (positive, magnitude) = self.expect_i64()?;

        if positive {
            let max = (1_u64 << (N - 1)) - 1;
            if magnitude <= max {
                Ok(BitVector::<N>::new(magnitude as u32))
            } else {
                err!("{} exceedes 2^{}-1)", magnitude, N)
            }
        } else {
            let min = 1_u64 << (N - 1);
            if magnitude <= min {
                let v = -(magnitude as i64);

                Ok(BitVector::<N>::new(v as u32))
            } else {
                err!("-{} exceedes -2^{})", magnitude, N)
            }
        }
    }

    /// A signed immediate which can be left out: it's zero when the operand
    /// doesn't start with a number, as in `(x1)` for `0(x1)`.
    pub fn optional_signed<const N: usize>(&mut self) -> crate::Result<BitVector<N>> {
        if self.starts_a_number() {
            self.expect_signed_immediate::<N>()
        } else {
            Ok(BitVector::<N>::zero())
        }
    }

    pub fn optional_unsigned_nonzero<const N: usize>(&mut self) -> crate::Result<BitVector<N>> {
        if self.starts_a_number() {
            self.expect_unsigned_immediate::<N>()
        } else {
            Ok(BitVector::<N>::zero())
        }
    }

    fn starts_a_number(&self) -> bool {
        self.string
            .starts_with(|chr: char| chr.is_ascii_alphanumeric() || chr == '+' || chr == '-')
    }

    pub fn simm5_plus_1(&mut self) -> crate::Result<BitVector<5>> {
        let (positive, magnitude) = self.expect_i64()?;

        if positive {
            if magnitude > 16 {
                return err!("{magnitude}: expected number in range -15..16");
            }

            let v = (magnitude as i64) + 16;

            Ok(BitVector::<5>::new(v as u32))
        } else {
            if magnitude > 15 {
                return err!("-{magnitude}: expected number in range -15..16");
            }

            let v = -(magnitude as i64) + 16;

            Ok(BitVector::<5>::new(v as u32))
        }
    }
}

pub fn parse_u64(s: &str) -> crate::Result<u64> {
    let initial = s;
    let (s, radix) = determine_number_base(s);
    match u64::from_str_radix(s, radix) {
        Ok(v) => Ok(v),
        Err(_) => err!("'{initial}': expected an usigned number"),
    }
}

pub fn parse_i64(s: &str) -> crate::Result<i64> {
    let initial = s;
    let (positive, s) = if let Some(s) = s.strip_prefix('+') {
        (true, s)
    } else if let Some(s) = s.strip_prefix('-') {
        (false, s)
    } else {
        (true, s)
    };

    let (s, radix) = determine_number_base(s);
    match u64::from_str_radix(s, radix) {
        Ok(v) => {
            let pos_mag_max = i64::MAX as u64;
            let neg_mag_max = pos_mag_max + 1;

            if positive {
                if v > pos_mag_max {
                    err!("{initial}: overflow i64 range")
                } else {
                    Ok(v as i64)
                }
            } else {
                if v > neg_mag_max {
                    return err!("{initial}: overflow i64 range");
                }

                if v == neg_mag_max {
                    Ok(i64::MIN)
                } else {
                    Ok(-(v as i64))
                }
            }
        }
        Err(_) => err!("'{initial}': expected a signed number"),
    }
}

fn determine_number_base(s: &str) -> (&str, u32) {
    if let Some(s) = s.strip_prefix("0x") {
        (s, 16)
    } else if let Some(s) = s.strip_prefix("0b") {
        (s, 2)
    } else {
        (s, 10)
    }
}

// Classes of bytes, a table is faster than a chain of comparisons
const NAME: u8 = 0; // letters, digits and '.', which a mnemonic is made of
const OTHER: u8 = 1;
const SPACE: u8 = 2;
const COMMA: u8 = 3;
const COMMENT: u8 = 4;

const CLASSES: [u8; 256] = {
    let mut table = [OTHER; 256];
    let mut i = 0;
    while i < 256 {
        let b = i as u8;
        if b.is_ascii_alphanumeric() || b == b'.' {
            table[i] = NAME;
        } else if b.is_ascii_whitespace() {
            table[i] = SPACE;
        }
        i += 1;
    }
    table[b',' as usize] = COMMA;
    table[b'#' as usize] = COMMENT;

    table
};

/// The most operands any instruction has (`vsetvli` has six), the rest of them
/// is only counted.
const MAX_OPERANDS: usize = 8;

/// An instruction line split into the mnemonic and the operands:
///
/// ```text
/// mnemonic <spaces> operand [, operand]*  [# comment]
/// ```
///
/// An operand is trimmed, but its inner structure (like `4(x1)`) is left for
/// the parsers of the operands.
pub struct Operands<'a> {
    mnemonic: &'a str,
    line: &'a str,
    /// Start and end of the operands in the line
    spans: [(usize, usize); MAX_OPERANDS],
    count: usize,
    /// The end of the code: where the missing operands would be
    end: usize,
    /// How many operands the variant being tried parsed successfully
    parsed: Cell<usize>,
}

impl<'a> Operands<'a> {
    pub fn split(line: &'a str) -> Self {
        let bytes = line.as_bytes();
        let mut name_end = 0;
        while name_end < bytes.len() && CLASSES[bytes[name_end] as usize] == NAME {
            name_end += 1;
        }

        let mut result = Self {
            mnemonic: &line[..name_end],
            line,
            spans: [(0, 0); MAX_OPERANDS],
            count: 0,
            end: name_end,
            parsed: Cell::new(0),
        };

        // A single pass: the operand starts at its first character which is not a
        // space and ends after the last one, so the spaces around it are skipped.
        let mut start = usize::MAX;
        let mut last = 0;
        let mut i = name_end;
        while i < bytes.len() {
            match CLASSES[bytes[i] as usize] {
                COMMENT => break,
                COMMA => {
                    result.push(start, last, i);
                    start = usize::MAX;
                    result.end = i + 1;
                }
                SPACE => {}
                _ => {
                    if start == usize::MAX {
                        start = i;
                    }
                    last = i + 1;
                    result.end = last;
                }
            }

            i += 1;
        }

        // the last operand, unless there is nothing but spaces
        if start != usize::MAX || result.count > 0 {
            result.push(start, last, result.end);
        }

        result
    }

    /// Adds an operand: `start..last` is its text, `at` is its position if it's empty.
    fn push(&mut self, start: usize, last: usize, at: usize) {
        if self.count < MAX_OPERANDS {
            self.spans[self.count] = if start == usize::MAX {
                (at, at)
            } else {
                (start, last)
            };
        }
        self.count += 1;
    }

    pub const fn mnemonic(&self) -> &'a str {
        self.mnemonic
    }

    pub const fn len(&self) -> usize {
        self.count
    }

    /// The parser of the operand. A missing operand is empty, that's how
    /// optional operands are recognized.
    pub fn operand(&self, index: usize) -> Parser<'a> {
        let (start, end) = if index < self.count.min(MAX_OPERANDS) {
            self.spans[index]
        } else {
            (self.end, self.end)
        };

        Parser::in_line(self.line, start, end)
    }

    /// Checks that the operand was parsed to the end.
    pub fn finish(&self, parser: &Parser, index: usize) -> crate::Result<()> {
        if !parser.at_end() {
            return Err(Error::Generic(
                parser.column(),
                format!("unexpected `{}`", parser.string),
            ));
        }

        self.parsed.set(self.parsed.get().max(index + 1));

        Ok(())
    }

    /// Checks the number of operands: `min..=max` are accepted.
    pub fn expect_arity(&self, min: usize, max: usize) -> crate::Result<()> {
        if (min..=max).contains(&self.count) {
            Ok(())
        } else {
            Err(self.arity_error(arity_mask(min, max)))
        }
    }

    /// The error of a wrong number of operands, `accepted` has a bit per
    /// accepted number.
    fn arity_error(&self, accepted: u32) -> Error {
        let numbers: Vec<_> = (0..u32::BITS)
            .filter(|n| accepted & (1 << n) != 0)
            .map(|n| n as usize)
            .collect();

        let takes = match numbers[..] {
            [0] => "no operands".to_string(),
            [1] => "1 operand".to_string(),
            [n] => format!("{n} operands"),
            _ => {
                let (last, init) = numbers.split_last().expect("some number is accepted");
                let init: Vec<_> = init.iter().map(usize::to_string).collect();

                format!("{} or {last} operands", init.join(", "))
            }
        };

        let got = if self.count == 0 {
            "none".to_string()
        } else {
            self.count.to_string()
        };

        // too many operands: the first redundant one, otherwise the end of the line
        let column = match numbers.last() {
            Some(&max) if self.count > max && max < MAX_OPERANDS => self.spans[max].0,
            _ => self.end,
        };

        Error::Generic(
            column,
            format!("`{}` takes {takes}, got {got}", self.mnemonic),
        )
    }
}

fn arity_mask(min: usize, max: usize) -> u32 {
    (min..=max).fold(0, |mask, n| mask | (1 << n))
}

/// Tries the variants of an instruction one after another.
///
/// Only the variants which accept the number of operands are tried. When all of
/// them fail, the error of the variant which parsed the most operands is the
/// most helpful one: it is a missing extension or a wrong value instead of a
/// mismatch of the first operand.
pub struct Alternatives<'o, 'a> {
    operands: &'o Operands<'a>,
    /// The numbers of operands the variants accept
    accepted: u32,
    /// How many operands the variant parsed and its error
    furthest: Option<(usize, Error)>,
}

impl<'o, 'a> Alternatives<'o, 'a> {
    pub const fn new(operands: &'o Operands<'a>) -> Self {
        Self {
            operands,
            accepted: 0,
            furthest: None,
        }
    }

    /// Returns the result of the variant which takes from `min` to `max`
    /// operands, `None` when it doesn't apply or fails.
    pub fn attempt<T>(
        &mut self,
        min: usize,
        max: usize,
        variant: impl FnOnce() -> crate::Result<T>,
    ) -> Option<T> {
        self.accepted |= arity_mask(min, max);
        if !(min..=max).contains(&self.operands.len()) {
            return None;
        }

        self.operands.parsed.set(0);

        match variant() {
            Ok(value) => Some(value),
            Err(error) => {
                let reached = self.operands.parsed.get();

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
            None => Err(self.operands.arity_error(self.accepted)),
        }
    }
}

#[cfg(test)]
mod test_operands {
    use super::*;

    fn split(line: &str) -> (String, Vec<String>) {
        let ops = Operands::split(line);
        let operands = (0..ops.len())
            .map(|i| {
                let p = ops.operand(i);

                format!("{}@{}", p.string, p.column())
            })
            .collect();

        (ops.mnemonic().to_string(), operands)
    }

    #[test]
    fn test_split() {
        assert_eq!(split("nop"), ("nop".into(), vec![]));
        assert_eq!(split("nop   "), ("nop".into(), vec![]));
        assert_eq!(
            split("add x1, x2,x3"),
            (
                "add".into(),
                vec!["x1@4".into(), "x2@8".into(), "x3@11".into()]
            )
        );
        assert_eq!(
            split("lw  x1 ,  4(x2) "),
            ("lw".into(), vec!["x1@4".into(), "4(x2)@10".into()])
        );
        assert_eq!(split("fence.tso"), ("fence.tso".into(), vec![]));
        assert_eq!(split(""), ("".into(), vec![]));
    }

    #[test]
    fn test_split_comments_and_empty_operands() {
        assert_eq!(split("ret # x1, x2"), ("ret".into(), vec![]));
        assert_eq!(
            split("mv x1, x2 # swap, maybe"),
            ("mv".into(), vec!["x1@3".into(), "x2@7".into()])
        );
        assert_eq!(
            split("add x1, ,x3,"),
            (
                "add".into(),
                vec!["x1@4".into(), "@8".into(), "x3@9".into(), "@12".into()]
            )
        );
    }

    #[test]
    fn test_many_operands_are_counted() {
        let ops = Operands::split("x 1,2,3,4,5,6,7,8,9,10");

        assert_eq!(ops.len(), 10);
        assert_eq!(ops.operand(9).string, "");
    }

    fn message(result: crate::Result<()>) -> String {
        result.err().unwrap().to_string()
    }

    #[test]
    fn test_arity_messages() {
        let ops = Operands::split("add x1, x2");

        assert!(ops.expect_arity(2, 2).is_ok());
        assert_eq!(
            message(ops.expect_arity(3, 3)),
            "`add` takes 3 operands, got 2"
        );
        assert_eq!(
            message(ops.expect_arity(0, 0)),
            "`add` takes no operands, got 2"
        );
        assert_eq!(
            message(ops.expect_arity(1, 1)),
            "`add` takes 1 operand, got 2"
        );
        assert_eq!(
            message(ops.expect_arity(3, 5)),
            "`add` takes 3, 4 or 5 operands, got 2"
        );
        assert_eq!(
            message(Operands::split("nop").expect_arity(1, 2)),
            "`nop` takes 1 or 2 operands, got none"
        );
    }

    #[test]
    fn test_arity_error_column() {
        let column = |line: &str, min, max| {
            Operands::split(line)
                .expect_arity(min, max)
                .err()
                .unwrap()
                .column()
        };

        // the first redundant operand, or the end
        assert_eq!(column("add x1, x2, x3", 2, 2), Some(12));
        assert_eq!(column("add x1, x2 ", 3, 3), Some(10));
    }

    #[test]
    fn test_finish_requires_the_whole_operand() {
        let ops = Operands::split("lw x1, 4(x2)y");
        let mut parser = ops.operand(1);
        parser.expect("4(x2)").unwrap();

        assert_eq!(message(ops.finish(&parser, 1)), "unexpected `y`");
    }
}

#[cfg(test)]
mod test_alternatives {
    use super::*;

    fn run(line: &str) -> crate::Result<u32> {
        let ops = Operands::split(line);
        let mut alternatives = Alternatives::new(&ops);

        // `a, b` | `a, c` | `x` | `a, b, c`
        if let Some(code) = alternatives.attempt(2, 2, || {
            let mut p = ops.operand(0);
            p.expect("a")?;
            ops.finish(&p, 0)?;
            let mut p = ops.operand(1);
            p.expect("b")?;
            ops.finish(&p, 1)?;

            Ok(1)
        }) {
            return Ok(code);
        }
        if let Some(code) = alternatives.attempt(2, 2, || {
            let mut p = ops.operand(0);
            p.expect("a")?;
            ops.finish(&p, 0)?;
            let mut p = ops.operand(1);
            p.expect("c")?;
            ops.finish(&p, 1)?;

            Ok(2)
        }) {
            return Ok(code);
        }
        if let Some(code) = alternatives.attempt(1, 1, || {
            let mut p = ops.operand(0);
            p.expect("x")?;
            ops.finish(&p, 0)?;

            Ok(3)
        }) {
            return Ok(code);
        }

        alternatives.failure()
    }

    #[test]
    fn test_first_successful_variant_wins() {
        assert_eq!(run("m a, b").ok(), Some(1));
        assert_eq!(run("m a, c").ok(), Some(2));
        assert_eq!(run("m x").ok(), Some(3));
    }

    #[test]
    fn test_error_of_the_variant_which_parsed_more() {
        // both of the first variants parse `a`, the first one is reported
        let err = run("m a, z").err().unwrap();
        assert_eq!(err.to_string(), "expected 'b'");

        // only the third one takes one operand
        let err = run("m q").err().unwrap();
        assert_eq!(err.to_string(), "expected 'x'");
    }

    #[test]
    fn test_no_variant_takes_that_many_operands() {
        let err = run("m a, b, c").err().unwrap();

        assert_eq!(err.to_string(), "`m` takes 1 or 2 operands, got 3");
    }
}
