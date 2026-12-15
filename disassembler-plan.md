# Disassembler: implementation plan

Status: steps 1, 2 and 4 done, step 5 has the benchmark, step 3 mostly done: `tests/decoder.rs`, `Instruction::encode`
and `check_decoder` exist; the sweep over the rules and the `objdump` comparison
are not written. Written on
2026-12-10 against commit `faca8fc` (Sail dump of 2026-12-08).

## Goal

A fast decoder from an instruction word to a structure which mirrors
`union instruction` of the Sail spec. Text output (assembly syntax,
pseudoinstructions) is out of scope.

```rust
pub enum Instruction {
    UTYPE { imm: BitVector<20>, rd: regidx, op: uop },
    BTYPE { imm: BitVector<13>, rs2: regidx, rs1: regidx, op: bop },
    ITYPE { imm: BitVector<12>, rs1: regidx, rd: regidx, op: iop },
    ECALL,
    C_NTL { op: ntl_type },
    C_ADDI4SPN { rd: cregidx, nzimm: BitVector<8> },
    // ... one variant per union member
}

pub fn decode(word: u32, ctx: &Context) -> Option<Instruction>;
```

## Decisions

- Variant and type names are the ones of Sail, with one exception: the five fields
  `vtr, ma, ta, sew, lmul` of `VSETVLI` and `VSETIVLI` are packed into one field
  `vtype: Vtype` (`src/vtype.rs`, a `BitVector<11>` with an accessor for each
  field). They made these two variants 22 and 25 bytes, and `Instruction` 32 bytes;
  now it is 12. `fm, pred, succ` of `FENCE` are packed too (`FenceOperands`,
  `src/fence.rs`, 2 bytes), and the integers are `u8`, not `usize`. See `PACKED`
  in `generator/decoder.rs`. The fields of one bit (`vm` and the like) are `bool`
  (`true` if the bit is set), as a `BitVector` takes 4 bytes. The tag has 2 bytes,
  as there are more than 256 variants, so 12 bytes need variants with at most 10
  bytes of fields. The immediates are still `BitVector`s of 4 bytes.
- Immediates are kept as in Sail: raw bits, not sign extended, with the implicit
  zeros (`BTYPE` has 13 bits).
- Compressed instructions are separate `C_*` variants, they are not expanded to
  the base ones.
- The decoder is generated from the mappings `encdec` and `encdec_compressed`,
  not by inverting the encoders of the assembler.
- The order of the clauses is the priority: the first matching one wins, as in
  Sail. Patterns are not sorted by how specific they are.
- `ILLEGAL` and `C_ILLEGAL` are not variants, `decode` returns `None`.
- The length is not stored: `word & 0b11 != 0b11` means 16 bits. For such a word
  the upper 16 bits are ignored.
- The context is respected: an instruction of a disabled extension or of the
  other `xlen` does not match. Conditions which depend on the state of a hart
  are treated as met, as in the assembler (see `issues.md`).

## What exists already

| What | Where |
|------|-------|
| `union instruction` with resolved types | `initialize` in `generator.rs` |
| Binary mappings as ordered pairs (value, bits, condition) | `BinaryMapping`, `collect_binary_mappings` |
| Constants joined in concatenations | `join_constants` |
| Enumerations and structures | `resolve_enums.rs`, `resolve_structs.rs` |
| Translation of conditions to `ir::Expr` | `resolve_conditions.rs`, `lower.rs` |
| `regidx`, `cregidx` and other index types | `sail_types.rs` |

The dump has `val encdec : instruction <-> bitvector(32)` and
`val encdec_compressed : instruction <-> bitvector(16)`.

## Steps

Each step ends with passing tests and `cargo fmt`.

### 1. Intermediate model of the decoder

Done. Notes from the implementation:

- The model is `ir::Decoder` (`#[serde(skip)]` in `ir::Assembler`, so the page does
  not carry it): constructors with named fields, converters (the inverse
  `encdec_*` tables) and the rules `rules16` and `rules32`. It covers all 58 + 404
  clauses of the dump.
