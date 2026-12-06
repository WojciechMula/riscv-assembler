//! Wall-clock comparison with GNU as, see `compare.sh`.
//!
//! * `compare dump <path>` writes the corpus as an assembly file for GNU as
//! * `compare time` assembles the corpus once and prints the elapsed time

mod common;

use assembler::Context;
use assembler::assemble;
use common::Labels;
use common::check_templates;
use common::corpus;
use std::fmt::Write;
use std::time::Instant;

const COUNT: usize = 3_000_000;

fn main() {
    let ctx = Context::xlen64();
    check_templates(&ctx);
    let lines = corpus(COUNT);

    let args: Vec<String> = std::env::args()
        .skip(1)
        .filter(|a| a != "--bench")
        .collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["dump", path] => {
            // GNU as wants a label, PC-relative branch offsets and unsigned 20-bit immediates
            let mut text = String::from("target:\n");
            for line in &lines {
                let line = match line.split_once(' ') {
                    Some((op @ ("beq" | "bltu"), rest)) => relative(op, rest),
                    Some((op @ "jal", rest)) => relative(op, rest),
                    Some((op @ ("lui" | "auipc"), rest)) => unsigned20(op, rest),
                    _ => line.clone(),
                };
                writeln!(text, "{line}").unwrap();
            }
            std::fs::write(path, text).unwrap();
        }
        ["time"] => {
            let start = Instant::now();
            let mut sum = 0u32;
            for line in &lines {
                sum = sum.wrapping_add(assemble(line, &ctx, &mut Labels).unwrap());
            }
            let elapsed = start.elapsed();
            println!(
                "{:.3} s ({:.1} ns/instruction, checksum {sum})",
                elapsed.as_secs_f64(),
                elapsed.as_nanos() as f64 / COUNT as f64
            );
        }
        _ => panic!("usage: compare dump <path> | compare time"),
    }
}

/// `beq x1, x2, 64` -> `beq x1, x2, .+64`, the offset is the last operand
fn relative(op: &str, rest: &str) -> String {
    let (head, offset) = rest.rsplit_once(", ").map_or(("", rest), |(h, o)| (h, o));
    let sep = if head.is_empty() { "" } else { ", " };
    let offset: i64 = offset.parse().unwrap();
    format!("{op} {head}{sep}.{offset:+}")
}

/// `lui x1, -5` -> `lui x1, 1048571`
fn unsigned20(op: &str, rest: &str) -> String {
    let (reg, imm) = rest.split_once(", ").unwrap();
    let imm: i64 = imm.parse().unwrap();
    format!("{op} {reg}, {}", imm & 0xf_ffff)
}
