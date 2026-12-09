================================================================================
                Obtaining input for the generator
================================================================================

Please run `./prepare.sh` (or see what's there).

The script checks out https://github.com/riscv/sail-riscv/ to
`repos/sail-riscv`; an existing checkout is not updated. Besides `dump.sail`
it creates `dump.sail.version` with the commit of the checkout, the generator
needs both files.

Prerequirements:

* installed `sail` binary, available through `opam`
* `git` and `cmake` (plus a C++ compiler)


RISC-V unified database
-----------------------

The directory `udb` holds the definitions of profiles, extensions and instructions from
https://github.com/riscv/riscv-unified-db/, they are used by the instruction
browser. Run `./fetch_udb.sh` to update them to the latest version.
The repository is checked out to `repos/riscv-unified-db`.

The encodings of the instructions in the two sources can be compared with::

    cargo run -p generator --bin check_udb

The tool compares the bits which don't depend on operands, for the instructions
known to both Sail and the database (the others are listed in `issues.md`). The
exit code is 1 if they differ; `-v` lists also the instructions for which Sail
fixes more bits than the database (e.g. `aq` and `rl` of `lr.w.aq`). Where the
database has an encoding for each XLEN, only the bits fixed in both are
compared, because Sail checks some of them (such as the top bit of a shift
amount in RV32) with a guard.
