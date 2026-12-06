//! Assembles millions of valid instructions.
//!
//! The corpus is built from templates, the placeholders are replaced with random
//! operands (the generator is deterministic, so the runs are comparable):
//!
//! * `{x}` integer register, `{n}` one which isn't x0, `{f}` floating-point register, `{v}` vector register
//! * `{i12}`, `{i20}` signed, `{u5}`, `{u6}` unsigned immediates
//! * `{b}` even offset of a branch, `{l}` a label

use assembler::Context;
use assembler::LabelResolverTrait;
use assembler::assemble;
use criterion::Criterion;
use criterion::Throughput;
use criterion::criterion_group;
use criterion::criterion_main;
use std::hint::black_box;

const TEMPLATES: &[&str] = &[
    // base integer
    "add {x}, {x}, {x}",
    "sub {x}, {x}, {x}",
    "and {x}, {x}, {x}",
    "sll {x}, {x}, {x}",
    "slt {x}, {x}, {x}",
    "addi {x}, {x}, {i12}",
    "andi {x}, {x}, {i12}",
    "slli {x}, {x}, {u5}",
    "srai {x}, {x}, {u5}",
    "lui {x}, {i20}",
    "auipc {x}, {i20}",
    "lw {x}, {i12}({x})",
    "lbu {x}, {i12}({x})",
    "sw {x}, {i12}({x})",
    "sb {x}, {i12}({x})",
    "beq {x}, {x}, {b}",
    "bltu {x}, {x}, {b}",
    "jal {x}, {b}",
    "jalr {x}, {i12}({x})",
    "ecall",
    "fence",
    // 64-bit
    "addiw {x}, {x}, {i12}",
    "addw {x}, {x}, {x}",
    "slli {x}, {x}, {u6}",
    "ld {x}, {i12}({x})",
    "sd {x}, {i12}({x})",
    // M, A
    "mul {x}, {x}, {x}",
    "divu {x}, {x}, {x}",
    "lr.w {x}, ({x})",
    "sc.d {x}, {x}, ({x})",
    "amoadd.w {x}, {x}, ({x})",
    "amoswap.d.aqrl {x}, {x}, ({x})",
    // Zicsr
    "csrrw {x}, mstatus, {x}",
    "csrrsi {x}, mtvec, {u5}",
    // F, D
    "flw {f}, {i12}({x})",
    "fsd {f}, {i12}({x})",
    "fadd.s {f}, {f}, {f}, rne",
    "fmadd.d {f}, {f}, {f}, {f}, rtz",
    "fmv.d {f}, {f}",
    "fcvt.w.s {x}, {f}, rne",
    // bit manipulation
    "andn {x}, {x}, {x}",
    "sh1add {x}, {x}, {x}",
    "clz {x}, {x}",
    "rori {x}, {x}, {u6}",
    // compressed
    "c.addi {n}, {i6}",
    "c.mv {n}, {n}",
    "c.nop",
    // pseudo instructions
    "beqz {x}, {l}",
    "j {l}",
    "mv {x}, {x}",
    "ret",
    "nop",
    // vector
    "vadd.vv {v}, {v}, {v}",
    "vle8.v {v}, ({x})",
    "vsetvli {x}, {x}, e32, m1, ta, ma",
];

struct Labels;

impl LabelResolverTrait for Labels {
    fn lookup(&mut self, _label: &str) -> i64 {
        0
    }
}

struct Rng(u64);

impl Rng {
    /// xorshift64*
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn below(&mut self, n: u64) -> u64 {
        (self.next() >> 11) % n
    }
}

fn instantiate(template: &str, rng: &mut Rng) -> String {
    let mut result = String::with_capacity(template.len() + 16);
    let mut rest = template;

    while let Some(start) = rest.find('{') {
        result.push_str(&rest[..start]);
        let end = rest[start..].find('}').unwrap() + start;

        let value = match &rest[start + 1..end] {
            "x" => format!("x{}", rng.below(32)),
            "f" => format!("f{}", rng.below(32)),
            "v" => format!("v{}", rng.below(32)),
            "i12" => format!("{}", rng.below(4096) as i64 - 2048),
            "i6" => format!("{}", rng.below(63) as i64 - 31),
            "u5" => format!("{}", rng.below(32)),
            "u6" => format!("{}", rng.below(64)),
            "i20" => format!("{}", rng.below(1 << 20) as i64 - (1 << 19)),
            "n" => format!("x{}", 1 + rng.below(31)),
            "l" => "target".to_string(),
            "b" => format!("{}", (rng.below(2048) as i64 - 1024) * 2),
            name => panic!("unknown placeholder {name}"),
        };
        result.push_str(&value);
        rest = &rest[end + 1..];
    }

    result.push_str(rest);

    result
}

fn corpus(count: usize) -> Vec<String> {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);

    (0..count)
        .map(|i| instantiate(TEMPLATES[i % TEMPLATES.len()], &mut rng))
        .collect()
}

/// A benchmark of invalid input would measure the error path, so every
/// template has to be assembled by the context we benchmark with.
fn check_templates(ctx: &Context) {
    let mut rng = Rng(1);
    let mut failures = Vec::new();

    for template in TEMPLATES {
        for _ in 0..200 {
            let line = instantiate(template, &mut rng);
            if let Err(e) = assemble(&line, ctx, &mut Labels) {
                failures.push(format!("`{line}` (from `{template}`): {e}"));
                break;
            }
        }
    }

    assert!(
        failures.is_empty(),
        "invalid templates:\n{}",
        failures.join("\n")
    );
}

fn bench_assemble(c: &mut Criterion) {
    let ctx = Context::xlen64();
    check_templates(&ctx);

    let lines = corpus(3_000_000);

    let mut group = c.benchmark_group("assemble");
    group.sample_size(10);
    group.throughput(Throughput::Elements(lines.len() as u64));
    group.bench_function("3M mixed instructions", |b| {
        b.iter(|| {
            let mut sum = 0u32;
            for line in &lines {
                sum = sum.wrapping_add(assemble(black_box(line), &ctx, &mut Labels).unwrap());
            }

            sum
        })
    });
    group.finish();
}

/// The same instruction over and over, to compare the forms.
fn bench_single_forms(c: &mut Criterion) {
    let ctx = Context::xlen64();
    let mut group = c.benchmark_group("single instruction");
    group.throughput(Throughput::Elements(1));

    for line in [
        "nop",
        "add x1, x2, x3",
        "lw x5, -12(x6)",
        "beq x1, x2, 64",
        "fmadd.d f1, f2, f3, f4, rtz",
        "vsetvli x1, x2, e32, m1, ta, ma",
    ] {
        assert!(assemble(line, &ctx, &mut Labels).is_ok(), "{line}");
        group.bench_function(line, |b| {
            b.iter(|| assemble(black_box(line), &ctx, &mut Labels).unwrap())
        });
    }

    group.finish();
}

criterion_group!(benches, bench_assemble, bench_single_forms);
criterion_main!(benches);