- Field names come from the clauses of `encdec`; for an argument which joins many
  variables (`ZIMOP_MOP_R`) from the assembly clause.
- Bits fixed by a converter are not in `mask`, e.g. the opcode of `UTYPE` comes
  from `encdec_uop`. A chain of rules still works, as the converter fails. For
  step 4 such converters have to be expanded.
- Registers (`regidx` and friends) are converters without a table: the value is
  the number. Their Sail mappings only differ for RV32E.

In `ir.rs` add:

- the variants of `Instruction`: name and typed fields,
- the decoding rules, in the order of the clauses: width (16 or 32), mask,
  value, extraction of each field, guards, constructor.

Types of the fields come from the union. Their names are not declared there,
take them from the variables of the `encdec` clauses. If clauses of one
constructor use different names (check this), pick the ones of the first clause
or of the `execute` clause.

A new module `generator/decoder.rs` translates each pair of a binary mapping:

- a constant adds bits to mask and value,
- a variable, whole or a slice (`imm[10 .. 10]`), is a piece of a field; the
  pieces of a field are gathered together,
- a function (`encdec_reg`, `encdec_iop`, ...) maps bits to a value, and may
  fail,
- the condition becomes the guards.

Cases to handle in the constructor arguments:

- a constant (`BITYPE(imm, 0b00000, ...)`): nothing to extract,
- a concatenation with constants (`BITYPE(imm @ 0b0, ...)`): append the bits,
- a structure (`mul_op`), decoded by `encdec_mul_op`,
- `()`: a variant without fields.

An unsupported construct has to be an error of the generator, not a skipped
clause: a missing rule would make a later one match.

### 2. Straightforward decoder

Done. `generator/disassembler.rs` writes `crates/assembler/src/disassembler.rs`
(`Instruction`, `decode`, `decode16_simple`, `decode32_simple`, `types`). A rule is
a labelled block: a failed mask, converter or guard does `break 'rule`. `decode`
calls the simple decoders for now. The enums and structures of `assembler.rs` are
now `pub` with `Debug, Clone, Copy, PartialEq, Eq`, and `types` re-exports them.

Generate `crates/assembler/src/disassembler.rs`:

- the enum `Instruction`,
- inverse mappings `bits -> Option<value>` for the used `encdec_*` functions,
- `decode16` and `decode32` as ordered chains of `if w & MASK == VALUE`.

This is slow, but easy to check, and stays useful as the reference for step 4.
Make `Instruction` and the types of its fields public (`lib.rs`). The
enumerations can stay in `assembler.rs` and be re-exported.

### 3. Tests

- Selected words per instruction format, including the traps:
  - `0x0000` is `None`,
  - `c.jal` on RV32 and `c.addiw` on RV64,
  - `c.ebreak`, `c.jalr`, `c.add` and `c.ntl.*`,
  - `pause`, `ntl.*`, `lpad`, which are special forms of other instructions,
  - reserved values of enum fields, e.g. a bad rounding mode,
  - a disabled extension.
- Words produced by `assemble` for the instructions of
  `tests/encoding.rs`, `tests/extensions.rs` and `benches/common` decode to the
  expected variant.
- Generate `Instruction::encode` (or call the `encode_*` functions) for the
  round trip: decode, encode, decode gives the same value. The words may differ
  in don't-care bits.
- The sweep over the rules and the exhaustive check, see below.
- A few words of the other lengths: a word with bits 4:0 equal to `11111` is
  `None`.
- Compare with `objdump`, as the round trip does not find mistakes made in both
  directions. Done: `src/bin/compare_objdump.rs`, see the README.

#### Sweep over the rules, in every `cargo test`

Not done yet. The exhaustive check below passes (773M words decoded in both modes,
40 s on 16 threads), so the sweep is only a fast guard for the default test run.

For each rule, sweep one field at a time through all its values and keep each
of the other fields at one of its fixed values, in all combinations. For `add`
that is `3 * 4 * 32 = 384` words instead of `32^3`.

