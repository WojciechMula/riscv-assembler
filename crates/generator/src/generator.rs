use crate::TypesRepository;
use crate::err;
use crate::generator::csr::CsrList;
use crate::generator::extensions::Extensions;
use crate::generator::load_mapping::load_mapping;
use crate::generator::load_mapping::load_string_mapping;
use crate::generator::patch::patch_assembly_definitions;
use crate::generator::patch::patch_instructions;
use crate::generator::patch::replace_known_functions;
use crate::generator::resolve_enums::resolve_bitvector_enums;
use crate::generator::resolve_enums::resolve_enums;
use crate::generator::resolve_enums::resolve_string_enums;
use crate::generator::resolve_structs::resolve_structs;
use crate::ir;
use crate::model::BinaryConstructor;
use crate::model::BinaryMapping;
use crate::model::BinaryPair;
use crate::model::EnumLabel;
use crate::model::ExpandedMapping;
use crate::model::FunctionInvocation;
use crate::model::Instruction;
use crate::model::MappingSignature;
use crate::model::StringMapping;
use crate::model::Type;
use crate::model::Union;
use crate::model::Value;
use crate::sail::Sail;
use log::debug;
use log::error;
use log::info;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::path::Path;

mod adoc;
mod classify;
mod code_generator;
pub(crate) mod csr;
mod decoder;
mod disassembler;
mod expand_mnemonics;
mod extension_docs;
pub(crate) mod extensions;
mod html;
mod instruction_docs;
pub(crate) mod load_mapping;
mod lower;
mod patch;
mod profiles;
mod requirements;
mod resolve_conditions;
mod resolve_enums;
mod resolve_structs;
mod rust;
mod rust_signature;
mod tree;
pub mod udb_encodings;
mod version;

pub fn generate(
    input: &Path,
    input_version: &Path,
    pseudoinstr: &Path,
    udb: &Path,
    output: &Path,
    disassembler: &Path,
    page: &Path,
) -> crate::Result<()> {
    let assembler = build(input, input_version, pseudoinstr, udb)?;

    info!("Saving to {}", output.display());
    code_generator::write_file(&assembler, output)?;

    info!("Saving to {}", disassembler.display());
    disassembler::write_file(&assembler, disassembler)?;

    info!("Saving to {}", page.display());
    html::write_file(&assembler, page)?;

    Ok(())
}

/// Compares the encodings of the instructions in the Sail dump with unified-db.
pub fn check_udb_encodings(
    input: &Path,
    input_version: &Path,
    pseudoinstr: &Path,
    udb: &Path,
) -> crate::Result<udb_encodings::Report> {
    let assembler = build(input, input_version, pseudoinstr, udb)?;
    udb_encodings::check(&assembler, udb)
}

