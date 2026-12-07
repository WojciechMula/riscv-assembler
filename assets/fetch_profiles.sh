#!/bin/bash

# Copies the latest definitions of the RISC-V profiles from
# https://github.com/riscv/riscv-unified-db/ to the directory `profiles`.

set -e

url=https://github.com/riscv/riscv-unified-db
target=$(dirname "$(realpath "$0")")/profiles
tmp=$(mktemp -d)
trap 'rm -rf "${tmp}"' EXIT

git clone --quiet --depth 1 --filter=blob:none --sparse ${url} "${tmp}/repo"
git -C "${tmp}/repo" sparse-checkout set spec/std/isa/profile spec/std/isa/profile_release

source=${tmp}/repo/spec/std/isa

rm -rf "${target}"
mkdir -p "${target}/profile" "${target}/profile_release"
cp "${source}"/profile/*.yaml "${target}/profile/"
cp "${source}"/profile_release/*.yaml "${target}/profile_release/"
cp "${tmp}/repo/LICENSE-BSD-3-Clause-Clear.txt" "${target}/LICENSE"
git -C "${tmp}/repo" log -1 --format="${url}%ncommit %H%ndate %cs" > "${target}/VERSION"

cat "${target}/VERSION"
