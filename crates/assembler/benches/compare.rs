//! Wall-clock comparison of the 3M mixed instructions case with GNU as.
//!
//! The assembly file lives in `/dev/shm` and the object file goes to `/dev/null`.
//! GNU as also builds sections and an ELF object, ours only encodes.
//!
//! `cargo bench -p assembler --bench compare -- [runs]`, the environment variables
//! `AS` (default `riscv64-unknown-elf-as`) and `MARCH` override the assembler and its `-march`.

mod common;

use assembler::Context;
use assembler::assemble;
use common::Labels;
use common::check_templates;
use common::corpus;
use std::fmt::Write;
use std::path::Path;
use std::process::Command;
use std::process::Stdio;
use std::time::Duration;
use std::time::Instant;

const COUNT: usize = 3_000_000;

fn main() {
    // `cargo bench` appends `--bench`
    let runs = std::env::args()
        .skip(1)
        .find_map(|a| a.parse().ok())
        .unwrap_or(3);
    let program = std::env::var("AS").unwrap_or("riscv64-unknown-elf-as".into());
    let march = std::env::var("MARCH").unwrap_or("rv64gcv_zba_zbb_zbs_zicsr".into());

    let ctx = Context::xlen64();
    check_templates(&ctx);
    let lines = corpus(COUNT);

    let path = Path::new("/dev/shm").join(format!("riscv-compare-{}.s", std::process::id()));
    std::fs::write(&path, gas_source(&lines)).unwrap();
    let gas = measure(runs, || {
        let status = Command::new(&program)
            .arg(format!("-march={march}"))
            .args(["-o", "/dev/null"])
            .arg(&path)
            .stdout(Stdio::null())
            .status()
            .unwrap_or_else(|e| panic!("cannot run {program}: {e}"));
        assert!(status.success(), "{program} failed");
    });
    std::fs::remove_file(&path).unwrap();

    let ours = measure(runs, || {
        let mut sum = 0u32;
        for line in &lines {
            sum = sum.wrapping_add(assemble(line, &ctx, &mut Labels).unwrap());
        }
        std::hint::black_box(sum);
    });

    report(&program, gas);
    report("ours", ours);
    println!("speedup: {:.1}x", gas.as_secs_f64() / ours.as_secs_f64());
}

/// The best of `runs`.
fn measure(runs: usize, mut f: impl FnMut()) -> Duration {
    (0..runs)
        .map(|_| {
            let start = Instant::now();
            f();
            start.elapsed()
        })
        .min()
        .expect("at least one run")
}

fn report(name: &str, time: Duration) {
    println!(
        "{name:>26}: {:.3} s ({:.1} ns/instruction)",
        time.as_secs_f64(),
        time.as_nanos() as f64 / COUNT as f64
    );
}

/// GNU as wants a label, PC-relative branch offsets and unsigned 20-bit immediates.
fn gas_source(lines: &[String]) -> String {
    let mut text = String::from("target:\n");
    for line in lines {
        let line = match line.split_once(' ') {
            Some((op @ ("beq" | "bltu" | "jal"), rest)) => relative(op, rest),
            Some((op @ ("lui" | "auipc"), rest)) => unsigned20(op, rest),
            _ => line.clone(),
        };
        writeln!(text, "{line}").unwrap();
    }

    text
}

/// `beq x1, x2, 64` -> `beq x1, x2, .+64`, the offset is the last operand
fn relative(op: &str, rest: &str) -> String {
    let (head, offset) = rest.rsplit_once(", ").unwrap();
    let offset: i64 = offset.parse().unwrap();
    format!("{op} {head}, .{offset:+}")
}

/// `lui x1, -5` -> `lui x1, 1048571`
fn unsigned20(op: &str, rest: &str) -> String {
    let (reg, imm) = rest.split_once(", ").unwrap();
    let imm: i64 = imm.parse().unwrap();
    format!("{op} {reg}, {}", imm & 0xf_ffff)
}
