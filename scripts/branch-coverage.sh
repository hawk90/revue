#!/bin/sh
# Branch coverage of the library code (#1834).
#
#   scripts/branch-coverage.sh OUT_DIR
#
# Runs the whole test suite once under `cargo +nightly llvm-cov` with
# `--branch` (unstable, nightly only), then writes:
#   OUT_DIR/report.txt   per-file region, function, line and branch counts
#   OUT_DIR/export.json  llvm-cov's JSON export, with every branch's counts
#
# The report is made here with llvm-cov itself rather than by cargo-llvm-cov:
# nightly cargo puts test binaries under target/.../build/<pkg>/<hash>/out/,
# where cargo-llvm-cov 0.7.1 does not look ("not found object files").
#
# One profile file is written per test process: about 22k files and 55 GB
# for a full run. They are merged and then deleted, so the run needs that
# much free disk while it lasts.
set -eu

out=${1:?usage: scripts/branch-coverage.sh OUT_DIR}
mkdir -p "$out"
cd "$(dirname "$0")/.."

dir=target/llvm-cov-target
bin=$(dirname "$(find "$(rustc +nightly --print sysroot)/lib/rustlib" -name llvm-cov -type f | head -1)")

cargo +nightly llvm-cov clean --workspace
cargo +nightly llvm-cov nextest --branch --all-features --tests --no-fail-fast --no-report

find "$dir" -maxdepth 1 -name '*.profraw' >"$dir/profraw-list"
"$bin/llvm-profdata" merge -sparse -f "$dir/profraw-list" -o "$dir/branch.profdata"
find "$dir" -maxdepth 1 -name '*.profraw' -delete

# The test binaries, as one first object and -object for the rest
set --
for o in $(find "$dir/debug" -path '*/out/*' -type f -perm -u+x | grep -E '/out/[a-z_0-9]+-[0-9a-f]{16}$'); do
    if [ $# -eq 0 ]; then set -- "$o"; else set -- "$@" -object "$o"; fi
done

# Library code only
ignore='(\.cargo|rustc|/tests/|tests\.rs$|_tests\.rs$|revue-macros|revue-cli|/target/|/build\.rs$)'
"$bin/llvm-cov" report --show-branch-summary --instr-profile "$dir/branch.profdata" \
    --ignore-filename-regex="$ignore" "$@" >"$out/report.txt"
"$bin/llvm-cov" export --format=text --skip-expansions --instr-profile "$dir/branch.profdata" \
    --ignore-filename-regex="$ignore" "$@" >"$out/export.json"
tail -1 "$out/report.txt"
