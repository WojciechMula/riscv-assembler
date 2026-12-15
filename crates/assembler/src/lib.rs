mod assembler;
mod bitvector;
mod context;
mod decoder;
mod disassembler;
mod error;
mod helpers;
mod label_resolver_trait;
mod parser;
mod sail_functions;
mod sail_types;

pub type Result<T> = std::result::Result<T, Error>;

pub use assembler::Extension;
pub use assembler::Extensions;
pub use assembler::SAIL_DATE;
pub use assembler::SAIL_HASH;
pub use assembler::assemble;
pub use assembler::is_extension_enabled;
pub use assembler::is_extension_supported;
pub use context::Context;
pub use decoder::Decoder;
pub use disassembler::Instruction;
pub use disassembler::decode;
#[doc(hidden)]
pub use disassembler::decode_simple;
pub use disassembler::types;
pub use error::Error;
pub use label_resolver_trait::LabelResolverTrait;

#[macro_export]
macro_rules! err {
    ($($args:expr),*) => {
        Err(format!($($args),*).into())
    };
}