/// Builds the intermediate model from the Sail dump and the unified-db files.
pub fn build(
    input: &Path,
    input_version: &Path,
    pseudoinstr: &Path,
    udb: &Path,
) -> crate::Result<ir::Assembler> {
    let sail_version = version::load(input_version)?;
    let udb_version = version::load(&udb.join("VERSION"))?;

    info!("Reading {}", input.display());
    let contents = std::fs::read_to_string(input)?;

    let mut sail = Sail::new(contents)?;
    let mut types = TypesRepository::default();

    let (signatures, mut map_string, mut map_binary) = initialize(&mut sail, &mut types)?;

    info!("Joining constants in binary converters");
    for mapping in map_binary.iter_mut() {
        join_constants(mapping);
    }

    info!("Patching some definitions");
    for mapping in map_string.iter_mut() {
        patch_assembly_definitions(mapping);
    }

    {
        info!("Reading pseudoinstructions from {}", pseudoinstr.display());
        let contents = std::fs::read_to_string(pseudoinstr)?;

        let sail = Sail::new(contents)?;
        let mapping = load_string_mapping(&sail, "pseudoinstructions")?;

        map_string.push(mapping);
    }

    info!("Inserting builtin functions");
    for mapping in map_string.iter_mut() {
        replace_known_functions(mapping);
    }

    info!("Resolving enums present in constructors");
    resolve_enums(&mut types, &signatures, &sail)?;

    info!("Resolving structs present in constructors");
    resolve_structs(&mut types, &signatures, &sail)?;

    info!("Collecting instruction mnemonics");
    let mut expanded = Vec::<Instruction>::new();
    for mapping in &map_string {
        let tmp = expand_mnemonics::expand_mnemonics(&mut types, mapping, &sail)?;
        expanded.extend(tmp);
    }

    patch_instructions(&mut expanded);

    for instr in expanded.iter_mut() {
        let Some(sig) = signatures.0.get(&instr.constructor.name) else {
            return err!("signature for {} not found", instr.constructor.name);
        };

        instr.signature = sig.clone();

        fixup_function_arguments(&mut instr.constructor, &instr.signature, &sail)?;
        fixup_function_arguments(&mut instr.string.constr, &instr.signature, &sail)?;
    }

    info!("... found {} instructions", expanded.len());

    info!("Resolving enums present in string converters");
    resolve_string_enums(&mut types, &expanded, &sail)?;

    info!("Resolving enums present in binary converters");
    for mapping in &map_binary {
        resolve_bitvector_enums(&mut types, mapping, &sail)?;
    }

    info!("Folding constants in string converters");
    for instr in expanded.iter_mut() {
        fold_constants(instr, &sail)?;
    }

    info!("Building list of instruction constructors");
    let constructors = binary_constructor_map(&map_binary, &signatures, &sail)?;
    info!("... found {} constructors", constructors.len());

    info!("Matching opcodes with their binary representations");
    match_opcodes(&mut expanded, constructors, &signatures)?;

    info!("Reading CSRs");
    let csr = CsrList::new(&sail)?;

    info!("Reading extension names");
    let extensions = Extensions::new(&sail)?;

    info!("Reading profiles from {}", udb.display());
    let profiles = profiles::load(udb, &extensions)?;
    info!("... found {} profiles", profiles.len());

    info!("Reading descriptions of extensions from {}", udb.display());
    let extension_docs = extension_docs::load(udb, &extensions)?;
    info!("... found {} descriptions", extension_docs.len());

    info!("Building the decoder");
    let decoder = decoder::build(
        &map_binary,
        &expanded,
        &signatures,
        &mut types,
        decoder::PACKED,
        true,
        &sail,
    )?;
    info!(
        "... {} rules of 16 bits, {} rules of 32 bits",
        decoder.rules16.len(),
        decoder.rules32.len()
    );

    info!("Building the intermediate model");
    let mut assembler = build_model(expanded, &signatures, types, csr, extensions, &sail)?;
    assembler.decoder = decoder;
    assembler.profiles = profiles;
    assembler.sail = sail_version;
    assembler.udb = udb_version;
    assembler.extension_docs = extension_docs;

    info!(
        "Reading descriptions of instructions from {}",
        udb.display()
    );
    assembler.instruction_docs = instruction_docs::load(udb, &assembler.mnemonics)?;
    info!(
        "... found {} descriptions",
        assembler.instruction_docs.len()
    );

    Ok(assembler)
}

fn build_model(
    expanded: Vec<Instruction>,
    signatures: &Union,
    types: TypesRepository,
    csrs: CsrList,
    extensions: Extensions,
    sail: &Sail,
) -> crate::Result<ir::Assembler> {
    let enums = types
        .enums
        .values()
        .map(|e| ir::Enum {
            name: e.typename.clone(),
            encoder: (!e.enum_to_bitvector.is_empty()).then(|| e.enum_to_bitvector.clone()),
            items: e
                .items
                .iter()
                .map(|item| (item.label.clone(), item.value.clone()))
                .collect(),
        })
        .collect();

    let mut structs = Vec::new();
    for s in types.structs.values() {
        let mut fields = Vec::new();
        for (name, typ) in &s.fields {
            fields.push((name.clone(), lower::typ(typ)?));
        }

        structs.push(ir::Struct {
            name: s.name.clone(),
            fields,
        });
    }

    let mut group_by_mnemonic = BTreeMap::<String, Vec<Instruction>>::new();
    for instr in expanded {
        if let Some(vec) = group_by_mnemonic.get_mut(&instr.mnemonic) {
            vec.push(instr);
        } else {
            group_by_mnemonic.insert(instr.mnemonic.clone(), vec![instr]);
        }
    }

    let mut encoders = Vec::new();
    let mut encoder_names = BTreeSet::new();
    let mut mnemonics = Vec::new();
    for (name, instructions) in group_by_mnemonic {
        debug!("Processing {name}");
        let mut variants = Vec::new();
        for instruction in &instructions {
            let encoder = lower::encoder_name(instruction);
            if encoder_names.insert(encoder.clone()) {
                encoders.push(lower::encoder(encoder, instruction, signatures, sail)?);
            }

            variants.push(lower::variant(instruction, &csrs, sail)?);
        }

        mnemonics.push(ir::Mnemonic {
            name,
            extension: None,
            variants,
        });
    }

    let by_name: BTreeMap<&str, &ir::Encoder> =
        encoders.iter().map(|e| (e.name.as_str(), e)).collect();
    for mnemonic in &mut mnemonics {
        let mut requirements = Vec::new();
        for variant in &mut mnemonic.variants {
            let found = requirements::requirements(variant, by_name[variant.encoder.as_str()]);
            variant.requirements = found.texts.clone();
            variant.modes = found.modes.clone();
            requirements.push(found);
        }

        mnemonic.extension = classify::extension(&requirements);
    }

    Ok(ir::Assembler {
        enums,
        structs,
        encoders,
        mnemonics,
        csrs,
        extensions,
        profiles: Vec::new(),
        sail: ir::Version::default(),
        extension_docs: Vec::new(),
        udb: ir::Version::default(),
        instruction_docs: Vec::new(),
        decoder: ir::Decoder::default(),
    })
}

