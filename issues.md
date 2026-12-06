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

### The range of the immediate of `lui` and `auipc` is unclear

`lui x7, 774341` is rejected ("774341 is outside the range -524288..524287"),
because the Sail mapping uses `hex_bits_signed_20` and the immediate is checked as
a signed 20-bit number. The Sail model does not distinguish the signed and the
unsigned form, so the definition would have to be patched to accept the unsigned
range 0 to 2^20-1 as well. The benchmark uses the signed range.

## Assembler parser

The assembler parses the text by hand, without a lexer (`parser.rs`, the helpers in
`sail_functions.rs` and the generated `parse_args_*`). Each item was reproduced
with the current build.

### The messages about numbers are wrong

- `optional_signed` and `optional_unsigned_nonzero` treat every error as "the
  immediate is left out". A value out of range is only found later as junk
  (`c.nop 64` gives "unexpected `64`"), and `jr x1` gives "'x1': expected an
  usigned number". `jr rs1` and `jalr rs1`, the usual shorthands, are not accepted
  at all, only `jr imm(rs1)` and `jalr rd, imm(rs1)`. Check whether the Sail model
  defines them.

### `fence` takes no operands

`fence` assembles to `fence iorw, iorw`, and `fence rw, rw` is rejected with
"unexpected `rw, rw`" (it used to be accepted and encoded as `iorw, iorw`). The
predecessor and successor sets are not modelled.

### The Sail model separates two operands with a space

`vfwmaccbf16.vf vd, fs1 vs2` is what the model's mapping says (`spc` instead of
`sep` between `freg_name(vs1)` and `vreg_name(vs2)`, line 50405 of `dump.sail`), so
the assembler follows it. Probably a mistake in the model, `vfwmaccbf16.vf vd, fs1,
vs2` is rejected.

## Sail parser
