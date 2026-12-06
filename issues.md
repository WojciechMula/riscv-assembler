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

A part of a guard which can't be translated is treated as met (and as not met
under a negation), so the assembler never rejects what Sail accepts. Functions
defined in Sail are inlined, together with their `if` and `match`.

Conditions which depend on the state of a hart at run time are ignored on purpose
(about 290 occurrences): the vector configuration (`get_sew()`, `get_lmul_pow()`,
checks of `vl` and `vstart`), `misa` and the CSRs `menvcfg`, `henvcfg`,
`senvcfg`. The list of such functions is `RUNTIME_DEPENDENT_FUNCTIONS` in
`resolve_conditions.rs`.

The generator prints the other parts, which are really unknown, at the debug
level ("unknown condition", 41 occurrences):

- `validDoubleRegs` (26): it loops over registers with `foreach`, and what it does
  with an odd register is chosen by a platform parameter.
- `lteq_int(vlewidth_pow_forwards(width), ...)` (14): it needs a mapping of an
  enumeration to a number.
- `amo_encoding_valid` (1): it has patterns in the parameters, and what it does
  with an odd register is also chosen by a platform parameter.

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
