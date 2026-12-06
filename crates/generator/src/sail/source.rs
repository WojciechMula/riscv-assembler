use super::Parser;
use super::Token;
use super::index::Definitions;
use super::index::Index;
use super::utils::error_at;
use crate::err;
use crate::model::Enum;
use crate::model::Mapping;
use crate::model::MappingSignature;
use crate::model::StructSignature;
use crate::model::Type;
use crate::model::Union;
use crate::model::Value;
use logos::Logos;
use logos::Span;

pub struct Sail {
    input: String,
    tokens: Vec<(Token, Span)>,
    pub(super) index: Index,
}

impl Sail {
    pub fn new(s: String) -> crate::Result<Self> {
        let mut tokens = Vec::new();
        for (token, span) in Token::lexer(&s).spanned() {
            let Ok(token) = token else {
                let msg = format!("unrecognized input `{}`", &s[span.clone()]);

                return Err(error_at(&s, &span, &msg));
            };

            tokens.push((token, span));
        }

        let index = Index::new(&s, &tokens)?;

        Ok(Self {
            input: s,
            tokens,
            index,
        })
    }

    #[cfg(test)]
    pub fn parser<'a>(&'a self, offset: usize) -> Parser<'a> {
        Parser::new(&self.tokens, offset)
    }

    /// Parses the definition of `name`, the whole definition must be consumed.
    ///
    /// The result is not cached: the generator asks for about 800 definitions
    /// and parses them 5400 times in total, which takes 14 ms of the 360 ms
    /// of the whole run.
    /// All errors refer to the line of Sail code where parsing stopped.
    fn parse_definition<T>(
        &self,
        definitions: &Definitions,
        kind: &str,
        name: &str,
        parse: impl FnOnce(&mut Parser) -> crate::Result<T>,
    ) -> crate::Result<T> {
        let Some(range) = definitions.get(name) else {
            return err!("{kind} `{name}` not found");
        };

        // the parser must not go past the end of the definition
        let mut p = Parser::new(&self.tokens[..range.end], range.start);

        let result = parse(&mut p).and_then(|result| {
            if *p.peek() != Token::End {
                fail!("unexpected {:?}", p.peek())
            } else {
                Ok(result)
            }
        });

        result.map_err(|err| {
            // a definition has at least its name
            let (_, span) = &self.tokens[p.position().min(range.end - 1)];

            error_at(&self.input, span, &format!("{kind} `{name}`: {err}"))
        })
    }

    /// Returns the clauses of a function defined by pattern matching on a label:
    ///
    /// ```text
    /// function name Label_A = expression
    /// and name Label_B = expression
    /// ```
    pub fn get_function_clauses(&self, name: &str) -> crate::Result<Vec<(String, Value)>> {
        self.parse_definition(&self.index.functions, "function", name, |p| {
            let mut clauses = Vec::new();

            loop {
                p.word(name)?;
                let label = p.identifier()?;
                p.expect(Token::Equals)?;
                clauses.push((label, p.expression()?));

                if *p.peek() == Token::End {
                    return Ok(clauses);
                }
                p.word("and")?;
            }
        })
    }

    pub fn get_enum(&self, name: &str) -> crate::Result<Enum> {
        self.parse_definition(&self.index.enums, "enum", name, |p| p.enumeration())
    }

    pub fn get_struct(&self, name: &str) -> crate::Result<StructSignature> {
        self.parse_definition(&self.index.structs, "struct", name, |p| {
            p.struct_signature()
        })
    }

    pub fn get_union(&self, name: &str) -> crate::Result<Union> {
        self.parse_definition(&self.index.unions, "union", name, |p| p.union())
    }

    pub fn get_alias(&self, name: &str) -> crate::Result<Type> {
        self.parse_definition(&self.index.aliases, "type", name, |p| {
            // syntax:
            //
            // type alias_name = type
            //
            // The parser points at the alias_name
            let _ = p.identifier()?;
            p.expect(Token::Equals)?;

            p.ty()
        })
    }

    /// Returns the mapping as it's written, without any expansion.
    pub fn mapping(&self, name: &str) -> crate::Result<Mapping> {
        let sig = self.mapping_signature(name)?;

        self.parse_definition(&self.index.mappings, "mapping", name, |p| p.mapping(sig))
    }

    pub fn mapping_signature(&self, name: &str) -> crate::Result<MappingSignature> {
        self.parse_definition(&self.index.vals, "val", name, |p| p.mapping_signature())
    }

    pub fn mapping_names(&self) -> impl Iterator<Item = &str> {
        self.index.mappings.keys().map(String::as_str)
    }

    pub fn is_mapping(&self, name: &str) -> bool {
        self.index.mappings.contains_key(name)
    }

    pub fn what_is(&self, name: &str) -> IdentifierKind {
        if self.is_mapping(name) {
            return IdentifierKind::Mapping;
        }

        if self.index.enums.contains_key(name) {
            return IdentifierKind::Enum;
        }

        if self.index.structs.contains_key(name) {
            return IdentifierKind::Struct;
        }

        if self.index.aliases.contains_key(name) {
            return IdentifierKind::Alias;
        }

        IdentifierKind::Other
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum IdentifierKind {
    Mapping,
    Enum,
    Struct,
    Alias,
    Other,
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_partially_parsed_definition() {
        let sail = Sail::new("type t = bits(1) -> bits(2)".to_owned()).unwrap();

        let err = sail.get_alias("t").unwrap_err();

        assert_eq!(err.to_string(), "line 1: type `t`: unexpected ForwardArrow");
    }

    #[test]
    fn test_parse_error_location() {
        let sail = Sail::new("\nenum e = {\n  A,\n  1\n}".to_owned()).unwrap();

        let err = sail.get_enum("e").unwrap_err();

        assert_eq!(
            err.to_string(),
            "line 4: enum `e`: expected identifier, got Number(1)"
        );
    }

    #[test]
    fn test_unrecognized_input() {
        let Err(err) = Sail::new("first\nsecond ` third".to_owned()) else {
            panic!("expected an error");
        };

        assert_eq!(err.to_string(), "line 2: unrecognized input ```");
    }

    #[test]
    fn test_function_clauses() {
        let code = r#"
            val f : e -> bool
            $[complete]
            function f A = true
            and f B = and_bool(g(A), if h() then x else y)
            and f C = not(g(B))
            val other : int
        "#;
        let sail = Sail::new(code.to_owned()).unwrap();

        let clauses = sail.get_function_clauses("f").unwrap();

        let labels: Vec<_> = clauses.iter().map(|(label, _)| label.as_str()).collect();
        assert_eq!(labels, ["A", "B", "C"]);
        assert_eq!(clauses[0].1, Value::Boolean(true));
        assert!(matches!(&clauses[1].1, Value::FunctionInvocation(_)));

        assert!(sail.get_function_clauses("g").is_err());
    }
}
