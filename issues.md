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
level ("unknown condition", 40 occurrences):

- `validDoubleRegs` (26): it loops over registers with `foreach`, and what it does
  with an odd register is chosen by a platform parameter.
- `lteq_int(vlewidth_pow_forwards(width), ...)` (14): it needs a mapping of an
  enumeration to a number.

### Some mnemonics can never be assembled

Mnemonics are built from all combinations of their parts, and the conditions
reject some of them in every mode. They are recognized, so the error is about an
argument (or just "invalid encoding") instead of an unknown instruction. There
are 75 of them: `flb`, `fsb`, `ldu`, `hlv.du`, `hlvx.{b,bu,h,w,d,du}`,
`{lr,sc}.{b,h}[.aq|.rl|.aqrl]`, `ssamoswap.{b,h}[.aq|.rl|.aqrl]`,
`amo{add,and,max,maxu,min,minu,or,swap,xor}.q[.aq|.rl|.aqrl]` (they need 128-bit
registers), `lxb`, `lxbu`, `lxdu`, `lxsdu` and `lxsuwdu`.

### Messages of shared conditions are hard to read

One encoder serves many mnemonics, and its message describes the whole condition,
also the parts which concern other mnemonics, e.g. for `amoadd.w` without Zaamo:
"(argument `op` must be AMOCAS and required extension Zacas) or (not (argument
`op` must be AMOCAS) and required extension Zaamo)".

## Differences from GNU as

- Operands can't be expressions or symbols, e.g. `addi a0, a1, 1+1`.
- The `-1` of `beqi` and `bnei` is matched as text, so `-0x1` is rejected. What
  GNU as does with it wasn't checked, as the tested version (2.47) doesn't know
  the extension `Zibi`.
- `jal rd, offset` takes only a number, not a label: `jal ra, target` is rejected
  ("expected a number"), while `jal target` and `j target` accept it.
- `jalr rd, rs, offset` is rejected, only `jalr rd, offset(rs)` is accepted. The
  list of pseudoinstructions of riscv-asm-manual doesn't have this form.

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

### Extensions implied by other ones prevent colouring

A mnemonic is coloured, and has the extension in the table, only if its
requirements name exactly one extension. `amoadd.b` and the other byte and
halfword atomics require Zaamo and Zabha, but Zabha depends on Zaamo, so they
could be assigned to Zabha alone. This means dropping the extensions implied by
other ones from the same list. `amocas.b` and `amocas.h` would stay unassigned,
as Zacas and Zabha don't depend on each other.

More generally, most mnemonics are not coloured, e.g. when any of several
extensions provides them (`Zve32x` or `Zve64x`). Assigning them to families,
such as V, F or M, would be a possibility.

### Profiles

Only the mandatory extensions are selected, there is no way to add the optional
ones. Some instructions have no requirements at all, e.g. `mret`, `sret` and
`wfi`, so they are available in every profile, also in RVI20.

The definitions come from riscv-unified-db and differ from what GNU as 2.47 does
for `-march=rvb23u64` and `rvb23s64`: GNU as also enables e.g. `Zfhmin` and
`Supm`, which are optional in the definition of RVB23U64.


### Instructions missing from the Sail model

riscv-unified-db defines instructions which are not in the Sail dump
(sail-riscv d5310f5, 2026-12-08), so the assembler cannot produce them. The
names were compared literally; the templated ones (`amoadd.<%= size %>…`) were
left out.

| Group | Mnemonics | Remark |
|---|---|---|
| Q (quad-precision float) | `fadd.q`, `fcvt.*.q`, `flq`, `fsq`, `fli.q`, … (about 45) | Sail has only `.s`, `.d` and `.h`. |
| Zcmp and Zcmt | `cm.push`, `cm.pop`, `cm.popret`, `cm.popretz`, `cm.mva01s`, `cm.mvsa01`, `cm.jt`, `cm.jalt` | No `Zcmp` or `Zcmt` in the model. Ratified and supported by GNU as, so probably the most useful group. |
| Zalasr (load-acquire, store-release) | `lb.aq`, `lh.aq`, `lw.aq`, `ld.aq`, `sb.rl`, `sh.rl`, `sw.rl`, `sd.rl`, and the `.aqrl` forms | |
| Debug and non-maskable interrupts | `dret`, `mnret` | `dret` is from the Debug specification, `mnret` from Smrnmi. |
| Control transfer records | `sctrclr` | |
| New vector extensions | `vzip.vv`, `vunzipe.v`, `vunzipo.v`, `vpaire.vv`, `vpairo.vv`, `vdot4a*`, `vfbdota.vv`, `vfext.vf2`, `vfncvt*.q`, `vfncvtbf16.sat.f.f.w` | |

The gap is in the model, not in the generator. The `match` and `assembly` fields
of the unified-db files could be used to define the simple ones by hand, e.g. in
`assets/pseudoinstructions.sail`.
