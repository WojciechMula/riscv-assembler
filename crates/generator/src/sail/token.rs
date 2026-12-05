use logos::Lexer;
use logos::Logos;
use logos::Skip;

#[derive(Debug, PartialEq, Clone, Hash, Eq, Logos, Default)]
#[logos(skip r"[ \t\n\f]+")]
#[logos(skip(r"//[^\n]*", allow_greedy = true))]
pub enum Token {
    #[default]
    None,

    #[token("val")]
    Val,

    #[token("function")]
    Function,

    #[token("mapping")]
    Mapping,

    #[token("enum")]
    Enum,

    #[token("union")]
    Union,

    #[token("struct")]
    Struct,

    #[token("type")]
    Type,

    #[token("operator")]
    Operator,

    #[token("forwards")]
    Forwards,

    #[token("backwards")]
    Backwards,

    #[token("if", priority = 10)]
    If,

    #[token("unit")]
    #[token("()")]
    Unit,

    #[token("true")]
    True,

    #[token("false")]
    False,

    #[token("_", priority = 10)]
    Placeholder,

    #[token(".")]
    Dot,

    #[token("..")]
    RangeSeparator,

    #[token("!")]
    Exclamation,

    #[token("+")]
    Plus,

    #[token("-")]
    Minus,

    #[token("/")]
    Divide,

    #[token("*")]
    Multiply,

    #[token("&")]
    BinAnd,

    #[token("^")]
    BinXor,

    #[token("|")]
    BinOr,

    #[token("@")]
    BinConcat,

    #[token("$")]
    Dollar,

    #[token("%")]
    Percent,

    #[token("~")]
    Tilde,

    /// `$[...]`, never emitted
    #[token("$[", skip_annotation)]
    Annotation,

    #[token(":")]
    Colon,

    #[token(";")]
    Semicolon,

    #[token(",")]
    Comma,

    #[token("=")]
    Equals,

    #[token("(")]
    OpenParen,

    #[token(")")]
    CloseParen,

    #[token("{")]
    OpenCurlyParen,

    #[token("}")]
    CloseCurlyParen,

    #[token("[")]
    OpenSquareParen,

    #[token("]")]
    CloseSquareParen,

    #[token(">")]
    Greater,

    #[token("<")]
    Less,

    #[token(">=")]
    GreaterEquals,

    #[token("<=")]
    LessEquals,

    #[token("->")]
    #[token("=>")]
    ForwardArrow,

    #[token("<->")]
    Bidrectional,

    /// `/* ... */`, never emitted
    #[token("/*", skip_block_comment)]
    BlockComment,

    #[regex("0x[0-9a-fA-F]+", capture_hex_value)]
    #[regex("[+-]0x[0-9a-fA-F]+", capture_signed_hex_value)]
    #[regex("[+-]?[0-9]+", capture_dec_value)]
    Number(u64),

    #[regex("0b[01_]+", capture_slice)]
    Binary(String),

    #[regex(r#""([^"\\]|\\(.|\n))*""#, capture_quoted_string)]
    String(String),

    #[regex("[a-zA-Z_][a-zA-Z0-9_#']*", capture_identifier)]
    // names of signed/unsigned comparison operators, such as `<_s` or `>=_u`
    #[regex("[<>]=?_[a-zA-Z0-9_]+", capture_identifier)]
    Identifier(String),

    #[regex("'[a-zA-Z_][a-zA-Z0-9_#]*", capture_identifier)]
    MetaVariable(String),
}

/// Skips the rest of `$[...]`, which may contain nested brackets.
fn skip_annotation(lex: &mut Lexer<Token>) -> Skip {
    // lex the contents, as brackets inside strings and comments don't count
    let mut inner = Token::lexer(lex.remainder());
    let mut level = 1;
    while level > 0 {
        let Some(token) = inner.next() else {
            break;
        };

        match token {
            Ok(Token::OpenParen | Token::OpenCurlyParen | Token::OpenSquareParen) => level += 1,
            Ok(Token::CloseParen | Token::CloseCurlyParen | Token::CloseSquareParen) => level -= 1,
            _ => (),
        }
    }

    lex.bump(inner.span().end);

    Skip
}

/// Skips the rest of a block comment; Sail allows nesting them.
fn skip_block_comment(lex: &mut Lexer<Token>) -> Skip {
    let rest = lex.remainder().as_bytes();
    let mut level = 1;
    let mut i = 0;
    while level > 0 && i < rest.len() {
        if rest[i..].starts_with(b"/*") {
            level += 1;
            i += 2;
        } else if rest[i..].starts_with(b"*/") {
            level -= 1;
            i += 2;
        } else {
            i += 1;
        }
    }

    // an unterminated comment extends to the end of input
    let n = if level > 0 { lex.remainder().len() } else { i };
    lex.bump(n);

    Skip
}

