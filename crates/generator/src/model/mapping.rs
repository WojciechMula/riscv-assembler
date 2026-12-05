use super::Pair;
use crate::err;
use crate::model::MappingSignature;
use crate::model::Value;
use crate::sail::Parser;
use crate::sail::parse::parse_mapping;

mod dec_bits;
mod expand;
mod placeholders;

#[derive(Debug, Clone)]
pub struct Mapping {
    pub name: String,
    pub signature: MappingSignature,
    pub pairs: Vec<Pair>,
}

pub enum ExpandMapping {
    None,
    BitVector,
}

impl Mapping {
    pub fn parse(
        p: &mut Parser,
        sig: MappingSignature,
        e: ExpandMapping,
    ) -> crate::Result<Mapping> {
        let mut mapping = parse_mapping(p, sig)?;

        if matches!(e, ExpandMapping::BitVector) {
            expand::expand_bitvector_mapping(&mut mapping)?;
        }

        Ok(mapping)
    }

    pub fn evaluate(&self, v: &Value) -> crate::Result<Value> {
        match v {
            Value::BitVector(_) => {
                if self.signature.lhs.is_bitvector() {
                    if let Some(p) = self.pairs.iter().find(|p| p.lhs == *v) {
                        Ok(p.rhs.clone())
                    } else {
                        err!(
                            "{}.evaluate({:?}): cannot find argument value",
                            self.name,
                            v
                        )
                    }
                } else if self.signature.rhs.is_bitvector() {
                    if let Some(p) = self.pairs.iter().find(|p| p.rhs == *v) {
                        Ok(p.lhs.clone())
                    } else {
                        err!(
                            "{}.evaluate({:?}): cannot find argument value",
                            self.name,
                            v
                        )
                    }
                } else {
                    err!("{} type {:?}: no bitvector type", self.name, self.signature)
                }
            }
            _ => err!("{}: cannot evaluate mapping for value {:?}", self.name, v),
        }
    }
}
