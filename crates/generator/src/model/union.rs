use super::Type;
use std::collections::BTreeMap;

#[derive(Default, Debug)]
pub struct Union(pub BTreeMap<String, Type>);
