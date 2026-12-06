use super::Pair;
use crate::model::MappingSignature;

mod dec_bits;
mod expand;
mod placeholders;

#[derive(Debug, Clone)]
pub struct Mapping {
    pub name: String,
    pub signature: MappingSignature,
    pub pairs: Vec<Pair>,
}

/// A mapping in which entries matching many bit vectors, such as
/// `(x : bitvector(2)) @ 0b0`, are expanded into constants. It can be created
/// only by `Mapping::expand`.
#[derive(Debug, Clone)]
pub struct ExpandedMapping(Mapping);

impl Mapping {
    pub fn expand(mut self) -> crate::Result<ExpandedMapping> {
        expand::expand_bitvector_mapping(&mut self)?;

        Ok(ExpandedMapping(self))
    }
}

impl ExpandedMapping {
    pub fn into_inner(self) -> Mapping {
        self.0
    }
}

impl std::ops::Deref for ExpandedMapping {
    type Target = Mapping;

    fn deref(&self) -> &Mapping {
        &self.0
    }
}
