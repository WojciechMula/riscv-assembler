//! Checks the decoder on every instruction word, in the 32-bit and 64-bit mode:
//!
//! * `decode` gives the same as the simple decoder, which follows Sail clause by
//!   clause,
//! * a decoded instruction can be encoded, and the word decodes to the same
//!   instruction (the words may differ in the bits which the instruction ignores).
//!
//! All 16-bit words are 3 * 2^14, the 32-bit ones are 7 * 2^27. Run it in the
//! release profile: `cargo run --release -p assembler --bin check_decoder`.
//! `--step N` checks every N-th word only, for a quick look.
//!
//! The exit code is 1 if there is any difference.

use assembler::Context;
use assembler::decode;
use assembler::decode_simple;
use std::process::ExitCode;
use std::sync::Mutex;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

const CHUNK: u64 = 1 << 16;
const SHOWN: usize = 20;

const COUNT16: u64 = 3 << 14;
const COUNT32: u64 = 7 << 27;

fn word16(index: u64) -> u32 {
    (((index / 3) << 2) | (index % 3)) as u32
}

fn word32(index: u64) -> u32 {
    let k = index >> 27;
    let hi = index & ((1 << 27) - 1);

    ((hi << 5) | (k << 2) | 0b11) as u32
}

#[derive(Default)]
struct Report {
    differences: AtomicU64,
    decoded: AtomicU64,
    messages: Mutex<Vec<String>>,
}

impl Report {
    fn add(&self, message: impl FnOnce() -> String) {
        if self.differences.fetch_add(1, Ordering::Relaxed) < SHOWN as u64 {
            self.messages.lock().unwrap().push(message());
        }
    }
}

fn check_word(word: u32, ctx: &Context, mode: &str, report: &Report) {
    let got = decode(word, ctx);
    if got != decode_simple(word, ctx) {
        report.add(|| format!("{mode} {word:#010x}: the decoder differs from the simple one"));
    }

    let Some(instruction) = got else {
        return;
    };
    report.decoded.fetch_add(1, Ordering::Relaxed);

    match instruction.encode(ctx) {
        Err(e) => {
            report.add(|| format!("{mode} {word:#010x}: {instruction:?}: cannot encode: {e}"))
        }
        Ok(encoded) => {
            if decode(encoded, ctx).as_ref() != Some(&instruction) {
                report.add(|| {
                    format!(
                        "{mode} {word:#010x}: {instruction:?}: encoded as {encoded:#010x}, which decodes to {:?}",
                        decode(encoded, ctx)
                    )
                });
            }
        }
    }
}

fn run(ctx: &Context, mode: &str, step: u64, report: &Report) {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());

    for (count, to_word) in [
        (COUNT16, word16 as fn(u64) -> u32),
        (COUNT32, word32 as fn(u64) -> u32),
    ] {
        let next = AtomicU64::new(0);
        std::thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| {
                    loop {
                        let start = next.fetch_add(CHUNK, Ordering::Relaxed);
                        if start >= count {
                            break;
                        }

                        let end = (start + CHUNK).min(count);
                        let first = start.div_ceil(step) * step;
                        for index in (first..end).step_by(step as usize) {
                            check_word(to_word(index), ctx, mode, report);
                        }
                    }
                });
            }
        });
    }
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut step = 1;
    while let Some(arg) = args.next() {
        match (arg.as_str(), args.next().map(|n| n.parse::<u64>())) {
            ("--step", Some(Ok(n))) if n > 0 => step = n,
            _ => {
                eprintln!("usage: check_decoder [--step N]");
                return ExitCode::from(2);
            }
        }
    }

    let report = Report::default();
    run(&Context::xlen32(), "rv32", step, &report);
    run(&Context::xlen64(), "rv64", step, &report);

    for message in report.messages.lock().unwrap().iter() {
        println!("{message}");
    }

    let differences = report.differences.load(Ordering::Relaxed);
    println!(
        "{} words decoded, {differences} differences",
        report.decoded.load(Ordering::Relaxed)
    );

    if differences == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
