//! Compares the decoder with GNU objdump, which has its own tables.
//!
//! The decoder and the encoder come from the same Sail clauses, so
//! `check_decoder` can't find a mistake made in both. objdump is independent.
//!
//! For each mode the words are written as `.insn` directives, assembled for the
//! extensions which both the GNU toolchain and the assembler know, and
//! disassembled. Then:
//!
//! * the words which objdump knows but the decoder doesn't, and the other way round,
//!   are counted by mnemonic and by variant,
//! * a decoded instruction is encoded, and objdump has to print the same text for
//!   the new word,
//! * `-v` prints the mnemonics of objdump seen for each variant.
//!
//! Run it from the root of the repository, after `cargo build --release`:
//!
//!     cargo run --release -p assembler --bin compare_objdump [-v] [--samples N]
//!
//! `--as` and `--objdump` give the tools, by default `riscv64-unknown-elf-as` and
//! `riscv64-unknown-elf-objdump`. The exit code is 1 if there is any difference.

use assembler::Context;
use assembler::Extension;
use assembler::decode;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::ExitCode;

/// Differences which were looked at and are not mistakes of the decoder: the key
/// is the name of the variant, or of the mnemonic of objdump, and the reason.
const KNOWN: &[(&str, &str)] = &[
    (
        "FENCE",
        "Sail ignores the reserved fields fm, rs1 and rd, objdump does not",
    ),
    (
        "FENCEI",
        "Sail ignores the reserved fields, objdump does not",
    ),
    (
        "FCVT_S_BF16",
        "objdump requires rm to be 0b000 in an exact conversion, Sail takes any",
    ),
    ("F_UN_RM_FF_TYPE_D", "as FCVT_S_BF16"),
    ("F_UN_RM_FF_TYPE_H", "as FCVT_S_BF16"),
    ("F_UN_RM_XF_TYPE_D", "as FCVT_S_BF16"),
    (
        "ZVABD_VX",
        "Zvabd is encoded differently in Sail and in objdump",
    ),
    ("ZVWABDA_VV", "as ZVABD_VX"),
    ("ZVWABDA_VX", "as ZVABD_VX"),
    ("vabd.vv", "as ZVABD_VX"),
    ("vabdu.vv", "as ZVABD_VX"),
    ("vabs.v", "as ZVABD_VX"),
    (
        "aes64ks1i",
        "objdump does not check that rnum is at most 10, as Sail does",
    ),
];

/// The order of the single-letter extensions in an architecture string.
const LETTERS: &str = "imafdqlcbkjtpvnh";

struct Tools {
    assembler: String,
    objdump: String,
    directory: PathBuf,
}

impl Tools {
    fn assemble(&self, arch: &str, source: &Path, object: &Path) -> Result<(), String> {
        let output = Command::new(&self.assembler)
            .arg(format!("-march={arch}"))
            .arg("-o")
            .arg(object)
            .arg(source)
            .output()
            .map_err(|e| format!("cannot run {}: {e}", self.assembler))?;

        if output.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).into_owned())
        }
    }

    fn accepts(&self, arch: &str) -> bool {
        let source = self.directory.join("probe.s");
        let object = self.directory.join("probe.o");
        std::fs::write(&source, ".text\n.insn 4, 0x13\n").unwrap();

        self.assemble(arch, &source, &object).is_ok()
    }

    /// Disassembles the words, the text of each of them.
    fn disassemble(&self, arch: &str, words: &[u32]) -> Result<Vec<String>, String> {
        let mut source = String::from(".text\n");
        for &word in words {
            let length = if word & 0b11 == 0b11 { 4 } else { 2 };
            let _ = writeln!(source, ".insn {length}, {word:#x}");
        }

        let source_path = self.directory.join("words.s");
        let object = self.directory.join("words.o");
        std::fs::write(&source_path, source).unwrap();
        self.assemble(arch, &source_path, &object)?;

        let output = Command::new(&self.objdump)
            .args(["-d", "-M", "numeric,no-aliases"])
            .arg(&object)
            .output()
            .map_err(|e| format!("cannot run {}: {e}", self.objdump))?;
        let output = String::from_utf8_lossy(&output.stdout);

        let mut texts = Vec::with_capacity(words.len());
        for line in output.lines() {
            // `   4:\t00158513          \taddi\tx10,x11,1`
            let mut columns = line.splitn(3, '\t');
            let (Some(address), Some(_), Some(text)) =
                (columns.next(), columns.next(), columns.next())
            else {
                continue;
            };

            if address.trim_end().ends_with(':') && address.trim().len() > 1 {
                texts.push(text.trim().to_owned());
            }
        }

        if texts.len() != words.len() {
            return Err(format!(
                "objdump printed {} instructions, expected {}",
                texts.len(),
                words.len()
            ));
        }

        Ok(texts)
    }
}