fn initialize(
    sail: &mut Sail,
    types: &mut TypesRepository,
) -> crate::Result<(Union, Vec<StringMapping>, Vec<BinaryMapping>)> {
    let instruction_type = "instruction";
    info!("Looking for `{instruction_type}` union");
    let mut instructions = sail.get_union(instruction_type)?;
    for typ in instructions.0.values_mut() {
        match typ {
            Type::Ident(ident) => {
                if let Some(new_type) = types.resolve_identifier(ident, sail)? {
                    *typ = new_type;
                }
            }
            Type::Tuple(args) => {
                for typ in args.iter_mut() {
                    if let Type::Ident(ident) = typ {
                        if let Some(new_type) = types.resolve_identifier(ident, sail)? {
                            *typ = new_type;
                        }
                    }
                }
            }
            Type::BitVector(_) | Type::Unit => (),
            _ => {
                return err!("unresolved type {typ:?}");
            }
        }
    }

    info!("Looking for mappings from `{instruction_type}` to string");
    let map_string = collect_string_mappings(sail, instruction_type)?;

    if map_string.is_empty() {
        error!("No mappings found");
        return Err("error".into());
    } else {
        for mapping in &map_string {
            info!("Found mapping `{}`", mapping.name);
        }
    }

    info!("Looking for mappings from `{instruction_type}` to bitvectors");
    let map_binary = collect_binary_mappings(sail, instruction_type)?;

    if map_binary.is_empty() {
        error!("No mappings found");
        return Err("error".into());
    } else {
        for mapping in &map_binary {
            info!("Found mapping `{}`", mapping.name);
        }
    }

    Ok((instructions, map_string, map_binary))
}

fn join_constants(mapping: &mut BinaryMapping) {
    for pair in mapping.pairs.iter_mut() {
        if let Value::BinaryConcatenation(bc) = &mut pair.bits {
            bc.join_constants();
        }
    }
}

/// Collects mappings between the type `typename` and strings.
fn collect_string_mappings(sail: &Sail, typename: &str) -> crate::Result<Vec<StringMapping>> {
    let mappings = collect_mappings(
        sail,
        |signature| matches!(signature.string_value_type(), Ok(Type::Ident(name)) if name == typename),
    )?;

    mappings.into_iter().map(StringMapping::try_from).collect()
}

/// Collects mappings between the type `typename` and bit vectors.
fn collect_binary_mappings(sail: &Sail, typename: &str) -> crate::Result<Vec<BinaryMapping>> {
    let mappings = collect_mappings(
        sail,
        |signature| matches!(signature.binary_value_type_and_width(), Ok((Type::Ident(name), _)) if name == typename),
    )?;

    mappings.into_iter().map(BinaryMapping::try_from).collect()
}

