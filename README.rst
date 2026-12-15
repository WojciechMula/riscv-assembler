================================================================================
                RISC-V assembler based on Sail spec
================================================================================

This is a programming library providing a procedure for converting **a single
RISC-V instruction** into its binary representation::

    fn assemble(asm: &str) -> Result<u32, ErrorType>

The input is assumed to be trimmed (the result of ``str.trim()``): without
leading spaces or comments.

For example::

    let instr = assemble("addi x1, x2, 42").expect("this should be a valid instr")

The goal of this project is to use `The Formal Specification of RISC-V 
<https://github.com/riscv/sail-riscv/>`_ to obtain the expected assembler
syntax and appropriate binary representation. The spec uses `Sail language
<https://github.com/rems-project/sail>`_.

The major goal when creating this library was to minimize the amount of
manual work. Ideally, refreshing the parser with the latest spec would not
require any manual work.

Instruction browser
--------------------------------------------------------------------------------

The generator also writes ``target/instructions.html``, a standalone page which
lists all instructions in a table (mode, compressed, extension, operands and the
fixed bits of the encoding) and shows how the encoding changes with the
operands, the mode and the extensions. The mode and extensions can be set from
a RISC-V profile. Instructions can be searched by names and by encodings, such
as ``0x00b50533`` or ``0b0110011``, where ``x`` stands for any value and ``_`` may group the digits. The second view of the page lists the extensions, with links to
their descriptions and the relations between them, as in
``is_extension_supported`` and ``is_extension_enabled``::

    cargo run -p generator

Open the file in a browser, no server is needed. Both the page and the assembler
are generated from the same intermediate model (``crates/generator/src/ir.rs``).
The hand-written functions of ``sail_functions.rs`` are repeated in
``crates/generator/web/model.js``, so the two have to be kept in step.

Cross-checking the encodings
--------------------------------------------------------------------------------

The binary encodings obtained from Sail can be compared with the ones in
`riscv-unified-db <https://github.com/riscv/riscv-unified-db/>`_::

    cargo run -p generator --bin check_udb

The tool compares the bits which do not depend on operands, for the instructions
present in both sources, and exits with 1 if they differ. See ``assets/README.rst``
for the details.

The decoder (``assembler::decode``) is generated from the same Sail mappings. To
check it on all instruction words of both modes (about a minute)::

    cargo run --release -p assembler --bin check_decoder

Every decoded instruction has to encode and decode to itself. The same program
runs as an ignored test: ``cargo test --release -p assembler --test decoder -- --ignored``.

As the decoder and the encoder come from the same Sail clauses, a mistake in the
clauses would not be found by that check. The decoder can be compared with GNU
objdump, which has its own tables::

    cargo run --release -p assembler --bin compare_objdump

It disassembles random words (and all 16-bit ones) for the extensions known to
both, lists the words which only one of them recognises, and checks that a decoded
instruction encoded again looks the same to objdump. The differences which were
looked at are listed in the source, with their reasons: objdump is more strict
about reserved fields of ``fence`` and about the rounding mode of exact
conversions, and Zvabd is encoded differently in Sail and in binutils 2.47.

Performance
--------------------------------------------------------------------------------

Assembling 3 million mixed instructions (integer, M, A, F, D, bit manipulation,
compressed, pseudo and vector ones), compared with GNU as 2.47 on AMD Ryzen 7
7730U, the best of 3 runs:

================================  ==========  ================
assembler                         time        per instruction
================================  ==========  ================
this library, encoding only       0.22 s      75 ns
this library, with the ELF        0.23 s      76 ns
``riscv64-unknown-elf-as``        3.53 s      1176 ns
================================  ==========  ================

This is about 16 times faster. The comparison isn't entirely like for like: GNU
as also parses the source, handles symbols and builds sections, while this
library gets already split instructions. "With the ELF" additionally writes a
relocatable object (one ``.text`` section and a symbol) using the ``object``
crate. The assembly file is placed in ``/dev/shm`` and the object file goes to
``/dev/null``.

To reproduce::

    cargo bench -p assembler --bench compare

The ``assemble`` benchmark (criterion) measures the library alone.

Decoding 1 million words on the same CPU (``cargo bench -p assembler --bench
decode``, criterion, the median of 10 runs):

==============================  ==========  ================
words                           ``decode``  simple decoder
==============================  ==========  ================
assembled from the corpus       7.5 ns      15.9 ns
random (mostly illegal)         19.5 ns     33.2 ns
==============================  ==========  ================

``decode`` uses a decision tree over the bits fixed by the Sail clauses. The
simple decoder tries the clauses one by one, in the order of Sail; it is the
reference which ``check_decoder`` compares ``decode`` with. The assembled words
come from the same corpus as in the assembling benchmark. About three quarters of
the random words are compressed ones, and the tree is slower for them (about
19 ns per compressed word, measured separately). An instruction takes 12 bytes.
