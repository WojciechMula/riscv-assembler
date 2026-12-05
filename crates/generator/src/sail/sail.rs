use super::Parser;
use super::Token;
use super::utils::find_line;
use crate::err;
use crate::model::BinaryMapping;
use crate::model::Enum;
use crate::model::ExpandMapping;
use crate::model::Mapping;
use crate::model::MappingSignature;
use crate::model::StringMapping;
use crate::model::StructSignature;
use crate::model::Type;
use crate::model::Union;
use log::error;
use logos::Logos;
use logos::Span;
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Sail {
    pub input: String,
    pub tokens: Vec<(Token, Span)>,
    pub vals: BTreeMap<String, usize>,
    pub mappings: BTreeMap<String, usize>,
    pub enums: BTreeMap<String, usize>,
    pub unions: BTreeMap<String, usize>,
    pub structs: BTreeMap<String, usize>,
    pub aliases: BTreeMap<String, usize>,
}

impl Sail {
    pub fn new(s: String) -> crate::Result<Self> {
        let mut res = Self {
            input: s,
            ..Self::default()
        };

        let lex = Token::lexer(&res.input).spanned();
        let mut prev = Token::None;
        for (token, span) in lex {
            let Ok(token) = token else {
                return Err(lex_error(&res.input, span));
            };

            // `operator <_s` and similar definitions are not needed, drop the keyword
            if matches!(token, Token::Operator) {
                continue;
            }

            if let Token::Identifier(ident) = &token {
                let index = match prev {
                    Token::Val => Some(&mut res.vals),
                    Token::Mapping => Some(&mut res.mappings),
                    Token::Enum => Some(&mut res.enums),
                    Token::Union => Some(&mut res.unions),
                    // only the first definition of a structure counts
                    Token::Struct if !res.structs.contains_key(ident) => Some(&mut res.structs),
                    Token::Type => Some(&mut res.aliases),
                    _ => None,
                };

                if let Some(index) = index {
                    index.insert(ident.clone(), res.tokens.len());
                }
            }

            prev = token.clone();
            res.tokens.push((token, span));
        }

        Ok(res)
    }

    pub fn parser<'a>(&'a self, offset: usize) -> Parser<'a> {
        Parser::new(&self.tokens, offset)
    }

    /// Parses the definition of `name`, whose offset is stored in `index`.
    fn parse_definition<T>(
        &self,
        index: &BTreeMap<String, usize>,
        kind: &str,
        name: &str,
        parse: impl FnOnce(&mut Parser) -> crate::Result<T>,
    ) -> crate::Result<T> {
        let Some(offset) = index.get(name) else {
            return err!("{kind} `{name}` not found");
        };

        let mut p = self.parser(*offset);

        parse(&mut p).map_err(|err| self.error(&p, err.to_string()))
    }

    pub fn get_enum(&self, name: &str) -> crate::Result<Enum> {
        self.parse_definition(&self.enums, "enum", name, Enum::parse)
    }

    pub fn get_struct(&self, name: &str) -> crate::Result<StructSignature> {
        self.parse_definition(&self.structs, "structure", name, StructSignature::parse)
    }

    pub fn get_union(&self, name: &str) -> crate::Result<Union> {
        self.parse_definition(&self.unions, "union", name, Union::parse)
    }

    pub fn get_alias(&self, name: &str) -> crate::Result<Type> {
        self.parse_definition(&self.aliases, "alias", name, |p| {
            // syntax:
            //
            // type alias_name = type
            //
            // The parser points at the alias_name
            let _ = p.identifier()?;
            p.expect(Token::Equals)?;

            Type::parse(p)
        })
    }

    pub fn mapping(&self, name: &str) -> crate::Result<Mapping> {
        self.mapping_aux(name, ExpandMapping::BitVector)
    }

    pub fn mapping_raw(&self, name: &str) -> crate::Result<Mapping> {
        self.mapping_aux(name, ExpandMapping::None)
    }

    pub fn binary_mapping(&self, name: &str) -> crate::Result<BinaryMapping> {
        self.mapping(name)?.try_into()
    }

    pub fn string_mapping(&self, name: &str) -> crate::Result<StringMapping> {
        self.mapping(name)?.try_into()
    }

    pub fn string_mapping_raw(&self, name: &str) -> crate::Result<StringMapping> {
        self.mapping_raw(name)?.try_into()
    }

    fn mapping_aux(&self, name: &str, exp: ExpandMapping) -> crate::Result<Mapping> {
        let sig = self.mapping_signature(name)?;

        self.parse_definition(&self.mappings, "mapping", name, |p| {
            Mapping::parse(p, sig, exp)
        })
    }

    fn error(&self, parser: &Parser, msg: String) -> crate::Error {
        let Some(range) = parser.current_pos() else {
            return msg.into();
        };

        let Some(res) = find_line(&self.input, range.start) else {
            return msg.into();
        };

        error!("line {}: {}", res.lineno, res.line);

        let space = " ".repeat(range.start - res.offset);
        let underline = "^".repeat(range.end - range.start);
        error!("line {}: {}{}", res.lineno, space, underline);
        error!("line {}: {}", res.lineno, msg);

        msg.into()
    }

    pub fn mapping_signature(&self, name: &str) -> crate::Result<MappingSignature> {
        self.parse_definition(&self.vals, "signature for", name, MappingSignature::parse)
    }

    pub fn is_mapping(&self, name: &str) -> bool {
        self.mappings.contains_key(name)
    }

    pub fn what_is(&self, name: &str) -> IdentifierKind {
        if self.is_mapping(name) {
            return IdentifierKind::Mapping;
        }

        if self.enums.contains_key(name) {
            return IdentifierKind::Enum;
        }

        if self.structs.contains_key(name) {
            return IdentifierKind::Struct;
        }

        if self.aliases.contains_key(name) {
            return IdentifierKind::Alias;
        }

        IdentifierKind::Other
    }
}

fn lex_error(input: &str, span: Span) -> crate::Error {
    let text = &input[span.clone()];
    let lineno = input[..span.start].matches('\n').count() + 1;

    format!("line {lineno}: unrecognized input `{text}`").into()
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
    fn test_unrecognized_input() {
        let Err(err) = Sail::new("first\nsecond ` third".to_owned()) else {
            panic!("expected an error");
        };

        assert_eq!(err.to_string(), "line 2: unrecognized input ```");
    }
}
