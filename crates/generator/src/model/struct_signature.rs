use super::Type;
use std::collections::BTreeMap;

#[derive(Default, Debug, PartialEq, Eq, Clone)]
pub struct StructSignature {
    pub name: String,
    pub fields: BTreeMap<String, Type>,
}
