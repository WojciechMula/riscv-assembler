/// A parse error. Its location is added by `Sail`.
macro_rules! fail {
    ($($args:tt)*) => {
        Err(crate::Error::from(format!($($args)*)))
    };
}

mod index;
mod parser;
mod sail;
mod token;
mod utils;

mod parse;
pub mod patch;

pub use parser::Parser;
pub use sail::IdentifierKind;
pub use sail::Sail;
pub use token::Token;
