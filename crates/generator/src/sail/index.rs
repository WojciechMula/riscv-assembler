//! Splits a token stream into top-level definitions.
//!
//! A definition starts with a keyword placed outside of any brackets and extends
//! up to the next definition. The layout of the source code doesn't matter.
//!
//! Only the kinds of definitions known here end the previous definition. A kind
//! which isn't known becomes a part of the preceding definition, then the parser
//! of that definition reports it as unexpected input, see `Sail::parse_definition`.
//! In the current dump all other words at the beginning of a line continue
//! the previous definition, such as `and` of a group of functions.

use super::Token;
use super::utils::error_at;
use logos::Span;
use std::collections::BTreeMap;
use std::ops::Range;

/// Maps a name to the tokens of its definition, starting at the name itself.
pub type Definitions = BTreeMap<String, Range<usize>>;

#[derive(Default)]
pub struct Index {
    pub vals: Definitions,
    pub functions: Definitions,
    pub mappings: Definitions,
    pub enums: Definitions,
    pub unions: Definitions,
    pub structs: Definitions,
    pub aliases: Definitions,
}

impl Index {
    pub fn new(input: &str, tokens: &[(Token, Span)]) -> crate::Result<Self> {
        let mut result = Self::default();

        for (start, end) in split(tokens) {
            result.add(input, &tokens[..end], start)?;
        }

        Ok(result)
    }

    /// Records the definition which starts with the keyword `tokens[start]`.
    fn add(&mut self, input: &str, tokens: &[(Token, Span)], start: usize) -> crate::Result<()> {
        let (definitions, kind) = match tokens[start].0 {
            Token::Val => (&mut self.vals, "val"),
            Token::Function => (&mut self.functions, "function"),
            Token::Mapping => (&mut self.mappings, "mapping"),
            Token::Enum => (&mut self.enums, "enum"),
            Token::Union => (&mut self.unions, "union"),
            Token::Struct => (&mut self.structs, "struct"),
            Token::Type => (&mut self.aliases, "type"),
            // other definitions are not needed
            _ => return Ok(()),
        };

        // names of operators, such as `val operator <_s`, follow an extra keyword
        let mut pos = start + 1;
        if matches!(tokens.get(pos), Some((Token::Operator, _))) {
            pos += 1;
        }

        // symbolic operators, such as `==`, are not needed
        let Some((Token::Identifier(name), span)) = tokens.get(pos) else {
            return Ok(());
        };

        if name == "clause" {
            let msg = format!("scattered {kind} definitions are not supported");

            return Err(error_at(input, span, &msg));
        }

        if definitions
            .insert(name.clone(), pos..tokens.len())
            .is_some()
        {
            let msg = format!("{kind} `{name}` defined twice");

            return Err(error_at(input, span, &msg));
        }

        Ok(())
    }
}

/// Returns the token ranges of all top-level definitions.
fn split(tokens: &[(Token, Span)]) -> Vec<(usize, usize)> {
    let mut starts = Vec::new();
    let mut level = 0_usize;

    for (pos, (token, _)) in tokens.iter().enumerate() {
        match token {
            Token::OpenParen | Token::OpenCurlyParen | Token::OpenSquareParen => level += 1,
            Token::CloseParen | Token::CloseCurlyParen | Token::CloseSquareParen => {
                // tests parse fragments, which may start with a closing bracket
                level = level.saturating_sub(1)
            }
            _ if level == 0 && starts_definition(&tokens[pos..]) => starts.push(pos),
            _ => (),
        }
    }

    let ends = starts.iter().skip(1).copied().chain([tokens.len()]);

    starts.iter().copied().zip(ends).collect()
}

