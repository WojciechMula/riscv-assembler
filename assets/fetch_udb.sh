#!/bin/bash

# Copies the latest definitions of the RISC-V profiles, extensions and
# instructions from
# https://github.com/riscv/riscv-unified-db/ to the directory `udb`.
#
# The repository is checked out to `repos/riscv-unified-db`, or updated if it's
# already there.

set -e

url=https://github.com/riscv/riscv-unified-db
assets=$(dirname "$(realpath "$0")")
target=${assets}/udb
repo=${assets}/repos/riscv-unified-db

if [[ -d ${repo} ]]
then
    git -C "${repo}" pull --quiet --ff-only
else
    git clone --quiet --depth 1 --filter=blob:none --sparse ${url} "${repo}"
fi
git -C "${repo}" sparse-checkout set spec/std/isa/profile spec/std/isa/profile_release spec/std/isa/ext spec/std/isa/inst

source=${repo}/spec/std/isa

rm -rf "${target}"
mkdir -p "${target}/profile" "${target}/profile_release" "${target}/ext" "${target}/inst"
cp "${source}"/profile/*.yaml "${target}/profile/"
cp "${source}"/profile_release/*.yaml "${target}/profile_release/"
cp "${source}"/ext/*.yaml "${target}/ext/"
(cd "${source}/inst" && find . -name '*.yaml' -exec cp --parents {} "${target}/inst/" \;)
cp "${repo}/LICENSE-BSD-3-Clause-Clear.txt" "${target}/LICENSE"
git -C "${repo}" log -1 --format="${url}%ncommit %H%ndate %cs" > "${target}/VERSION"

cat "${target}/VERSION"
