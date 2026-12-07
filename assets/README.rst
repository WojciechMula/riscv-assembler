================================================================================
                Obtaining input for the generator
================================================================================

Please run `./prepare.sh` (or see what's there).

Prerequirements:

* checked out https://github.com/riscv/sail-riscv/
* run `./build_simulators.sh` in the `sail-riscv` project to create
  configuration files
* installed `sail` binary, it should be available in your path


RISC-V profiles
---------------

The directory `profiles` holds the definitions of profiles from
https://github.com/riscv/riscv-unified-db/, they are used by the instruction
browser. Run `./fetch_profiles.sh` to update them to the latest version.
