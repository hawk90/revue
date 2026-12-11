#!/bin/sh
# cargo-mutants on the lines a PR changes (#1159). CI runs both steps; they
# also run locally.
#
#   scripts/mutants.sh plan BASE DIR
#       write DIR/pr.diff (the src/ changes since the merge base with BASE,
#       without test files) and print, as `key=value` lines:
#         mutants=N           mutants in the diff
#         shards=[0,1,...]    shard indexes, at most MAX_SHARDS (JSON, for a
#                             matrix); [] when there is nothing to test
#         tests=--lib ...     the test targets that cover the changed code
#   scripts/mutants.sh summary DIR SHARD SHARDS STATUS
#       print the Markdown summary of DIR/mutants.out, the outcome of shard
#       SHARD of SHARDS; STATUS is the exit status of `cargo mutants`
#
# Then, for each shard K:
#   cargo mutants --in-diff DIR/pr.diff --shard K/SHARDS -o DIR ... -- $tests
set -eu

MAX_SHARDS=${MAX_SHARDS:-4}
# Mutants one shard is given before another shard is added. At 25, PRs of
# 60-100 mutants took 3-4 runners for 25-31 min each while other PRs' jobs
# waited; the run does not gate, so fewer, longer shards cost nothing.
PER_SHARD=${PER_SHARD:-40}

cd "$(dirname "$0")/.."

plan() {
    base=${1:?usage: plan BASE DIR}
    dir=${2:?usage: plan BASE DIR}
    mkdir -p "$dir"
    # Only library code is mutated. Test files are left out, as in #1532:
    # cargo-mutants skips #[test] and #[cfg(test)] code, but a change to a
    # test file would still name it.
    git diff "$base...HEAD" -- src \
        ':(glob,exclude)src/**/tests.rs' \
        ':(glob,exclude)src/**/*_tests.rs' \
        ':(glob,exclude)src/**/tests/**' >"$dir/pr.diff"

    mutants=0
    if [ -s "$dir/pr.diff" ]; then
        mutants=$(cargo mutants --list --in-diff "$dir/pr.diff" --all-features | wc -l | tr -d ' ')
    fi
    shards=$(( (mutants + PER_SHARD - 1) / PER_SHARD ))
    [ "$shards" -le "$MAX_SHARDS" ] || shards=$MAX_SHARDS
    list=
    i=0
    while [ "$i" -lt "$shards" ]; do
        list=${list:+$list,}$i
        i=$((i + 1))
    done

    # The unit tests, plus the integration test binary of each top-level
    # module the diff touches (tests/<module>.rs); src/lib.rs and
    # src/prelude.rs have tests/lib.rs. Other binaries can catch a mutant
    # these miss, so a survivor here is a lead, not proof.
    modules=$(sed -n 's|^+++ b/src/||p' "$dir/pr.diff" | sed 's|/.*||; s|\.rs$||; s|^prelude$|lib|' | sort -u)
    tests="--lib"
    for module in $modules; do
        if [ -f "tests/$module.rs" ]; then
            tests="$tests --test $module"
        fi
    done

    echo "mutants=$mutants"
    echo "shards=[$list]"
    echo "tests=$tests"
}

summary() {
    dir=${1:?usage: summary DIR SHARD SHARDS STATUS}
    shard=${2:?usage: summary DIR SHARD SHARDS STATUS}
    shards=${3:?usage: summary DIR SHARD SHARDS STATUS}
    status=${4:?usage: summary DIR SHARD SHARDS STATUS}
    out=$dir/mutants.out

    count() { if [ -f "$out/$1" ]; then wc -l <"$out/$1" | tr -d ' '; else echo 0; fi; }
    total=0
    if [ -f "$out/mutants.json" ]; then
        total=$(jq length "$out/mutants.json")
    fi
    caught=$(count caught.txt)
    missed=$(count missed.txt)
    timeout=$(count timeout.txt)
    unviable=$(count unviable.txt)
    done=$((caught + missed + timeout + unviable))

    echo "## Mutants on the changed lines (shard $shard of $shards)"
    echo
    echo "| Mutants | Caught | Missed | Timeout | Unviable |"
    echo "|---|---|---|---|---|"
    echo "| $total | $caught | $missed | $timeout | $unviable |"
    echo
    # Exit statuses: https://mutants.rs/exit-codes.html
    case $status in
    0 | 2 | 3) ;;
    124) echo "**Stopped at the time limit:** $((total - done)) of $total mutants were not tested." && echo ;;
    4) echo "**The tests fail without any mutation**, so no mutant was tested." && echo ;;
    *) echo "**cargo mutants exited with $status;** see the log in the artifact." && echo ;;
    esac
    if [ "$missed" -gt 0 ]; then
        echo "### Missed: no test fails with these changes"
        echo
        echo '```'
        cat "$out/missed.txt"
        echo '```'
        echo
    fi
    if [ "$timeout" -gt 0 ]; then
        echo "### Timed out (a loop that never ends, or a slow test)"
        echo
        echo '```'
        cat "$out/timeout.txt"
        echo '```'
        echo
    fi
    echo "Each mutant's diff and log are in the \`mutants-$shard\` artifact."
}

case ${1:-} in
plan) shift && plan "$@" ;;
summary) shift && summary "$@" ;;
*) echo "usage: $0 plan BASE DIR | summary DIR SHARD SHARDS STATUS" >&2 && exit 1 ;;
esac
