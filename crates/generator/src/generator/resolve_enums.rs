use crate::TypesRepository;
use crate::err;
use crate::model::BinaryMapping;
use crate::model::BinaryPair;
use crate::model::BitVector;
use crate::model::FunctionInvocation;
use crate::model::Instruction;
use crate::model::StringPair;
use crate::model::Type;
use crate::model::Union;
use crate::model::Value;
use crate::sail::IdentifierKind;
use crate::sail::Sail;
use crate::types_repository::ResolvedEnum;
use crate::types_repository::ResolvedEnumItem;
use log::debug;
use std::collections::BTreeSet;

pub fn resolve_enums(
    types: &mut TypesRepository,
    instructions: &Union,
    sail: &Sail,
) -> crate::Result<()> {
    let mut names = BTreeSet::<String>::new();
    for (name, signature) in &instructions.0 {
        debug!("resolving constructor {name}");
        match signature {
            Type::Tuple(types) => {
                for typ in types {
                    if let Some(name) = type_name(typ) {
                        names.insert(name.clone());
                    };
                }
            }
            _ => {
                if let Some(name) = type_name(signature) {
                    names.insert(name.clone());
                }
            }
        }
    }

    for name in names {
        debug!("enum `{name}`: resolve labels");
        match sail.what_is(&name) {
            IdentifierKind::Enum => {
                let val = sail.get_enum(&name)?;

                let mut resolved = ResolvedEnum::new(&name);
                for label in val.labels {
                    resolved.items.push(ResolvedEnumItem::new(label));
                }
                types.enums.insert(name.clone(), resolved);
            }
            IdentifierKind::Struct | IdentifierKind::Alias => {}
            _ => panic!("type `{name}` cannot be identified"),
        }
    }

    Ok(())
}

pub fn type_name(typ: &Type) -> Option<String> {
    match typ {
        Type::BitVector(_) | Type::Boolean | Type::Unit | Type::Integer => None,
        Type::Ident(name) | Type::Enum(name) | Type::Struct(name) => {
            if is_type_overriden(name) {
                None
            } else {
                Some(name.clone())
            }
        }
        _ => panic!("unsupported type {typ:?}"),
    }
}

fn is_type_overriden(name: &str) -> bool {
    matches!(
        name,
        "regidx"
            | "vregidx"
            | "cregidx"
            | "fregidx"
            | "csreg"
            | "cfregidx"
            | "nfields"
            | "nfields_pow2"
            | "shamt_zba"
            | "word_width"
            | "word_width_wide"
    )
}

pub fn resolve_string_enums(
    types: &mut TypesRepository,
    instructions: &[Instruction],
    sail: &Sail,
) -> crate::Result<()> {
    let mut seen = BTreeSet::<String>::new();

    for instr in instructions {
        for item in &instr.string.args {
            let Ok(FunctionInvocation {
                name: mapping_name, ..
            }) = item.as_fn_call()
            else {
                continue;
            };

            // other functions, such as builtins, are not interesting
            if !sail.is_mapping(mapping_name) || !seen.insert(mapping_name.clone()) {
                continue;
            }

            let mut tmp = Vec::<(String, String)>::new();
            let enum_typename = {
                let mapping = types.string_mapping(mapping_name, sail)?;

                let Some(enum_typename) = mapping.value_type.as_enum().cloned() else {
                    continue;
                };

                for StringPair { value, text, .. } in &mapping.pairs {
                    let label = value.as_symbol()?;
                    let string = text.as_string()?;

                    tmp.push((label.to_string(), string.clone()));
                }

                enum_typename
            };

            let Some(resolved) = types.enums.get_mut(&enum_typename) else {
                return err!("unhandled `{enum_typename}`");
            };

            debug!("resolving {enum_typename}");
            resolved.string_to_enum = mapping_name.clone();
            for (label, string) in tmp.drain(..) {
                let item = resolved.get_mut_by_label(&label)?;
                item.string = string;
            }
        }
    }

    Ok(())
}

pub fn resolve_bitvector_enums(
    types: &mut TypesRepository,
    mapping: &BinaryMapping,
    sail: &Sail,
) -> crate::Result<()> {
    let mut seen = BTreeSet::<String>::new();

    for BinaryPair { value, bits, .. } in &mapping.pairs {
        let constr = value.as_fn_call()?;
        debug!("checking {}", constr.name);
        match bits {
            Value::BinaryConcatenation(bc) => {
                for item in &bc.0 {
                    let Ok(FunctionInvocation {
                        name: mapping_name, ..
                    }) = item.as_fn_call()
                    else {
                        continue;
                    };

                    // other functions, such as builtins, are not interesting
                    if !sail.is_mapping(mapping_name) || !seen.insert(mapping_name.clone()) {
                        continue;
                    }

                    let mut tmp = Vec::<(String, BitVector)>::new();
                    let enum_typename = {
                        let mapping = types.binary_mapping(mapping_name, sail)?;

                        let Some(enum_typename) = mapping.value_type.as_enum().cloned() else {
                            continue;
                        };

                        for BinaryPair { value, bits, .. } in &mapping.pairs {
                            let label = value.as_symbol()?;
                            let bv = bits.as_bitvector()?;

                            tmp.push((label.to_string(), bv.clone()));
                        }

                        enum_typename
                    };

                    let Some(resolved) = types.enums.get_mut(&enum_typename) else {
                        return err!("unhandled `{enum_typename}`");
                    };

                    debug!("resolving {enum_typename}");
                    resolved.enum_to_bitvector = mapping_name.clone();
                    for (label, bv) in tmp.drain(..) {
                        let item = resolved.get_mut_by_label(&label)?;
                        item.value = bv;
                    }
                }
            }
            Value::Symbol(..) => (),
            _ => panic!("unsupported {bits:?}"),
        }
    }

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::model::StringConstructor;
    use std::collections::BTreeMap;

    fn instruction_calling(function: &str) -> Instruction {
        let call = FunctionInvocation {
            name: function.to_owned(),
            args: vec![Value::Symbol("x".to_owned())],
        };

        Instruction {
            constructor: FunctionInvocation::default(),
            signature: Type::Unit,
            mnemonic: "test".to_owned(),
            constants: BTreeMap::new(),
            string: StringConstructor {
                args: vec![Value::FunctionInvocation(call)],
                ..StringConstructor::default()
            },
            binary: Vec::new(),
        }
    }

    #[test]
    fn test_string_enums_report_broken_mappings() {
        let code = r#"
            val broken : int(8) <-> string
            mapping broken = { 1 <-> "one" }
        "#;
        let sail = Sail::new(code.to_owned()).unwrap();
        let mut types = TypesRepository::default();

        // the name of a function which is not a mapping is skipped
        let instructions = [instruction_calling("builtin")];
        assert!(resolve_string_enums(&mut types, &instructions, &sail).is_ok());

        let instructions = [instruction_calling("broken")];
        assert!(resolve_string_enums(&mut types, &instructions, &sail).is_err());
    }
}
