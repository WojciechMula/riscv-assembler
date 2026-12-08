#!/bin/bash

# Creates `dump.sail`, the input for the generator, from the sources of
# https://github.com/riscv/sail-riscv/.
#
# The sources are checked out to `repos/sail-riscv`.

set -e

url=https://github.com/riscv/sail-riscv
assets=$(dirname "$(realpath "$0")")

sail_riscv=${assets}/repos/sail-riscv

if [[ ! -d ${sail_riscv} ]]
then
    git clone --depth 1 ${url} "${sail_riscv}"
fi

config=${sail_riscv}/build/config/rv64d_v128_e64.json

eval $(opam env)

# Configuring the project is enough to create the configuration files,
# there's no need to build the simulator.
if [[ ! -f ${config} ]]
then
    cmake -S "${sail_riscv}" -B "${sail_riscv}/build" -DCMAKE_BUILD_TYPE=Release
fi

# sail creates its cache in the current directory
cd "${assets}"

set -x

sail --project "${sail_riscv}/model/riscv.sail_project" \
     --all-modules \
     --output-sail \
     --config "${config}" > dump.sail.tmp

mv dump.sail.tmp dump.sail
git -C "${sail_riscv}" log -1 --format="${url}%ncommit %H%ndate %cs" > dump.sail.version
