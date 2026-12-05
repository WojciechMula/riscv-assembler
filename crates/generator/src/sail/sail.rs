use super::Parser;
use super::Token;
use super::index::Definitions;
use super::index::Index;
use super::utils::error_at;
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

pub struct Sail {
    pub input: String,
    pub tokens: Vec<(Token, Span)>,
    pub index: Index,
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

    pub fn parser<'a>(&'a self, offset: usize) -> Parser<'a> {
        Parser::new(&self.tokens, offset)
    }

    /// Parses the definition of `name`.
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

        parse(&mut p).map_err(|err| self.error(&p, err.to_string()))
    }

    pub fn get_enum(&self, name: &str) -> crate::Result<Enum> {
        self.parse_definition(&self.index.enums, "enum", name, Enum::parse)
    }

    pub fn get_struct(&self, name: &str) -> crate::Result<StructSignature> {
        self.parse_definition(
            &self.index.structs,
            "structure",
            name,
            StructSignature::parse,
        )
    }

    pub fn get_union(&self, name: &str) -> crate::Result<Union> {
        self.parse_definition(&self.index.unions, "union", name, Union::parse)
    }

    pub fn get_alias(&self, name: &str) -> crate::Result<Type> {
        self.parse_definition(&self.index.aliases, "alias", name, |p| {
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

        self.parse_definition(&self.index.mappings, "mapping", name, |p| {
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
        self.parse_definition(
            &self.index.vals,
            "signature for",
            name,
            MappingSignature::parse,
        )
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
    fn test_unrecognized_input() {
        let Err(err) = Sail::new("first\nsecond ` third".to_owned()) else {
            panic!("expected an error");
        };

        assert_eq!(err.to_string(), "line 2: unrecognized input ```");
    }
}
