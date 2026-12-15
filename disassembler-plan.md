# Disassembler: implementation plan

Written on 2026-12-10 against commit `faca8fc` (Sail dump of 2026-12-08); the
status below is of 2026-12-15.

## Status

| Step | State |
|------|-------|
| 1. Model of the decoder (`ir::Decoder`, `generator/decoder.rs`) | done |
| 2. Straightforward decoder (`generator/disassembler.rs`) | done |
| 3. Tests | mostly done, see below |
| 4. Decision tree (`generator/tree.rs`) | done |
| 5. Benchmark and README | done; the table of 2^16 entries was dropped |

Not done:

- the sweep over the rules in every `cargo test` (step 3); the exhaustive check
  covers the same ground, but only in release and in about a minute,
- some of the selected words of step 3 (`c.ebreak`, `c.jalr`, `c.add`, `c.ntl.*`,
  `pause`, `ntl.*`, `lpad`) and the words of `tests/encoding.rs` and
  `tests/extensions.rs`; the round trip uses the corpus of `benches/common`,
- a helper which reads from a byte slice (see the open questions).

What was checked:

- `check_decoder`: all 16-bit and 32-bit words in RV32 and RV64 (773M decoded
  words): `decode` equals `decode_simple`, every decoded instruction encodes, and
  the word decodes to the same instruction. No differences.
- `compare_objdump`: no difference which is not explained, see the README.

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
    VSETVLI { vtype: Vtype, rs1: regidx, rd: regidx },
    FENCE { operands: FenceOperands, rs: regidx, rd: regidx },
    // ... one variant per union member
}

pub fn decode(word: u32, ctx: &Context) -> Option<Instruction>;

impl Instruction {
    pub fn encode(&self, ctx: &Context) -> Result<u32>;
}
```

The types of the fields are in `assembler::types`.

## Decisions

- Variant and type names are the ones of Sail. The types of some fields differ,
  to keep `Instruction` small (it was 32 bytes, now it is 12):
  - the five fields `vtr, ma, ta, sew, lmul` of `VSETVLI` and `VSETIVLI` are one
    field `vtype: Vtype` (`src/vtype.rs`, an accessor for each of them),
  - `fm, pred, succ` of `FENCE` are one field `operands: FenceOperands`
    (`src/fence.rs`, 2 bytes),
  - a field of one bit (`vm` and the like) is a `bool`, `true` if the bit is set,
  - an integer (`nreg`, `word_width`) is `u8`, not `usize`; `encode` converts it.

  The packed fields are listed in `PACKED` in `generator/decoder.rs`. The tag of
  `Instruction` has 2 bytes, as there are more than 256 variants, so 12 bytes
  need variants with at most 10 bytes of fields. The immediates are still
  `BitVector`s, which take 4 bytes whatever their width; making `BitVector` as
  small as its width would shrink more, but touches every use of `.val`.
- Immediates are kept as in Sail: raw bits, not sign extended, with the implicit
  zeros (`BTYPE` has 13 bits).
- Compressed instructions are separate `C_*` variants, they are not expanded to
  the base ones. `cregidx` has 3 bits, as in Sail.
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
- Sail is more lenient than objdump about some reserved fields (`fence`, the
  rounding mode of exact conversions); the decoder follows Sail.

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

### 1. Intermediate model of the decoder (done)

- The model is `ir::Decoder` (`#[serde(skip)]` in `ir::Assembler`, so the page
  does not carry it): constructors with named fields, converters (the inverse
  `encdec_*` tables), the rules `rules16` and `rules32` in the order of the
  clauses, and the trees. A rule has the width, mask, value, bindings (how each
  variable is extracted), guards and operands. It covers all 58 + 404 clauses of
  the dump.
- `generator/decoder.rs` translates each pair of a binary mapping: a constant
  adds bits to mask and value, a variable (whole or a slice such as
  `imm[10 .. 10]`) is a binding whose pieces are gathered, a function
  (`encdec_reg`, `encdec_iop`, ...) is a converter which may fail, the condition
  becomes the guards.
- Operands of the constructor: a variable, a constant (`BITYPE(imm, 0b00000,
  ...)`), a concatenation with constants (`imm @ 0b0`), a structure (`mul_op`),
  none (`()`). An unsupported construct is an error of the generator, not a
  skipped clause: a missing rule would make a later one match.
- Field names come from the clauses of `encdec`; for an argument which joins many
  variables (`ZIMOP_MOP_R`) from the assembly clause.
- Bits fixed by a converter are not in `mask`, e.g. the opcode of `UTYPE` comes
  from `encdec_uop`. A chain of rules still works, as the converter fails; step 4
  expands such converters.
- Registers (`regidx` and friends) are converters without a table: the value is
  the number. Their Sail mappings only differ for RV32E.
