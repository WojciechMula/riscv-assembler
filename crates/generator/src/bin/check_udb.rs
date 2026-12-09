//! Compares the binary encodings from the Sail dump with riscv-unified-db.
//!
//! Run from the root of the repository: `cargo run -p generator --bin check_udb`.
//! Add `-v` to list also the instructions for which Sail fixes more bits than
//! unified-db. The exit code is 1 if the encodings differ.

use generator::check_udb_encodings;
use std::path::Path;
use std::process::ExitCode;

fn main() -> Result<ExitCode, Box<dyn std::error::Error>> {
    stderrlog::new().verbosity(2).init()?;
    let verbose = std::env::args().any(|a| a == "-v");

    let input = Path::new("assets/dump.sail");
    let input_version = Path::new("assets/dump.sail.version");
    let pseudo = Path::new("assets/pseudoinstructions.sail");
    let udb = Path::new("assets/udb");
    let report = check_udb_encodings(input, input_version, pseudo, udb)?;

    for line in &report.errors {
        println!("error: {line}");
    }

    if verbose {
        for line in &report.specialised {
            println!("note: {line}");
        }
    }

    println!(
        "{} instructions compared, {} differences, {} more specific in Sail",
        report.compared,
        report.errors.len(),
        report.specialised.len()
    );

    Ok(if report.errors.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