/// The architecture string, and the context with the extensions in it.
fn architecture(tools: &Tools, bits: u32) -> (String, Context) {
    let mut ctx = if bits == 32 {
        Context::xlen32()
    } else {
        Context::xlen64()
    };

    let base = format!("rv{bits}imafdc");
    let mut singles = String::new();
    let mut multi = Vec::new();

    for ext in Extension::ALL {
        let name = format!("{ext:?}").trim_start_matches("Ext_").to_lowercase();
        // some extensions need others, e.g. `zvl128b` needs the vector ones
        let candidates = [format!("{base}v"), base.clone()].map(|base| {
            if name.len() == 1 {
                format!("{base}{name}")
            } else {
                format!("{base}_{name}")
            }
        });

        let known =
            base.contains(&name) && name.len() == 1 || candidates.iter().any(|c| tools.accepts(c));

        if known {
            if name.len() == 1 {
                singles.push_str(&name);
            } else {
                multi.push(name);
            }
        } else if name.starts_with('z') {
            println!("rv{bits}: {name} is not known to the tools, disabled");
            ctx.extensions.set(ext, false);
        }
        // the privileged extensions (S, U, Sv39...) are not in the string, but
        // they stay enabled: objdump disassembles these instructions anyway
    }

    // the letters in the canonical order, without the ones of the base
    let mut letters = String::new();
    for letter in LETTERS.chars() {
        if singles.contains(letter) || "imafdc".contains(letter) {
            letters.push(letter);
        }
    }

    // for the extensions which need others, which are not known to the tools
    loop {
        let broken = ctx.inconsistent_extensions();
        if broken.is_empty() {
            break;
        }
        for (ext, reason) in broken {
            println!("rv{bits}: {reason}, disabled");
            ctx.extensions.set(ext, false);
        }
    }

    multi.retain(|name| {
        Extension::ALL.iter().any(|e| {
            format!("{e:?}").to_lowercase() == format!("ext_{name}") && ctx.extensions.has(*e)
        })
    });

    let mut arch = format!("rv{bits}{letters}");
    for name in multi {
        arch.push('_');
        arch.push_str(&name);
    }

    (arch, ctx)
}

#[derive(Default)]
struct Counter {
    count: usize,
    examples: Vec<String>,
}

impl Counter {
    fn add(&mut self, example: impl FnOnce() -> String) {
        self.count += 1;
        if self.examples.len() < 3 {
            self.examples.push(example());
        }
    }
}

fn words(samples: u64) -> Vec<u32> {
    let mut result: Vec<u32> = (0..1_u32 << 16).filter(|w| w & 0b11 != 0b11).collect();

    // xorshift, deterministic
    let mut state = 0x2545_f491_4f6c_dd1d_u64;
    let mut count = 0;
    while count < samples {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;

        let word = (state >> 16) as u32 | 0b11;
        // not longer than 32 bits
        if word & 0b11100 != 0b11100 {
            result.push(word);
            count += 1;
        }
    }

    result
}