- Afterwards the fields are packed, and the fields of one bit become `bool`.

### 2. Straightforward decoder (done)

`generator/disassembler.rs` writes `crates/assembler/src/disassembler.rs`:
`Instruction`, `Instruction::encode` (calls the `encode_*` functions of the
assembler), `decode`, `decode_simple` (`#[doc(hidden)]`, tries the clauses one by
one, the reference for step 4), the converters and `types`. A rule of the simple
decoder is a labelled block: a failed mask, converter or guard does
`break 'rule`. The enums and structures of `assembler.rs` are `pub` with
`Debug, Clone, Copy, PartialEq, Eq`.

### 3. Tests (mostly done)

In `tests/decoder.rs`:

- selected words: `addi`, a branch with the implicit zero, `ecall`, illegal words
  (`0x0000`, all ones, bits 4:0 equal to `11111`), the ignored upper half of a
  compressed word, `c.jal` on RV32 against `c.addiw` on RV64, a disabled
  extension, a reserved rounding mode,
- the words assembled from the corpus of `benches/common` decode and encode to
  the same word,
- `vtype`, `FENCE`, bits as `bool` and the size of `Instruction`,
- `test_all_words` (`#[ignore]`, runs `check_decoder`).

Also `compare_objdump` and unit tests of the generator (`decoder.rs`, including
one on the real dump).

#### Sweep over the rules, in every `cargo test` (not done)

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

It is only a fast guard for the default test run, as the exhaustive check below
passes.

#### Exhaustive check, a separate program (done)

`crates/assembler/src/bin/check_decoder.rs`, multithreaded with
`std::thread::scope`:

- checks all compressed words (low bits not `11`, 3 * 2^14) and all 32-bit
  words (bits 1:0 are `11`, bits 4:2 are not `111`, 7 * 2^27), for both
  `Context::xlen32()` and `Context::xlen64()`,
- compares `decode` with `decode_simple`, and does the round trip: decode,
  encode, decode gives the same instruction (the words may differ in don't-care
  bits),
- the threads take chunks of words from a shared atomic counter,
- prints the first few differences and the number of all, exits with 1 if there
  are any; `--step N` checks every N-th word.

It takes 40 s on 16 threads. The test `test_all_words` runs it, and is
`#[ignore]`, as a debug build is far too slow:

    cargo test --release -p assembler --test decoder -- --ignored

Run it after changing the generator or refreshing the Sail dump.

#### Comparison with objdump (done)

`crates/assembler/src/bin/compare_objdump.rs`, see the README. The round trip
does not find a mistake made in both directions, as the decoder and the encoder
come from the same clauses; objdump is independent. The differences which were
looked at are listed in the source with their reasons.

### 4. Decision tree (done)

`generator/tree.rs`, `ir::Node`; the rules are arranged recursively from an
ordered list:

- Only the converters which fix the opcode (bits 6:0 of 32 bits, bits 1:0 and
  15:13 of 16 bits) are expanded into one rule per value; the others stay
  converters in the leaves.
- A switch tests the run of bits fixed by the most rules. A rule which fixes
  only a part of them goes to every arm it agrees with, and to `_`, where the
  bits are not marked as tested. A list of 2 rules or fewer is a leaf (ordered
  `if`s).
- The relative order of the rules is kept in every list. A fallible field
  (reserved value) falls through to the next rule of the leaf.
- The generated file grew from 12k to 48k lines, as the rules which do not fix
  the tested bits are repeated.

### 5. Benchmark (done)

`benches/decode.rs` (1M words); the results are in the README: assembled words
7.5 ns with the tree, 15.9 ns with the simple decoder; random words 19.5 ns and
33.2 ns.

A table of 2^16 entries for the compressed words was tried and dropped:
compressed words took 5.5 ns instead of 19 ns, but the table needed 2 MB (32
bytes per entry, and a quarter of the entries could never be used) and a decoder
object per context, which was not worth it. With the 12-byte `Instruction` a table
of the 3 * 2^14 possible words would take about 0.6 MB. The code is in the history
(`3ce5de1`, reverted in `933880b`).

## Open questions

- Should there be a helper reading from a byte slice, returning the instruction
  and its length?
- Should the variant know its extension and mnemonic? Not needed for now.
- Make `BitVector` as small as its width, so that `Instruction` shrinks below 12
  bytes (and a table of the compressed words becomes cheaper)?
- The sweep over the rules, see above.

## Measurements

From the encoder cases of the model at the time of writing, before expanding
operation fields, so only a rough guide:

| | 16-bit | 32-bit |
|---|---|---|
| patterns | 53 | 361 |
| distinct masks | 12 | 43 |
| overlapping pairs | 14 | 638 |
| of which one mask contains the other | 13 | 531 |

The decoder has 58 rules of 16 bits and 404 of 32 bits (the mappings are
expanded).
