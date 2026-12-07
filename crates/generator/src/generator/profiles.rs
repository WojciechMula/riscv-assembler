//! Reads the RISC-V profiles in the format of riscv-unified-db.

use crate::err;
use crate::generator::extensions::Extensions;
use crate::ir;
use log::debug;
use std::collections::BTreeSet;
use std::path::Path;
use yaml_rust2::Yaml;
use yaml_rust2::YamlLoader;
use yaml_rust2::yaml::Hash;

const INHERITS: &str = "$inherits";
const REMOVE: &str = "$remove";

/// Loads the ratified profiles from `directory`, sorted by name.
pub fn load(directory: &Path, extensions: &Extensions) -> crate::Result<Vec<ir::Profile>> {
    let read = |file: &str| -> crate::Result<Yaml> {
        let path = directory.join(file);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) => return err!("can't read {}: {e}", path.display()),
        };

        match YamlLoader::load_from_str(&text) {
            Ok(mut documents) if documents.len() == 1 => Ok(documents.remove(0)),
            Ok(_) => err!("{}: expected a single document", path.display()),
            Err(e) => err!("{}: {e}", path.display()),
        }
    };

    let mut files = Vec::new();
    for entry in std::fs::read_dir(directory.join("profile"))? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if name.ends_with(".yaml") {
            files.push(format!("profile/{name}"));
        }
    }
    files.sort();

    let mut result = Vec::new();
    for file in files {
        let document = resolve(&read(&file)?, &read)?;

        let release = match document["release"]["$ref"].as_str() {
            Some(reference) => read(reference.trim_end_matches('#'))?,
            None => return err!("{file}: no release"),
        };
        if release["state"].as_str() != Some("ratified") {
            continue;
        }

        let (Some(name), Some(xlen), Some(list)) = (
            document["name"].as_str(),
            document["base"].as_i64(),
            document["extensions"].as_hash(),
        ) else {
            return err!("{file}: expected `name`, `base` and `extensions`");
        };

        let mandatory: Vec<&str> = list
            .iter()
            .filter(|(_, details)| details["presence"].as_str() == Some("mandatory"))
            .filter_map(|(name, _)| name.as_str())
            .collect();

        let mut known = BTreeSet::new();
        for extension in &mandatory {
            let label = format!("Ext_{extension}");
            if extensions.contains(&label) {
                known.insert(label);
            } else {
                debug!("{name}: {extension} is not known to the assembler");
            }
        }

        let xlen = u32::try_from(xlen)?;
        result.push(ir::Profile {
            name: name.to_owned(),
            xlen,
            extensions: extensions.with_required(known, xlen).into_iter().collect(),
        });
    }

    Ok(result)
}

/// Replaces `$inherits` with the inherited items, at any depth. The items listed
/// in `$remove` are not inherited, and own items override the inherited ones.
fn resolve(node: &Yaml, read: &impl Fn(&str) -> crate::Result<Yaml>) -> crate::Result<Yaml> {
    let Yaml::Hash(hash) = node else {
        return Ok(node.clone());
    };

    let key = |name: &str| Yaml::String(name.to_owned());
    let strings = |value: Option<&Yaml>| -> Vec<String> {
        match value {
            Some(Yaml::String(s)) => vec![s.clone()],
            Some(Yaml::Array(items)) => items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_owned))
                .collect(),
            _ => Vec::new(),
        }
    };

    let mut result = Hash::new();
    // the later parents override the earlier ones
    for reference in strings(hash.get(&key(INHERITS))) {
        let Some((file, pointer)) = reference.split_once('#') else {
            return err!("invalid reference `{reference}`");
        };

        let mut parent = resolve(&read(file)?, read)?;
        for part in pointer.split('/').filter(|part| !part.is_empty()) {
            parent = parent[part].clone();
        }

        let Yaml::Hash(parent) = parent else {
            return err!("`{reference}` doesn't refer to a mapping");
        };
        merge(&mut result, parent);
    }

    for name in strings(hash.get(&key(REMOVE))) {
        result.remove(&key(&name));
    }

    let mut own = Hash::new();
    for (name, value) in hash {
        if *name != key(INHERITS) && *name != key(REMOVE) {
            own.insert(name.clone(), resolve(value, read)?);
        }
    }
    merge(&mut result, own);

    Ok(Yaml::Hash(result))
}

/// Mappings are merged, other values are replaced.
fn merge(target: &mut Hash, source: Hash) {
    for (key, value) in source {
        let value = match (target.remove(&key), value) {
            (Some(Yaml::Hash(mut old)), Yaml::Hash(new)) => {
                merge(&mut old, new);
                Yaml::Hash(old)
            }
            (_, new) => new,
        };
        target.insert(key, value);
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn yaml(text: &str) -> Yaml {
        YamlLoader::load_from_str(text).unwrap().remove(0)
    }

    #[test]
    fn test_inheritance() {
        let read = |file: &str| {
            Ok(yaml(match file {
                "a" => "{list: {X: {presence: mandatory}, Y: {presence: mandatory}}}",
                "b" => "{list: {X: {presence: optional}, Z: {presence: optional}}}",
                _ => unreachable!(),
            }))
        };
        let node = yaml(
            "list:\n  $inherits: ['a#/list', 'b#/list']\n  $remove: Y\n  Z: {presence: mandatory}\n",
        );

        assert_eq!(
            resolve(&node, &read).unwrap(),
            yaml("list: {X: {presence: optional}, Z: {presence: mandatory}}")
        );
    }
}