fn mnemonic(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

/// objdump has no name for the instruction.
fn is_unknown(text: &str) -> bool {
    text.starts_with(".insn") || text.starts_with(".word") || text.starts_with(".short")
}

/// The words which objdump prints with a name, though they are reserved: it
/// does not check everything.
fn is_illegal(text: &str, bits: u32) -> bool {
    let name = mnemonic(text);
    // the last operand
    let last = text.rsplit(',').next().unwrap_or("");

    match name {
        "c.unimp" | "unimp" => true,
        // a reserved rounding mode
        _ if last == "unknown" => true,
        // reserved: the immediate is zero
        "c.addi16sp" | "c.addi4spn" | "c.lui" => last == "0" || last == "0x0",
        // reserved on RV32: the shift amount has 6 bits
        "slli" | "srli" | "srai" | "rori" | "bclri" | "bexti" | "binvi" | "bseti" | "c.slli"
        | "c.srli" | "c.srai" | "slli.uw" => {
            bits == 32
                && last
                    .strip_prefix("0x")
                    .and_then(|n| u32::from_str_radix(n, 16).ok())
                    .is_some_and(|n| n >= 32)
        }
        _ => false,
    }
}

fn variant(instruction: &impl std::fmt::Debug) -> String {
    let text = format!("{instruction:?}");

    text.split([' ', '{']).next().unwrap_or("").to_owned()
}

fn run(tools: &Tools, bits: u32, samples: u64, verbose: bool) -> Result<usize, String> {
    let (arch, ctx) = architecture(tools, bits);
    println!("rv{bits}: -march={arch}");

    let words = words(samples);
    let texts = tools.disassemble(&arch, &words)?;

    let mut objdump_only = BTreeMap::<String, Counter>::new();
    let mut decoder_only = BTreeMap::<String, Counter>::new();
    let mut changed = BTreeMap::<String, Counter>::new();
    let mut names = BTreeMap::<String, BTreeSet<String>>::new();
    let mut encoded = Vec::new();
    let mut known = 0;

    for (&word, text) in words.iter().zip(&texts) {
        let objdump_knows = !is_unknown(text) && !is_illegal(text, bits);
        let decoded = decode(word, &ctx);

        match (&decoded, objdump_knows) {
            (None, true) => objdump_only
                .entry(mnemonic(text).to_owned())
                .or_default()
                .add(|| format!("{word:#010x} {text}")),
            (Some(instruction), false) => decoder_only
                .entry(variant(instruction))
                .or_default()
                .add(|| format!("{word:#010x} {instruction:?}  [{text}]")),
            (Some(instruction), true) => {
                known += 1;
                names
                    .entry(variant(instruction))
                    .or_default()
                    .insert(mnemonic(text).to_owned());

                match instruction.encode(&ctx) {
                    Ok(new) if new != word => {
                        encoded.push((word, new, instruction.clone(), text.clone()));
                    }
                    _ => (),
                }
            }
            (None, false) => (),
        }
    }

    // the words which changed by the round trip have to look the same
    let new_words: Vec<u32> = encoded.iter().map(|e| e.1).collect();
    if !new_words.is_empty() {
        let new_texts = tools.disassemble(&arch, &new_words)?;
        for ((word, new, instruction, text), new_text) in encoded.iter().zip(&new_texts) {
            if text != new_text {
                changed
                    .entry(variant(instruction))
                    .or_default()
                    .add(|| format!("{word:#010x} {text} -> {new:#010x} {new_text}"));
            }
        }
    }

    println!("{} words, {known} known to both", words.len());

    let mut differences = 0;
    let mut known_words = 0;
    for (title, table) in [
        ("objdump knows, the decoder doesn't", &objdump_only),
        ("the decoder knows, objdump doesn't", &decoder_only),
        ("the text changes after the round trip", &changed),
    ] {
        if table.is_empty() {
            continue;
        }

        println!("\n{title}:");
        for (key, counter) in table {
            if let Some((_, reason)) = KNOWN.iter().find(|(name, _)| name == key) {
                known_words += counter.count;
                println!("  {key}: {} (known: {reason})", counter.count);
                continue;
            }

            differences += counter.count;
            println!("  {key}: {}", counter.count);
            for example in &counter.examples {
                println!("      {example}");
            }
        }
    }

    println!("\n{known_words} words differ for a known reason, {differences} for an unknown one");

    if verbose {
        println!("\nmnemonics of objdump for each variant:");
        for (variant, mnemonics) in &names {
            let list: Vec<_> = mnemonics.iter().map(String::as_str).collect();
            println!("  {variant}: {}", list.join(" "));
        }
    }

    Ok(differences)
}

fn main() -> ExitCode {
    let mut tools = Tools {
        assembler: "riscv64-unknown-elf-as".to_owned(),
        objdump: "riscv64-unknown-elf-objdump".to_owned(),
        directory: std::env::temp_dir().join(format!("compare_objdump_{}", std::process::id())),
    };
    let mut samples = 1_000_000;
    let mut verbose = false;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-v" => verbose = true,
            "--as" => tools.assembler = args.next().unwrap_or_default(),
            "--objdump" => tools.objdump = args.next().unwrap_or_default(),
            "--samples" => samples = args.next().and_then(|n| n.parse().ok()).unwrap_or(0),
            _ => {
                eprintln!(
                    "usage: compare_objdump [-v] [--samples N] [--as AS] [--objdump OBJDUMP]"
                );
                return ExitCode::from(2);
            }
        }
    }

    std::fs::create_dir_all(&tools.directory).unwrap();

    let mut differences = 0;
    for bits in [32, 64] {
        match run(&tools, bits, samples, verbose) {
            Ok(count) => differences += count,
            Err(e) => {
                eprintln!("rv{bits}: {e}");
                let _ = std::fs::remove_dir_all(&tools.directory);
                return ExitCode::from(2);
            }
        }
    }

    let _ = std::fs::remove_dir_all(&tools.directory);
    println!("\n{differences} differences");

    if differences == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
