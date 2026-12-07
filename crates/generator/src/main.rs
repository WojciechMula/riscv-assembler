use generator::generate;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    stderrlog::new().verbosity(3).init()?;

    let input = Path::new("assets/dump.sail");
    let pseudo = Path::new("assets/pseudoinstructions.sail");
    let profiles = Path::new("assets/profiles");
    let output = Path::new("crates/assembler/src/assembler.rs");
    let page = Path::new("target/instructions.html");
    generate(input, pseudo, profiles, output, page)?;

    Ok(())
}
