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

`lui x7, 774341` is rejected with "774341 exceedes 2^20-1", although 774341 is
below 2^20. It seems that the immediate is checked as a signed 20-bit number
(-2^19 to 2^19-1), and the message is wrong. Check what the Sail mapping accepts:
if it's the unsigned range 0 to 2^20-1, the check is too strict. Either way the
message needs fixing (it also has a typo and an unbalanced parenthesis). The
benchmark uses the signed range.

## Assembler parser

The assembler parses the text by hand, without a lexer (`parser.rs`, the helpers in
`sail_functions.rs` and the generated `parse_args_*`). Each item was reproduced
with the current build.

### Negative numeric offsets are rejected where a label is expected

`j -8` and `beqz x1, -8` fail with "expected a label", while `j 8` works and so do
`beq x1, x2, -8` and `jal x1, -8`. `resolve_label` reads a label (letters, digits
and `_`) before it tries a number, so the sign is never seen.

### Spaces inside `offset(base)` are handled inconsistently

`lw x1, 4 (x2)`, `lw x1, 4( x2 )` and `lw x1, 4(x2 )` are rejected, but `flw` and
`sw` accept the same spaces. Some of the generated parsers call `skip_ws` around
the parentheses and some don't.

### A line with leading spaces reports an empty mnemonic

` add x1, x2, x3` fails with "`` is not a recognized instruction". The leading
spaces should be skipped, or at least the message should show the text.

### The messages about numbers are wrong

- A range of an N-bit signed immediate is reported as `2^N-1` and `-2^N`, but it is
  `2^(N-1)-1` and `-2^(N-1)`: `addi x1, x2, 4096` says "exceedes 2^12-1)". There is
  a typo and an unbalanced parenthesis too. This is also the reason for the `lui`
  entry above.
- `optional_signed` and `optional_unsigned_nonzero` treat every error as "the
  immediate is left out". A value out of range is only found later as junk
  (`c.nop 64` gives "unexpected `64`"), and `jr x1` gives "'x1': expected an
  usigned number". `jr rs1` and `jalr rs1`, the usual shorthands, are not accepted
  at all, only `jr imm(rs1)` and `jalr rd, imm(rs1)`. Check whether the Sail model
  defines them.

### A wrong number of operands is reported as a syntax error

`add x1, x2` fails with "expected ','", and `fadd.s f1, f2, f3` too, where it's the
missing rounding mode. Splitting the line into operands first gave "`add` takes 3
operands, got 2" and an arity check per variant, but it needed special cases for
the optional vector mask, `vsetvli` and optional immediates (commits `c9aa3a4` and
`20ade1d`, reverted in `0741b6d` and `aefdba6`). A cheaper way may be to count the
commas for the message only when parsing fails.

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
