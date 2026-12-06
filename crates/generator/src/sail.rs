/// A parse error. Its location is added by `Sail`.
macro_rules! fail {
    ($($args:tt)*) => {
        Err(crate::Error::from(format!($($args)*)))
    };
}

mod index;
mod parser;
mod source;
mod token;
mod utils;

mod parse;

pub use parser::Parser;
pub use source::IdentifierKind;
pub use source::Sail;
pub use token::Token;
