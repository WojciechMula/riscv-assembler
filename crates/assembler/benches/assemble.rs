//! Assembles millions of valid instructions.
//!
//! The corpus comes from `common`.

mod common;

use assembler::Context;
use assembler::assemble;
use common::Labels;
use common::check_templates;
use common::corpus;
use criterion::Criterion;
use criterion::Throughput;
use criterion::criterion_group;
use criterion::criterion_main;
use std::hint::black_box;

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
