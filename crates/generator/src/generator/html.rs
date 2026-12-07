//! A standalone HTML page showing the instructions of the intermediate model.

use crate::err;
use crate::ir;
use std::path::Path;

const TEMPLATE: &str = include_str!("../../web/template.html");
const MODEL_JS: &str = include_str!("../../web/model.js");
const APP_JS: &str = include_str!("../../web/app.js");

pub fn write_file(assembler: &ir::Assembler, output: &Path) -> crate::Result<()> {
    if let Some(directory) = output.parent() {
        std::fs::create_dir_all(directory)?;
    }

    std::fs::write(output, page(&serde_json::to_string(assembler)?)?)?;

    Ok(())
}

fn page(json: &str) -> crate::Result<String> {
    // `</script>` would end the element, JSON allows to escape the slash
    let json = json.replace("</", "<\\/");

    let mut result = TEMPLATE.to_owned();
    // the model goes last, so that its contents are never replaced
    for (placeholder, contents) in [
        ("/*MODEL_JS*/", MODEL_JS),
        ("/*APP_JS*/", APP_JS),
        ("/*MODEL*/", json.as_str()),
    ] {
        if !result.contains(placeholder) {
            return err!("no {placeholder} in the template");
        }
        result = result.replacen(placeholder, contents, 1);
    }

    Ok(result)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_model_can_not_end_the_script() {
        let page = page(r#"{"a":"</script>"}"#).unwrap();

        assert!(page.contains(r#"{"a":"<\/script>"}"#));
    }
}
