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
