//! Reads the descriptions of instructions in the format of riscv-unified-db.

use crate::err;
use crate::generator::adoc;
use crate::ir;
use log::debug;
use std::collections::BTreeMap;
use std::path::Path;
use yaml_rust2::Yaml;
use yaml_rust2::YamlLoader;

/// Loads the descriptions of the instructions known to the assembler, from the
/// directory `inst` of `directory`. The files are matched by the field `name`;
/// definitions which are templates are skipped.
pub fn load(
    directory: &Path,
    mnemonics: &[ir::Mnemonic],
) -> crate::Result<Vec<ir::InstructionDoc>> {
    let mut found = BTreeMap::new();
    for path in yaml_files(&directory.join("inst"))? {
        let text = std::fs::read_to_string(&path)?;
        let documents = match YamlLoader::load_from_str(&text) {
            Ok(documents) => documents,
            Err(e) => return err!("{}: {e}", path.display()),
        };
        let Some(document) = documents.first() else {
            return err!("{}: empty file", path.display());
        };

        if let Some(doc) = parse(document) {
            if let Some(previous) = found.insert(doc.name.clone(), doc) {
                return err!("{}: the name is used twice", previous.name);
            }
        }
    }

    let mut result = Vec::new();
    for mnemonic in mnemonics {
        match found.remove(&mnemonic.name) {
            Some(doc) => result.push(doc),
            None => debug!("{}: no description", mnemonic.name),
        }
    }

    Ok(result)
}

/// Sorted, so that the output does not depend on the file system.
fn yaml_files(directory: &Path) -> crate::Result<Vec<std::path::PathBuf>> {
    let mut result = Vec::new();
    let mut entries = std::fs::read_dir(directory)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|entry| entry.path());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            result.extend(yaml_files(&path)?);
        } else if path.extension().is_some_and(|e| e == "yaml") {
            result.push(path);
        }
    }

    Ok(result)
}

fn parse(document: &Yaml) -> Option<ir::InstructionDoc> {
    let name = document["name"].as_str()?;
    // `amoadd.<%= size %>…` stands for many instructions
    if name.contains("<%") {
        return None;
    }

    let text = |key: &str, placeholder: &str| {
        let text = document[key].as_str().unwrap_or_default().trim();
        if text == placeholder { "" } else { text }.to_owned()
    };

    let long_name = text("long_name", "No synopsis available");
    let description = text("description", "No description available.");
    if long_name.is_empty() && description.trim().is_empty() {
        return None;
    }

    Some(ir::InstructionDoc {
        name: name.to_owned(),
        long_name,
        description: adoc::parse(&description),
    })
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::ir::{Block, Inline};

    fn doc(text: &str) -> Option<ir::InstructionDoc> {
        let document = YamlLoader::load_from_str(text).unwrap().remove(0);
        parse(&document)
    }

    #[test]
    fn test_parse() {
        let got =
            doc("name: addi\nlong_name: Add immediate\ndescription: |\n  Adds a value.\n").unwrap();

        assert_eq!(got.name, "addi");
        assert_eq!(got.long_name, "Add immediate");
        assert_eq!(
            got.description,
            [Block::Paragraph(vec![Inline::Text(
                "Adds a value.".to_owned()
            )])]
        );
    }

    #[test]
    fn test_placeholders_are_skipped() {
        let got = doc("name: a\nlong_name: Add\ndescription: No description available.\n").unwrap();
        assert_eq!(got.long_name, "Add");
        assert!(got.description.is_empty());

        let text =
            "name: a\nlong_name: No synopsis available\ndescription: No description available.\n";
        assert!(doc(text).is_none());
    }

    #[test]
    fn test_templates_are_skipped() {
        assert!(doc("name: amoadd.<%= size %>\nlong_name: x\n").is_none());
    }
}
