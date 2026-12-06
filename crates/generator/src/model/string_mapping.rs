use super::ExpandedMapping;
use super::Mapping;
use crate::err;
use crate::model::Type;
use crate::model::Value;

/// A mapping between values of some type and strings. In Sail the string can be
/// on either side, here the sides are always distinguished.
#[derive(Debug, Clone)]
pub struct StringMapping {
    pub name: String,
    /// The type of the non-string side
    pub value_type: Type,
    pub pairs: Vec<StringPair>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StringPair {
    pub value: Value,
    pub text: Value,
    pub cond: Option<Value>,
}

impl TryFrom<ExpandedMapping> for StringMapping {
    type Error = crate::Error;

    fn try_from(mapping: ExpandedMapping) -> crate::Result<Self> {
        Self::from_unexpanded(mapping.into_inner())
    }
}

impl StringMapping {
    /// Converts a mapping as it's written. Use it only for mappings which can't
    /// be expanded, otherwise convert the result of `Mapping::expand`.
    pub fn from_unexpanded(mapping: Mapping) -> crate::Result<Self> {
        let value_type = mapping.signature.string_value_type()?.clone();
        let string_first = mapping.signature.lhs.is_string();

        let pairs = mapping
            .pairs
            .into_iter()
            .map(|pair| {
                let (value, text) = if string_first {
                    (pair.rhs, pair.lhs)
                } else {
                    (pair.lhs, pair.rhs)
                };

                StringPair {
                    value,
                    text,
                    cond: pair.cond,
                }
            })
            .collect();

        Ok(Self {
            name: mapping.name,
            value_type,
            pairs,
        })
    }
}

impl StringMapping {
    /// Returns the text of the first entry for the given constant.
    pub fn text_of(&self, value: &Value) -> crate::Result<Value> {
        match self.pairs.iter().find(|pair| pair.value == *value) {
            Some(pair) => Ok(pair.text.clone()),
            None => err!("{}: no entry for {value:?}", self.name),
        }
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
            val value_first : bitvector(1) <-> string
            mapping value_first = { 0b1 <-> "ta" }

            val string_first : string <-> bitvector(1)
            mapping string_first = { "ta" <-> 0b1 }
        "#;
        let sail = Sail::new(code.to_owned()).unwrap();
        let bit = Value::BitVector(BitVector::try_new(1, 1).unwrap());
        let text = Value::String("ta".to_owned());

        for name in ["value_first", "string_first"] {
            let mapping =
                StringMapping::try_from(sail.mapping(name).unwrap().expand().unwrap()).unwrap();

            assert_eq!(mapping.value_type, Type::BitVector(1), "{name}");
            assert_eq!(mapping.text_of(&bit).unwrap(), text, "{name}");
        }
    }

    #[test]
    fn test_unexpanded_mapping() {
        // an entry matching any value, as in `csr_name_map`
        let code = r#"
            val csr_name : bitvector(12) <-> string
            mapping csr_name = { 0x001 <-> "fflags", csr <-> hex_bits_12(csr) }
        "#;
        let sail = Sail::new(code.to_owned()).unwrap();

        let mapping = StringMapping::from_unexpanded(sail.mapping("csr_name").unwrap()).unwrap();

        assert_eq!(mapping.value_type, Type::BitVector(12));
        assert_eq!(mapping.pairs.len(), 2);
        assert_eq!(
            mapping.text_of(&Value::Integer(1)).unwrap(),
            Value::String("fflags".to_owned())
        );
    }

    #[test]
    fn test_mapping_without_string() {
        let code = r#"
            val no_string : bitvector(1) <-> bool
            mapping no_string = { 0b1 <-> true }
        "#;
        let sail = Sail::new(code.to_owned()).unwrap();

        let mapping = sail.mapping("no_string").unwrap().expand().unwrap();

        assert!(StringMapping::try_from(mapping).is_err());
    }
}
