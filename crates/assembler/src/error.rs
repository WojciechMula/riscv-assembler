use std::fmt::Display;
use std::fmt::Formatter;

pub type Column = usize;

#[derive(Debug)]
pub enum Error {
    UnrecognizedInstruction(Column),
    UnrecognizedCsr(Column, String),
    Expected(Column, String),
    Generic(Column, String),
}

impl From<String> for Error {
    fn from(s: String) -> Self {
        Self::Generic(0, s)
    }
}

impl Error {
    pub const fn column(&self) -> Option<Column> {
        match self {
            Self::UnrecognizedInstruction(col) => Some(*col),
            Self::Expected(col, _) => Some(*col),
            Self::UnrecognizedCsr(col, _) => Some(*col),
            Self::Generic(col, _) => Some(*col),
        }
    }
}

impl Error {
    /// A missing comma means that the line has too few operands. The parsers
    /// don't know how many operands they were given, so the operands are counted
    /// here, only when the parsing has failed.
    pub fn explain_missing_operand(self, line: &str) -> Self {
        match self {
            Self::Expected(column, fragment) if fragment == "," => {
                let operands = match line.split_once(char::is_whitespace) {
                    Some((_, rest)) if !rest.trim().is_empty() => rest.matches(',').count() + 1,
                    _ => 0,
                };

                Self::Generic(column, format!("too few operands: got {operands}"))
            }
            _ => self,
        }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::result::Result<(), std::fmt::Error> {
        match self {
            Self::UnrecognizedInstruction(_) => write!(f, "unrecognized instruction"),
            Self::Expected(_, fragment) => write!(f, "expected '{fragment}'"),
            Self::UnrecognizedCsr(_, name) => write!(f, "unrecognized CSR '{name}'"),
            Self::Generic(_, msg) => write!(f, "{msg}"),
        }
    }
}
