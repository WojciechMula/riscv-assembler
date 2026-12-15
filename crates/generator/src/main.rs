use generator::generate;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    stderrlog::new().verbosity(3).init()?;

    let input = Path::new("assets/dump.sail");
    let input_version = Path::new("assets/dump.sail.version");
    let pseudo = Path::new("assets/pseudoinstructions.sail");
    let udb = Path::new("assets/udb");
    let output = Path::new("crates/assembler/src/assembler.rs");
    let disassembler = Path::new("crates/assembler/src/disassembler.rs");
    let page = Path::new("target/instructions.html");
    generate(
        input,
        input_version,
        pseudo,
        udb,
        output,
        disassembler,
        page,
    )?;

    Ok(())
}
