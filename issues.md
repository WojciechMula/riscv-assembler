# Known issues

## Generated assembler

### Implied extensions are not known

`Extensions` is a flat set of flags, while in Sail an extension may be enabled
by another one. For instance, `c.addi` requires `Ext_Zca`, setting just `Ext_C`
is not enough. `Context` enables everything by default.

### Some conditions are not checked

A part of a guard which can't be translated is treated as met, so the assembler
never rejects what Sail accepts. It means that those parts are not enforced:
the vector configuration (`get_sew`, `get_lmul_pow`), bit tests such as
`shamt[5] == 0` (`slli` accepts a 6-bit shift amount in 32-bit mode) and the
validity helpers (`valid_load_encdec`, `zvk_check_encdec`, ...).

## Sail parser

### One condition per mapping entry

In Sail a guard on the left side applies to one direction and a guard on the
right side to the other one. `Pair::cond` stores just one of them.

## Code hygiene

### Clippy warnings in the generated code

`cargo clippy` is clean for the generator, but reports about 30 warnings for the
generated `assembler.rs`: unused variables (`tmp`, `arg2`, `arg3`), functions
with too many arguments, an unnecessary cast. They come from the code emitted by
the generator, so fixing them changes `assembler.rs`.