fn capture_hex_value(lex: &logos::Lexer<Token>) -> Option<u64> {
    let slice = lex.slice();
    u64::from_str_radix(&slice[2..], 16).ok()
}

fn capture_signed_hex_value(lex: &logos::Lexer<Token>) -> Option<u64> {
    let slice = lex.slice();
    let val = u64::from_str_radix(&slice[3..], 16).ok()?;

    if slice.starts_with("-") {
        let val = val as i64;
        val.checked_neg().map(|v| v as u64)
    } else if slice.starts_with('+') {
        Some(val)
    } else {
        None
    }
}

fn capture_dec_value(lex: &logos::Lexer<Token>) -> Option<u64> {
    match lex.slice().parse::<i64>() {
        Ok(val) => Some(val as u64),
        Err(_) => None,
    }
}

/// Decodes a quoted string, returns `None` on an unsupported escape sequence.
fn capture_quoted_string(lex: &logos::Lexer<Token>) -> Option<String> {
    let slice = lex.slice();
    let mut chars = slice[1..slice.len() - 1].chars();
    let mut result = String::new();

    while let Some(c) = chars.next() {
        if c != '\\' {
            result.push(c);
            continue;
        }

        result.push(match chars.next()? {
            c @ ('"' | '\'' | '\\') => c,
            'n' => '\n',
            't' => '\t',
            'r' => '\r',
            _ => return None,
        });
    }

    Some(result)
}

fn capture_slice(lex: &logos::Lexer<Token>) -> String {
    lex.slice().to_owned()
}

fn capture_identifier(lex: &logos::Lexer<Token>) -> String {
    lex.slice().to_owned()
}

#[cfg(test)]
mod test {
    use super::*;

    fn identifiers(input: &str) -> Vec<String> {
        Token::lexer(input)
            .filter_map(|token| match token {
                Ok(Token::Identifier(ident)) => Some(ident),
                Ok(Token::String(_)) => None,
                other => panic!("unexpected {other:?}"),
            })
            .collect()
    }

    #[test]
    fn test_characters_used_by_dump() {
        let cases = [
            "arg#",
            "rm'",
            "%",
            "~",
            "'n",
            "'N",
            "'width",
            r#""a \"quoted\" word""#,
            r#""ends with backslash \\""#,
        ];

        for input in cases {
            let tokens: Vec<_> = Token::lexer(input).collect();

            assert!(matches!(tokens[..], [Ok(_)]), "{input:?} -> {tokens:?}");
        }
    }

    #[test]
    fn test_identifiers_and_comparisons() {
        let ident = |s: &str| Token::Identifier(s.to_owned());
        let cases = [
            (
                "E={",
                vec![ident("E"), Token::Equals, Token::OpenCurlyParen],
            ),
            ("a<=b", vec![ident("a"), Token::LessEquals, ident("b")]),
            ("a>b", vec![ident("a"), Token::Greater, ident("b")]),
            (
                "x==y",
                vec![ident("x"), Token::Equals, Token::Equals, ident("y")],
            ),
            ("<_s >=_u", vec![ident("<_s"), ident(">=_u")]),
            ("_ _a a", vec![Token::Placeholder, ident("_a"), ident("a")]),
        ];

        for (input, want) in cases {
            let got: Result<Vec<_>, _> = Token::lexer(input).collect();

            assert_eq!(got, Ok(want), "input = {input:?}");
        }
    }

    #[test]
    fn test_string_escapes() {
        let got: Vec<_> = Token::lexer(r#""a \"b\" \\ \n""#).collect();

        assert_eq!(got, [Ok(Token::String("a \"b\" \\ \n".to_owned()))]);

        let got: Vec<_> = Token::lexer(r#""\q""#).collect();

        assert_eq!(got, [Err(())]);
    }

    #[test]
    fn test_skip_comments_and_annotations() {
        let cases = [
            "aa // type bb\n cc",
            "aa /* bb */ cc",
            "aa /*! bb /* nested */ bb */ cc",
            "aa $[complete] cc",
            r#"aa $[notation { "syntax" = [10, "]", (0)] }] cc"#,
        ];

        for input in cases {
            assert_eq!(identifiers(input), ["aa", "cc"], "input = {input:?}");
        }
    }
}