fn collect_mappings(
    sail: &Sail,
    pred: impl Fn(&MappingSignature) -> bool,
) -> crate::Result<Vec<ExpandedMapping>> {
    let mut res = Vec::<ExpandedMapping>::new();
    for name in sail.mapping_names() {
        let sig = sail.mapping_signature(name)?;

        if !pred(&sig) {
            continue;
        }

        let mapping = load_mapping(sail, name)?;
        res.push(mapping);
    }

    Ok(res)
}

fn binary_constructor_map(
    mappings: &[BinaryMapping],
    signatures: &Union,
    sail: &Sail,
) -> crate::Result<HashMap<String, Vec<BinaryPair>>> {
    let mut result = HashMap::<String, Vec<BinaryPair>>::new();

    for mapping in mappings {
        for pair in &mapping.pairs {
            let constructor = pair.value.as_fn_call()?;
            let mut constructor = constructor.clone();

            let Some(sig) = signatures.0.get(&constructor.name) else {
                return err!("cannot find signature of `{}`", constructor.name);
            };

            fixup_function_arguments(&mut constructor, sig, sail)?;

            let name = constructor.name.clone();
            let pair = BinaryPair {
                value: Value::FunctionInvocation(constructor),
                bits: pair.bits.clone(),
                cond: pair.cond.clone(),
            };

            result
                .entry(name)
                .and_modify(|vec| vec.push(pair.clone()))
                .or_insert(vec![pair.clone()]);
        }
    }

    Ok(result)
}

pub fn fixup_function_arguments(
    invocation: &mut FunctionInvocation,
    typ: &Type,
    sail: &Sail,
) -> crate::Result<()> {
    if invocation.args.len() > 1 {
        let types = typ.as_tuple()?;
        crate::assert_equals(
            invocation.args.len(),
            types.len(),
            "mismatched types and arguments".into(),
        )?;

        for (i, arg) in invocation.args.iter_mut().enumerate() {
            fixup_argument(arg, &types[i], sail)?;
        }
    } else if invocation.args.len() == 1 {
        fixup_argument(&mut invocation.args[0], typ, sail)?;
    }

    Ok(())
}

fn fixup_argument(val: &mut Value, typ: &Type, sail: &Sail) -> crate::Result<()> {
    let Type::Enum(typename) = typ else {
        return Ok(());
    };

    let Value::Symbol(symbol) = &val else {
        return Ok(());
    };

    if sail.get_enum(typename)?.has_label(symbol) {
        *val = Value::EnumLabel(EnumLabel {
            typename: typename.clone(),
            label: symbol.clone(),
        });
    }

    Ok(())
}

fn match_opcodes(
    expanded: &mut [Instruction],
    constructors: HashMap<String, Vec<BinaryPair>>,
    signatures: &Union,
) -> crate::Result<()> {
    for instr in expanded.iter_mut() {
        let Some(candidates) = constructors.get(&instr.constructor.name) else {
            return err!(
                "cannot find binary represenation spec for `{:?}`",
                instr.constructor
            );
        };

        let Some(sig) = signatures.0.get(&instr.constructor.name) else {
            return err!("signature for {} not found", instr.constructor.name);
        };

        fn update_instruction(
            instr: &mut Instruction,
            pair: &BinaryPair,
            sig: Type,
        ) -> crate::Result<()> {
            let constr = pair.value.as_fn_call()?;

            match &pair.bits {
                Value::BinaryConcatenation(args) => {
                    let constr = BinaryConstructor {
                        constr: constr.clone(),
                        signature: sig,
                        args: args.0.clone(),
                        cond: pair.cond.clone(),
                    };

                    instr.binary.push(constr);

                    Ok(())
                }
                Value::Symbol(_) => {
                    let constr = BinaryConstructor {
                        constr: constr.clone(),
                        signature: sig,
                        args: vec![pair.bits.clone()],
                        cond: pair.cond.clone(),
                    };

                    instr.binary.push(constr);

                    Ok(())
                }
                _ => {
                    debug!("While processing instruction `{:?}`", instr);
                    debug!("While processing entry `{:?}`", pair);
                    err!(
                        "expected binary concatenation or a single symbol, got `{:?}`",
                        pair.bits
                    )
                }
            }
        }

        for cand in candidates {
            update_instruction(instr, cand, sig.clone())?;
        }
    }

    Ok(())
}

