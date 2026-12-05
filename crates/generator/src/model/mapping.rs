use super::Pair;
use crate::model::MappingSignature;

mod dec_bits;
mod expand;
mod placeholders;

pub use expand::expand_bitvector_mapping;

#[derive(Debug, Clone)]
pub struct Mapping {
    pub name: String,
    pub signature: MappingSignature,
    pub pairs: Vec<Pair>,
}
