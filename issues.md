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
never rejects what Sail accepts.

Conditions which depend on the state of a hart at run time are ignored on purpose
(about 230 occurrences): the vector configuration (`get_sew()`, `get_lmul_pow()`,
checks of `vl` and `vstart`) and the CSRs `menvcfg`, `henvcfg`, `senvcfg`. The
list of such functions is `RUNTIME_DEPENDENT_FUNCTIONS` in
`resolve_conditions.rs`.

The generator prints the other parts, which are really unknown, at the debug
level ("unknown condition", 84 occurrences):

- functions defined in Sail, which could be inlined: `validDoubleRegs` (26),
  `zilx_encoding_valid` (25), `valid_load_encdec`, `lrsc_width_valid`,
  `float_load_store_width_supported`, `amo_encoding_valid`,
  `valid_wide_*type`, `valid_widening_fp_conversion`,
  `valid_narrowing_fp_conversion`, `virtual_memory_supported`.
- `lteq_int(vlewidth_pow_forwards(width), ...)` (14), which needs a mapping of
  an enumeration to a number.
- `eq_anything(funct6, ZVK_...)` (4), a comparison with an enumeration label.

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
