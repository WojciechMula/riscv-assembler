use super::ExpandedMapping;
use crate::model::Type;
use crate::model::Value;

/// A mapping between values of some type and bit vectors. In Sail the bit vector
/// can be on either side, here the sides are always distinguished.
#[derive(Debug, Clone)]
pub struct BinaryMapping {
    pub name: String,
    /// The type of the non-bitvector side
    pub value_type: Type,
    /// The bit width of the bitvector side
    pub width: usize,
    pub pairs: Vec<BinaryPair>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinaryPair {
    pub value: Value,
    /// A constant, a concatenation or a symbol
    pub bits: Value,
    pub cond: Option<Value>,
}

impl TryFrom<ExpandedMapping> for BinaryMapping {
    type Error = crate::Error;

    fn try_from(mapping: ExpandedMapping) -> crate::Result<Self> {
        let mapping = mapping.into_inner();
        let (value_type, width) = mapping.signature.binary_value_type_and_width()?;
        let value_type = value_type.clone();
        let bits_first = matches!(mapping.signature.lhs, Type::BitVector(_));

        let pairs = mapping
            .pairs
            .into_iter()
            .map(|pair| {
                let (value, bits) = if bits_first {
                    (pair.rhs, pair.lhs)
                } else {
                    (pair.lhs, pair.rhs)
                };

                BinaryPair {
                    value,
                    bits,
                    cond: pair.cond,
                }
            })
            .collect();

        Ok(Self {
            name: mapping.name,
            value_type,
            width,
            pairs,
        })
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::model::BitVector;
    use crate::sail::Sail;

    #[test]
    fn test_sides_are_normalised() {
        let code = r#"
            val value_first : csrop <-> bitvector(2)
            mapping value_first = { CSRRW <-> 0b01 }

            val bits_first : bitvector(2) <-> csrop
            mapping bits_first = { 0b01 <-> CSRRW }
        "#;
        let sail = Sail::new(code.to_owned()).unwrap();
        let want = BinaryPair {
            value: Value::Symbol("CSRRW".to_owned()),
            bits: Value::BitVector(BitVector::try_new(0b01, 2).unwrap()),
            cond: None,
        };

        for name in ["value_first", "bits_first"] {
            let mapping =
                BinaryMapping::try_from(sail.mapping(name).unwrap().expand().unwrap()).unwrap();

            assert_eq!(
                mapping.value_type,
                Type::Ident("csrop".to_owned()),
                "{name}"
            );
            assert_eq!(mapping.width, 2, "{name}");
            assert_eq!(mapping.pairs, std::slice::from_ref(&want), "{name}");
        }
    }

    #[test]
    fn test_not_a_binary_mapping() {
        let code = r#"
            val to_string : bitvector(1) <-> string
            mapping to_string = { 0b1 <-> "ta" }

            val no_bits : csrop <-> bool
            mapping no_bits = { CSRRW <-> true }

            val only_bits : bitvector(1) <-> bitvector(1)
            mapping only_bits = { 0b1 <-> 0b0 }
        "#;
        let sail = Sail::new(code.to_owned()).unwrap();

        for name in ["to_string", "no_bits", "only_bits"] {
            let mapping = sail.mapping(name).unwrap().expand().unwrap();

            assert!(BinaryMapping::try_from(mapping).is_err(), "{name}");
        }
    }
}
