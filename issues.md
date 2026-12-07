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
  with an odd register is also chosen by a platform parameter. This one has
  serious effects, see below.

### Atomic memory operations are not checked at all

The whole condition of the AMO instructions is `amo_encoding_valid`, so all
checks of 200 mnemonics (`amoadd`, `amoswap`, ..., `amocas`) are lost, also those
which could be translated:

- the extensions `Zaamo`, `Zacas` and `Zabha` are not required,
- the width is not limited by XLEN, e.g. `amoadd.d a0, a2, (a1)` is accepted in
  the 32-bit mode.

### `zext.h` can't be assembled in the 64-bit mode

It has different encodings in the 32-bit and 64-bit modes, but both cases have
the same arguments. The generated `if` ladder checks the condition of the first
one and returns its error, the second one is never tried:

    zext.h a0, a1   # requires 32-bit mode (the context is 64-bit)

GNU as gives 0x0805c53b.

### Some mnemonics can never be assembled

Mnemonics are built from all combinations of their parts, and the conditions
reject some of them in every mode. They are recognized, so the error is about an
argument (or just "invalid encoding") instead of an unknown instruction. There
are 39 of them: `flb`, `fsb`, `ldu`, `hlv.du`, `hlvx.{b,bu,h,w,d,du}`,
`{lr,sc}.{b,h}[.aq|.rl|.aqrl]`, `ssamoswap.{b,h}[.aq|.rl|.aqrl]`,
`lxb`, `lxbu`, `lxdu`, `lxsdu` and `lxsuwdu`.

## Differences from GNU as

- Operands can't be expressions or symbols, e.g. `addi a0, a1, 1+1`.
- The `-1` of `beqi` and `bnei` is matched as text, so `-0x1` is rejected. What
  GNU as does with it wasn't checked, as the tested version (2.47) doesn't know
  the extension `Zibi`.

## Instruction browser

### Hand-written functions are repeated

The functions of `sail_functions.rs` and the parsers of operands are written once
more in `web/model.js`. Nothing checks automatically that the page encodes
instructions as the assembler does.

### The numeric syntax rejects the special values

When a mnemonic has a syntax for one fixed value and another one for any number,
e.g. `beqi rs1, -1, imm` or `vmsltu.vi vd, vs2, 0`, the page rejects that value
typed into the numeric syntax. The assembler accepts the same text, as it selects
the other syntax.

## Sail parser