fn fold_constants(instr: &mut Instruction, sail: &Sail) -> crate::Result<()> {
    for arg in instr.string.args.iter_mut() {
        if let Value::FunctionInvocation(fi) = arg {
            if let Some(val) = fold_composed_mapping(fi, sail)? {
                *arg = val;
            }
        }
    }

    Ok(())
}

/// Folds `outer(inner(const))` if `outer` has an entry `inner(x) <-> raw(x)`,
/// then the result is `raw(const)`.
///
/// For instance, `reg_name(encdec_reg(0b00101))` becomes `reg_abi_name_raw(0b00101)`,
/// which is `"t0"`.
fn fold_composed_mapping(fi: &FunctionInvocation, sail: &Sail) -> crate::Result<Option<Value>> {
    let [Value::FunctionInvocation(inner)] = fi.args.as_slice() else {
        return Ok(None);
    };

    let [arg @ Value::BitVector(_)] = inner.args.as_slice() else {
        return Ok(None);
    };

    if !sail.is_mapping(&fi.name) {
        return Ok(None);
    }

    for pair in load_string_mapping(sail, &fi.name)?.pairs {
        let (Value::FunctionInvocation(lhs), Value::FunctionInvocation(rhs)) =
            (pair.value, pair.text)
        else {
            continue;
        };

        let binds_symbol = matches!(lhs.args.as_slice(), [Value::Symbol(_)]);
        if lhs.name == inner.name && binds_symbol && lhs.args == rhs.args {
            // The first matching entry wins; for `reg_name` it's the ABI name.
            return Ok(Some(load_string_mapping(sail, &rhs.name)?.text_of(arg)?));
        }
    }

    Ok(None)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_fold_composed_mapping() {
        // given
        let code = r#"
            val reg_abi_name_raw : bitvector(5) <-> string
            mapping reg_abi_name_raw = {
              0b00001 <-> "ra",
              0b00101 <-> "t0"
            }

            val reg_name : regidx <-> string
            mapping reg_name = {
              encdec_reg(i) <-> reg_abi_name_raw(i)
            }
        "#;
        let sail = Sail::new(code.to_owned()).unwrap();

        let bv = Value::BitVector(crate::model::BitVector::try_new(0b00101, 5).unwrap());
        let inner = Value::FunctionInvocation(FunctionInvocation {
            name: "encdec_reg".to_owned(),
            args: vec![bv],
        });
        let outer = FunctionInvocation {
            name: "reg_name".to_owned(),
            args: vec![inner],
        };

        // when
        let got = fold_composed_mapping(&outer, &sail).unwrap();

        // then
        assert_eq!(got, Some(Value::String("t0".to_owned())));
    }

    #[test]
    fn test_collect_mappings_reports_unsupported_signature() {
        let code = r#"
            val m : int(8) <-> string
            mapping m = { 1 <-> "one" }
        "#;
        let sail = Sail::new(code.to_owned()).unwrap();

        assert!(collect_mappings(&sail, |_| true).is_err());
    }

    #[test]
    fn test_fixup_requires_the_enum() {
        let sail = Sail::new("enum Color = {RED}".to_owned()).unwrap();
        let red = || Value::Symbol("RED".to_owned());

        let known = Type::Enum("Color".to_owned());
        assert!(fixup_argument(&mut red(), &known, &sail).is_ok());

        let unknown = Type::Enum("Shape".to_owned());
        assert!(fixup_argument(&mut red(), &unknown, &sail).is_err());
    }

    #[test]
    fn test_fixup() {
        // given
        let code = r#"
            enum Color = {RED, GREEN, BLUE}
        "#;
        let sail = Sail::new(code.to_owned()).unwrap();

        let mut inv = FunctionInvocation {
            name: "test".to_owned(),
            args: vec![
                Value::Integer(42),
                Value::Symbol("RED".to_string()),
                Value::String("foo".to_string()),
            ],
        };
        let typ = Type::Tuple(vec![
            Type::Unit,
            Type::Enum("Color".to_owned()),
            Type::String,
        ]);

        // when
        fixup_function_arguments(&mut inv, &typ, &sail).unwrap();

        // then
        let want = vec![
            Value::Integer(42),
            Value::EnumLabel(EnumLabel {
                typename: "Color".to_owned(),
                label: "RED".to_string(),
            }),
            Value::String("foo".to_string()),
        ];
        assert_eq!(inv.args, want);
    }
}
