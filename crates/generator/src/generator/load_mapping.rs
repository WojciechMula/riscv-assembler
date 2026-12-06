//! Mappings in the form used by the generator, see `ExpandedMapping`.

use crate::model::BinaryMapping;
use crate::model::ExpandedMapping;
use crate::model::StringMapping;
use crate::sail::Sail;

pub fn load_mapping(sail: &Sail, name: &str) -> crate::Result<ExpandedMapping> {
    sail.mapping(name)?.expand()
}

pub fn load_string_mapping(sail: &Sail, name: &str) -> crate::Result<StringMapping> {
    load_mapping(sail, name)?.try_into()
}

pub fn load_binary_mapping(sail: &Sail, name: &str) -> crate::Result<BinaryMapping> {
    load_mapping(sail, name)?.try_into()
}
