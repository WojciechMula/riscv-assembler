#!/usr/bin/env bash
# Compares the 3M mixed instructions case with GNU as, files live in /dev/shm.
# Usage: compare.sh [runs]   (default 3)
set -euo pipefail

runs=${1:-3}
as=${AS:-riscv64-unknown-elf-as}
march=${MARCH:-rv64gcv_zba_zbb_zbs_zicsr}
dir=$(mktemp -d /dev/shm/riscv-compare.XXXXXX)
trap 'rm -rf "$dir"' EXIT

cd "$(dirname "$0")/../../.."
cargo bench -q -p assembler --bench compare -- dump "$dir/in.s"

TIMEFORMAT='%R s'
for ((i = 1; i <= runs; i++)); do
    echo -n "gas ($as): "
    time "$as" -march="$march" -o /dev/null "$dir/in.s"
done

for ((i = 1; i <= runs; i++)); do
    echo -n "ours: "
    cargo bench -q -p assembler --bench compare -- time
done
