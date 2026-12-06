# Known issues

## Generated assembler

### Platform parameters of the extensions are not modelled

Only the rules of `hartSupports` which refer to other extensions or to `xlen` are
used. The literals `true`/`false` describe the hart the dump was made for and the
platform parameters (the vector length of `Zvl*`, `Zve*`, `priv_isa_version`,
`sys_enable_experimental_extensions`, `Za64rs`) are not known, so they are left
out. Parts of `currentlyEnabled` which depend on the state of a hart (`misa`,
`mstatus`, privilege) are assumed to be satisfied.

### Some conditions are not checked

A part of a guard which can't be translated is treated as met, so the assembler
never rejects what Sail accepts. The vector configuration (`get_sew()`,
`get_lmul_pow()`, about 205 occurrences) is ignored on purpose: it depends on
`vtype`, which is a run-time state and not known when assembling.

Other parts which are not enforced (about 110 occurrences, the generator prints
all unknown parts at the debug level):

- functions defined in Sail, which could be inlined: `validDoubleRegs` (26),
  `zilx_encoding_valid` (25), `zvk_check_encdec` and `zvk_valid_reg_overlap`
  (partly depend on the vector configuration), `zicfiss_xSSE` (reads
  `menvcfg`), `valid_load_encdec`, `lrsc_width_valid`, `amo_encoding_valid`,
  `valid_wide_*type` and a few more.
- `lteq_int(vlewidth_pow_forwards(width), ...)` (14), which needs a mapping of
  an enumeration to a number.

### The message of an instruction with alternative forms is not helpful

When none of the forms of an instruction can be assembled, the generated code
returns `invalid syntax` or `instruction is available conditionally, none of
conditions met`. The errors of the individual forms (e.g. a missing extension or
an argument which is out of range) are dropped, and the message doesn't say what
was expected.

## Sail parser

## Code hygiene

### Clippy warnings in the generated code

`cargo clippy` is clean for the generator, but reports about 30 warnings for the
generated `assembler.rs`: unused variables (`tmp`, `arg2`, `arg3`), functions
with too many arguments, an unnecessary cast. They come from the code emitted by
the generator, so fixing them changes `assembler.rs`.
