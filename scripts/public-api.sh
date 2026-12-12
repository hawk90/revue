#!/bin/sh
# The public API of revue, listed by cargo-public-api (#1172).
#
#   scripts/public-api.sh          fail when tests/public-api.txt is not the current API
#   scripts/public-api.sh --bless  rewrite tests/public-api.txt
#   scripts/public-api.sh --removed BASE
#                                  fail when the snapshot lost lines since BASE
#
# A PR that adds public items blesses the snapshot in the same PR, so the
# reviewers see every addition. CI also fails a PR that removes or changes a
# line of the snapshot unless its title marks it as breaking (`feat!:`), which
# keeps 3.x additive.
#
# rustdoc's JSON output exists only on nightly, its format changes between
# nightlies, and nightly-only auto traits (Freeze, UnsafeUnpin) show up in the
# list. So the nightly and the tool are pinned: bump both together and bless.
#
# The snapshot is the tool's output in a shorter form that decodes back to it
# exactly: members indented under their impl without the type path, and each
# type's auto traits on one line (#1924; scripts/public-api-format.py).
set -eu

NIGHTLY=nightly-2026-10-07
TOOL_VERSION=0.52.0
SNAPSHOT=tests/public-api.txt

cd "$(dirname "$0")/.."

# --removed BASE: list the snapshot lines removed since BASE (a changed item is
# a removed line and an added one) and fail when there are any. A line whose
# only change is the path of a type the old snapshot does not list (so no
# user could name it), now re-exported under the same name, is not counted
# (#1445; scripts/public-api-removed.py).
if [ "${1:-}" = "--removed" ]; then
    base=$(git merge-base "${2:?usage: --removed BASE}" HEAD)
    stored=$(mktemp)
    old=$(mktemp)
    new=$(mktemp)
    diff=$(mktemp)
    trap 'rm -f "$stored" "$old" "$new" "$diff"' EXIT
    # Compare the tool's own lines, so a removal is one item whatever the
    # stored form; a snapshot from before #1924 decodes to itself. (No pipes:
    # sh would not see a failing git show.)
    git show "$base:$SNAPSHOT" >"$stored"
    python3 scripts/public-api-format.py decode <"$stored" >"$old"
    git show "HEAD:$SNAPSHOT" >"$stored"
    python3 scripts/public-api-format.py decode <"$stored" >"$new"
    # diff exits 1 when the files differ, which is the usual case
    diff -U0 "$old" "$new" >"$diff" || [ $? -eq 1 ]
    python3 scripts/public-api-removed.py "$old" "$diff"
    exit
fi

if ! cargo public-api --version 2>/dev/null | grep -qx "cargo-public-api $TOOL_VERSION"; then
    echo "error: needs cargo-public-api $TOOL_VERSION:" >&2
    echo "  cargo install cargo-public-api --version $TOOL_VERSION --locked" >&2
    echo "  rustup toolchain install $NIGHTLY --profile minimal" >&2
    exit 1
fi

raw=$(mktemp)
current=$(mktemp)
trap 'rm -f "$raw" "$current"' EXIT

# -s leaves out blanket impls (`impl<T> From<T> for T` and the like), which
# every type has. Auto trait impls stay: a type that stops being Send or Sync
# breaks its callers.
cargo "+$NIGHTLY" public-api -p revue --all-features -s --color never >"$raw"
python3 scripts/public-api-format.py encode <"$raw" >"$current"

if [ "${1:-}" = "--bless" ]; then
    cp "$current" "$SNAPSHOT"
    echo "wrote $SNAPSHOT"
    exit 0
fi

if ! diff -u "$SNAPSHOT" "$current"; then
    echo >&2
    echo "error: the public API differs from $SNAPSHOT (- snapshot, + current)." >&2
    echo "Run scripts/public-api.sh --bless and commit $SNAPSHOT with the change." >&2
    exit 1
fi
echo "$SNAPSHOT matches the public API"