The fixed values of a field are zeros, ones, and every constant which a guard
or an overlapping rule mentions for these bits (e.g. 2 for `sp`). The generator
knows the rules, so it generates this list. Without the extra values a special
case in the middle of a range, such as `c.addi16sp` among `c.lui`, may be
missed.

The sweep builds only words which should match. To catch a decoder which
accepts too much, also flip each fixed bit of every sample.

#### Exhaustive check, a separate program

`crates/assembler/src/bin/check_decoder.rs`, multithreaded with
`std::thread::scope` (no new dependencies):

- checks all compressed words (low bits not `11`, 3 * 2^14) and all 32-bit
  words (bits 1:0 are `11`, bits 4:2 are not `111`, 7 * 2^27),
- for both `Context::xlen32()` and `Context::xlen64()`,
- does the round trip, and after step 4 compares the tree with the simple
  decoder,
- the threads take chunks of words from a shared atomic counter, as the cost of
  a word depends on its opcode,
- prints the first few differences and the number of all, exits with 1 if
  there are any.

A binary sees only the public API of the library, so the simple decoder has to
be exported, as `#[doc(hidden)]` or behind a feature.

A test in `tests/decoder.rs` runs the program with
`std::process::Command::new(env!("CARGO_BIN_EXE_check_decoder"))` and asserts
that it succeeds. The test is `#[ignore]`: the program is built in the same
profile as the test, and a debug build is far too slow.

    cargo test --release -p assembler --test decoder -- --ignored

Run it after changing the generator or refreshing the Sail dump.

### 4. Decision tree

Done (`generator/tree.rs`, `ir::Node`). Notes:

- Only the converters which fix the opcode (bits 6:0 of 32 bits, bits 1:0 and
  15:13 of 16 bits) are expanded into one rule per value; the others stay
  converters in the leaves.
- A switch tests the run of bits fixed by the most rules. A rule which fixes
  only a part of them goes to every arm it agrees with, and to `_`, where the bits
  are not marked as tested. A list of 2 rules or fewer is a leaf.
- `check_decoder` compares `decode` with `decode_simple` on all words: no
  differences. The generated file grew from 12k to 48k lines, as the rules which
  do not fix the tested bits are repeated.
- `benches/decode.rs` (1M words): assembled words 8 ns with the tree, 18 ns
  simple; random words 20 ns and 32 ns. The table of 2^16 entries was not tried.

Replace the chains with nested `match`es, generated recursively from an ordered
list of rules:

1. Find the bits fixed in all rules of the list.
2. If there are some not tested yet, `match` on them and recurse on each group.
3. Otherwise split by a field which most rules fix. A rule which does not fix
   it goes into every branch it can match.
4. A small list, or one which can't be split, becomes ordered `if`s.

The relative order of the rules must be preserved in every list. Expected first
levels: bits 6:2 then `funct3` for 32 bits, bits 1:0 and 15:13 for 16 bits.
A fallible field (reserved value) falls through to the next rule of the leaf.

Enum fields which select the instruction (`encdec_lsop(op)` of `vlm`/`vsm`
gives the whole opcode) may be expanded into one rule per value, so that the
tree can switch on these bits.

Check: all compressed and 32-bit words (as in step 3) decode exactly as in
step 2.

### 5. Benchmark

`benches/decode.rs` has the results. A table of 2^16 entries was tried and
dropped: compressed words took 5.5 ns instead of 19 ns, but the table needs 2 MB
(32 bytes per entry) and a decoder object per context, which is not worth it.
The code is in the history (`3ce5de1`).


## Open questions

- `cregidx`: keep it as Sail does (3 bits, the proposal) or widen to `regidx`?
- Should there be a helper reading from a byte slice, returning the instruction
  and its length?
- Should the variant know its extension and mnemonic? Not needed for now.

## Measurements

From the encoder cases of the current model, before expanding operation fields,
so only a rough guide:

| | 16-bit | 32-bit |
|---|---|---|
| patterns | 53 | 361 |
| distinct masks | 12 | 43 |
| overlapping pairs | 14 | 638 |
| of which one mask contains the other | 13 | 531 |
