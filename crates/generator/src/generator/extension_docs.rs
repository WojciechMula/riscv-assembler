//! Reads the descriptions of extensions in the format of riscv-unified-db.

use crate::err;
use crate::generator::extensions::Extensions;
use crate::ir;
use log::debug;
use std::path::Path;
use yaml_rust2::Yaml;
use yaml_rust2::YamlLoader;

/// Loads the descriptions of the extensions known to the assembler, from the
/// directory `ext` of `directory`.
pub fn load(directory: &Path, extensions: &Extensions) -> crate::Result<Vec<ir::ExtensionDoc>> {
    let mut result = Vec::new();
    for label in extensions.labels() {
        let name = label.trim_start_matches("Ext_");
        let file = format!("ext/{name}.yaml");
        let path = directory.join(&file);
        if !path.exists() {
            debug!("{name}: no description");
            continue;
        }

        let text = std::fs::read_to_string(&path)?;
        let documents = match YamlLoader::load_from_str(&text) {
            Ok(documents) => documents,
            Err(e) => return err!("{}: {e}", path.display()),
        };
        let Some(document) = documents.first() else {
            return err!("{}: empty file", path.display());
        };

        result.push(parse(label, file, document));
    }

    Ok(result)
}

fn parse(label: &str, file: String, document: &Yaml) -> ir::ExtensionDoc {
    let mut links = Vec::<String>::new();
    for version in document["versions"].as_vec().into_iter().flatten() {
        let repositories = version["repositories"].as_vec().into_iter().flatten();
        let urls = std::iter::once(version)
            .chain(repositories)
            .filter_map(|node| node["url"].as_str());

        for url in urls {
            let url = url.to_owned();
            if url.starts_with("https://") && !links.contains(&url) {
                links.push(url);
            }
        }
    }

    ir::ExtensionDoc {
        label: label.to_owned(),
        long_name: document["long_name"]
            .as_str()
            .unwrap_or_default()
            .to_owned(),
        file,
        links,
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_parse() {
        let text = r#"
long_name: Address generation
company: {url: "https://example.com/company"}
versions:
  - version: "0.9"
    url: https://example.com/spec.pdf
    repositories:
      - url: https://example.com/repo
  - version: "1.0"
    repositories:
      - url: https://example.com/repo
      - url: "javascript:alert(1)"
"#;
        let document = YamlLoader::load_from_str(text).unwrap().remove(0);
        let got = parse("Ext_Zba", "ext/Zba.yaml".to_owned(), &document);

        assert_eq!(got.long_name, "Address generation");
        assert_eq!(
            got.links,
            ["https://example.com/spec.pdf", "https://example.com/repo"]
        );
    }
}
