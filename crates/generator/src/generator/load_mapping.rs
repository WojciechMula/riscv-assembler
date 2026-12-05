//! Mappings in the form used by the generator: entries which match many bit
//! vectors, such as `(x : bitvector(2)) @ 0b0`, are expanded into constants.

use crate::model::BinaryMapping;
use crate::model::Mapping;
use crate::model::StringMapping;
use crate::model::expand_bitvector_mapping;
use crate::sail::Sail;

pub fn load_mapping(sail: &Sail, name: &str) -> crate::Result<Mapping> {
    let mut mapping = sail.mapping(name)?;
    expand_bitvector_mapping(&mut mapping)?;

    Ok(mapping)
}

pub fn load_string_mapping(sail: &Sail, name: &str) -> crate::Result<StringMapping> {
    load_mapping(sail, name)?.try_into()
}

pub fn load_binary_mapping(sail: &Sail, name: &str) -> crate::Result<BinaryMapping> {
    load_mapping(sail, name)?.try_into()
}