fn starts_definition(tokens: &[(Token, Span)]) -> bool {
    let get = |n: usize| tokens.get(n).map(|(token, _)| token);
    let named = matches!(
        get(1),
        Some(Token::Identifier(_) | Token::Operator | Token::Number(_))
    );

    match get(0) {
        Some(Token::Function) => true,
        Some(Token::Val | Token::Mapping | Token::Enum | Token::Union | Token::Type) => named,
        // `struct name { ... }` is an expression creating a structure
        Some(Token::Struct) => named && !matches!(get(2), Some(Token::OpenCurlyParen)),
        // directives, such as `$include_start`
        Some(Token::Dollar) => named,
        // these are not keywords of the lexer; `register(...)` is also a type
        Some(Token::Identifier(ident)) => match ident.as_str() {
            "register"
            | "overload"
            | "let"
            | "default"
            | "infix"
            | "infixl"
            | "infixr"
            | "newtype"
            | "bitfield"
            | "outcome"
            | "instantiation"
            | "scattered"
            | "termination_measure" => named,
            // modifiers and definitions which are not followed by a name
            "private" | "constraint" => true,
            _ => false,
        },
        _ => false,
    }
}

#[cfg(test)]
mod test {
    use crate::sail::Sail;

    fn names(definitions: &super::Definitions) -> Vec<&str> {
        definitions.keys().map(String::as_str).collect()
    }

    #[test]
    fn test_index() {
        let code = r#"
            val operator <_s : (bits(8), bits(8)) -> bool
            val f : forall ('a : Type). register('a) -> 'a
            function g() = struct s { a = 1 }
            struct s = { a : bits(1) }
            private enum e = {A}
            union u = { B : unit }
            type t = bits(2)
            mapping m = { A <-> struct s { a = 0b1 } }
        "#;
        let sail = Sail::new(code.to_owned()).unwrap();

        assert_eq!(names(&sail.index.vals), ["<_s", "f"]);
        assert_eq!(names(&sail.index.structs), ["s"]);
        assert_eq!(names(&sail.index.enums), ["e"]);
        assert_eq!(names(&sail.index.unions), ["u"]);
        assert_eq!(names(&sail.index.aliases), ["t"]);
        assert_eq!(names(&sail.index.mappings), ["m"]);
        assert!(sail.get_struct("s").is_ok());
    }

    #[test]
    fn test_definition_is_followed_by_other_ones() {
        let followers = [
            "private val f : unit -> unit",
            "$include_start \"file.sail\"",
            "newtype n = bits(1)",
            "constraint 'n > 0",
            "termination_measure f x = x",
        ];

        for follower in followers {
            let sail = Sail::new(format!("type t = bits(1)\n{follower}")).unwrap();

            assert!(sail.get_alias("t").is_ok(), "follower = {follower:?}");
        }
    }

    #[test]
    fn test_unknown_definition_is_reported() {
        let cases = [
            ("type t = bits(1)", "get_alias"),
            ("enum t = {A}", "get_enum"),
            ("union t = { B : unit }", "get_union"),
        ];

        for (definition, getter) in cases {
            let code = format!("{definition}\nfrobnicate x = 1");
            let sail = Sail::new(code).unwrap();

            let err = match getter {
                "get_alias" => sail.get_alias("t").map(|_| ()),
                "get_enum" => sail.get_enum("t").map(|_| ()),
                _ => sail.get_union("t").map(|_| ()),
            }
            .unwrap_err();

            assert!(
                err.to_string().contains("frobnicate"),
                "{definition}: {err}"
            );
        }
    }

    #[test]
    fn test_parser_stops_at_the_end_of_definition() {
        // the missing right hand side must not be taken from the next line
        let code = r#"
            type t =
            register r : bits(1)
        "#;
        let sail = Sail::new(code.to_owned()).unwrap();

        assert!(sail.get_alias("t").is_err());
    }

    #[test]
    fn test_invalid_input() {
        let cases = [
            (
                "type t = int\ntype t = int",
                "line 2: type `t` defined twice",
            ),
            (
                "mapping clause m = A <-> B",
                "line 1: scattered mapping definitions are not supported",
            ),
        ];

        for (input, want) in cases {
            let Err(err) = Sail::new(input.to_owned()) else {
                panic!("expected an error for {input:?}");
            };

            assert_eq!(err.to_string(), want, "input = {input:?}");
        }
    }
}
