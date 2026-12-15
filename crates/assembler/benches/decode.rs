//! Decodes millions of words: the ones assembled from the corpus of `common`,
//! and random ones (mostly illegal). The decision tree is compared with the
//! simple decoder, which tries the clauses of Sail one by one.

mod common;

use assembler::Context;
use assembler::assemble;
use assembler::decode;
use assembler::decode_simple;
use common::Labels;
use common::check_templates;
use common::corpus;
use criterion::Criterion;
use criterion::Throughput;
use criterion::criterion_group;
use criterion::criterion_main;
use std::hint::black_box;

const COUNT: usize = 1_000_000;

fn random_words(count: usize) -> Vec<u32> {
    // xorshift, deterministic
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;

    (0..count)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;

            (state >> 16) as u32
        })
        .collect()
}

fn bench_decode(c: &mut Criterion) {
    let ctx = Context::xlen64();
    check_templates(&ctx);

    let assembled: Vec<u32> = corpus(COUNT)
        .iter()
        .map(|line| assemble(line, &ctx, &mut Labels).unwrap())
        .collect();
    let random = random_words(COUNT);

    let mut group = c.benchmark_group("decode");
    group.sample_size(10);
    group.throughput(Throughput::Elements(COUNT as u64));

    for (name, words) in [("assembled", &assembled), ("random", &random)] {
        group.bench_function(format!("{name}, tree"), |b| {
            b.iter(|| {
                let mut found = 0_usize;
                for &word in words {
                    found += decode(black_box(word), &ctx).is_some() as usize;
                }

                found
            })
        });
        group.bench_function(format!("{name}, simple"), |b| {
            b.iter(|| {
                let mut found = 0_usize;
                for &word in words {
                    found += decode_simple(black_box(word), &ctx).is_some() as usize;
                }

                found
            })
        });
    }

    group.finish();
}

criterion_group!(benches, bench_decode);
criterion_main!(benches);
