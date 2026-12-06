# Known issues

## Generated assembler

### Implied extensions are not known

`Extensions` is a flat set of flags, while in Sail an extension may be enabled
by another one. For instance, `c.addi` requires `Ext_Zca`, setting just `Ext_C`
is not enough. `Context` enables everything by default.

### Typo in error messages

"requried extension" (`generator/resolve_conditions.rs`).

### Unsupported conditions are only logged

`emit_condition` warns about a condition it can't translate and drops it. It
also looks only at the operands of the top-level `and_bool`/`or_bool`, nested
expressions are not resolved. Dropping an operand of `or_bool` makes the check
stricter than the original one.

Because of that some instructions, mostly vector ones, don't check any extension:
their condition is an `or_bool` of `and_bool`s, e.g. `vsha2ms.vv`.

## Sail parser

### Errors silently swallowed

- `fixup_argument` (`generator.rs`) ignores a failure of `get_enum`.
- `resolve_string_enums` and `resolve_bitvector_enums`
  (`generator/resolve_enums.rs`) skip mappings which fail to load.

### One condition per mapping entry

In Sail a guard on the left side applies to one direction and a guard on the
right side to the other one. `Pair::cond` stores just one of them.

### Mixed `^` and `@`

`a ^ b @ c` is accepted, `a @ b ^ c` leaves `^ c` unconsumed.

### Definitions recognised by name

`register`, `overload`, `let`, `default` and `infix*` are not keywords of the
lexer, `sail/index.rs` matches them by name to find where the previous
definition ends. A new kind of top-level definition would be appended to the
preceding one.

### Expanded and raw mappings are easy to confuse

`Sail::mapping` and `Sail::string_mapping` return definitions as written. The
generator usually needs `load_mapping`/`load_string_mapping`, but using the
wrong function still compiles.

### Repeated parsing

`get_enum` and the mapping getters parse the definition again on every call.

## Code hygiene

- `test_join_bitvectors` (`model/bitvector_utils.rs`) lacks `#[test]`, it never
  runs.
- `cargo clippy --all-targets` reports a few warnings, e.g. a duplicated
  attribute in `sail/token.rs` and assertions which are always false in
  `generator/expand_mnemonics.rs`.
- The generator writes unformatted code, `cargo fmt` has to be run afterwards.
