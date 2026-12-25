#!/bin/sh
# The release verification, from an empty build directory.
#
#   sh docs/verification/readiness.sh [evidence-directory]
#
# Run at the repository root, on Linux or macOS. Contract:
# specs/010-release-verification/contracts/evidence-format.md. It needs no account, key, model or
# mail application, publishes nothing, and writes only in its build and evidence directories.
#
# Every step runs, whatever the one before it did. The status is 0 only if every step passed and
# the working tree was the same at the end. On a tree with uncommitted changes it still runs, says
# so at the start and at the end, and `environment.txt` has `tree: dirty`: such a run is not
# evidence for a commit.

set -u
unset SAMMY_READINESS_OUT

if [ "$#" -gt 1 ]; then
    echo "usage: sh docs/verification/readiness.sh [evidence-directory]" >&2
    exit 2
fi
if [ ! -f Cargo.toml ] || [ ! -f docs/verification/readiness.sh ]; then
    echo "readiness: run this at the repository root" >&2
    exit 2
fi

build=$(mktemp -d) || exit 2
evidence=${1:-"$build/evidence"}
if [ -e "$evidence" ]; then
    if [ ! -d "$evidence" ] || [ -n "$(ls -A "$evidence")" ]; then
        echo "readiness: the evidence directory must not exist or must be empty" >&2
        exit 2
    fi
fi
mkdir -p "$evidence" || exit 2
evidence=$(cd "$evidence" && pwd) || exit 2

# ----- environment.txt ------------------------------------------------------------------------

say() {
    if [ -n "$2" ]; then
        printf '%s: %s\n' "$1" "$2"
    else
        printf '%s: unavailable\n' "$1"
    fi
}

sha256() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" 2>/dev/null | cut -d ' ' -f 1
    else
        shasum -a 256 "$1" 2>/dev/null | cut -d ' ' -f 1
    fi
}

join() {
    awk -v sep="$1" 'NR > 1 { printf "%s", sep } { printf "%s", $0 }'
}

packages() {
    awk -F '"' '/^name = /    { name = $2 }
                /^version = / { if (name != "") print name " " $2; name = "" }' "$1" |
        LC_ALL=C sort | join ', '
}

tree() {
    if ! status=$(git status --porcelain 2>/dev/null); then
        echo unavailable
    elif [ -z "$status" ]; then
        echo clean
    else
        printf 'dirty %s\n' "$(printf '%s\n' "$status" | wc -l | tr -d ' ')"
    fi
}

tree_before=$(tree)
listed_before=$(git status --porcelain 2>/dev/null)
warn_tree() {
    if [ "$tree_before" != clean ]; then
        echo "readiness: WARNING: the working tree is $tree_before: this run is not evidence for a commit" >&2
    fi
}
warn_tree

{
    say date_utc "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
    say os "$(uname -srm)"
    say uid "$(id -u)"
    say rustc "$(rustc -Vv 2>/dev/null | join '; ')"
    say cargo "$(cargo -V 2>/dev/null)"
    say commit "$(git rev-parse HEAD 2>/dev/null)"
    say branch "$(git rev-parse --abbrev-ref HEAD 2>/dev/null)"
    say tree "$tree_before"
    say cargo_lock_sha256 "$(sha256 Cargo.lock)"
    say experiments_lock_sha256 "$(sha256 experiments/mcp/Cargo.lock)"
    say packages "$(packages Cargo.lock)"
    say sammy_version "$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version = "\([^"]*\)".*/\1/p' Cargo.toml)"
    say experiments_packages "$(packages experiments/mcp/Cargo.lock)"
} >"$evidence/environment.txt"

# ----- the steps ------------------------------------------------------------------------------

commands="$evidence/commands.tsv"
printf 'step\tcommand\texit\tseconds\n' >"$commands"
failed=0

record() {
    printf '%s\t%s\t%s\t%s\n' "$1" "$2" "$3" "$4" >>"$commands"
}

# step <number> <output file> <the command as recorded> <command> [argument...]
step() {
    number=$1
    output=$evidence/$2
    shown=$3
    shift 3
    echo "readiness: step $number: $shown" >&2
    printf '$ %s\n' "$shown" >>"$output"
    started=$(date +%s)
    "$@" >>"$output" 2>&1
    status=$?
    printf 'exit %s\n' "$status" >>"$output"
    record "$number" "$shown" "$status" "$(($(date +%s) - started))"
    if [ "$status" -ne 0 ]; then
        failed=1
    fi
    return "$status"
}

suite='cargo test --release --locked --test release_claims'
if step 3 build.txt 'CARGO_TARGET_DIR=<build> cargo build --release --locked' \
    env CARGO_TARGET_DIR="$build" cargo build --release --locked; then
    step 4 independent.txt "CARGO_TARGET_DIR=<build> SAMMY_READINESS_OUT=<evidence> $suite" \
        env CARGO_TARGET_DIR="$build" SAMMY_READINESS_OUT="$evidence" \
        cargo test --release --locked --test release_claims
else
    echo 'not run: build failed' >"$evidence/independent.txt"
    record 4 "$suite" 'not run: build failed' 0
fi

step 5a rerun.txt 'cargo fmt --all -- --check' \
    cargo fmt --all -- --check
step 5b rerun.txt 'cargo clippy --all-targets --all-features --locked -- -D warnings' \
    env CARGO_TARGET_DIR="$build" RUSTFLAGS='-D warnings' \
    cargo clippy --all-targets --all-features --locked -- -D warnings
step 5c rerun.txt 'cargo test --all-features --locked' \
    env CARGO_TARGET_DIR="$build" RUSTFLAGS='-D warnings' \
    cargo test --all-features --locked
step 5d-fmt rerun.txt 'cargo fmt --manifest-path experiments/mcp/Cargo.toml --all -- --check' \
    cargo fmt --manifest-path experiments/mcp/Cargo.toml --all -- --check
step 5d-clippy rerun.txt \
    'cargo clippy --manifest-path experiments/mcp/Cargo.toml --all-targets --all-features --locked -- -D warnings' \
    env CARGO_TARGET_DIR="$build/experiments" RUSTFLAGS='-D warnings' \
    cargo clippy --manifest-path experiments/mcp/Cargo.toml --all-targets --all-features --locked -- -D warnings
step 5d-test rerun.txt \
    'cargo test --manifest-path experiments/mcp/Cargo.toml --all-features --locked' \
    env CARGO_TARGET_DIR="$build/experiments" RUSTFLAGS='-D warnings' \
    cargo test --manifest-path experiments/mcp/Cargo.toml --all-features --locked

msrv='cargo +1.85 check --workspace --all-targets --locked'
if cargo +1.85 -V >/dev/null 2>&1; then
    step 6 msrv.txt "$msrv" \
        env CARGO_TARGET_DIR="$build/msrv" cargo +1.85 check --workspace --all-targets --locked
else
    echo 'skipped: toolchain 1.85 not installed' >"$evidence/msrv.txt"
    record 6 "$msrv" 'skipped: toolchain 1.85 not installed' 0
fi

# ----- counts.txt: what the record quotes -----------------------------------------------------

# results <file> <text>: the sums of cargo's result lines, after the line `$ <text>` if one is given
results() {
    awk -v from="$2" '
        BEGIN { on = (from == "") }
        /^\$ / { if (from != "") on = ($0 == "$ " from) }
        on && /^test result: / {
            binaries++
            for (i = 2; i <= NF; i++) {
                if ($i == "passed;") passed += $(i - 1)
                if ($i == "failed;") failed += $(i - 1)
                if ($i == "ignored;") ignored += $(i - 1)
            }
        }
        END { printf "%d test binaries, %d passed, %d failed, %d ignored\n", binaries, passed, failed, ignored }
    ' "$1"
}

lines() {
    if [ -f "$1" ]; then wc -l <"$1" | tr -d ' '; else echo 0; fi
}

{
    say suite "$(results "$evidence/independent.txt" '')"
    say root_tests "$(results "$evidence/rerun.txt" 'cargo test --all-features --locked')"
    say experiments_tests "$(results "$evidence/rerun.txt" \
        'cargo test --manifest-path experiments/mcp/Cargo.toml --all-features --locked')"
    say row_records "$(lines "$evidence/rows.tsv")"
    say row_records_not_pass "$(awk -F '\t' '$3 != "pass"' "$evidence/rows.tsv" 2>/dev/null | wc -l | tr -d ' ')"
    say leak_scan_lines "$(lines "$evidence/leak-scan.txt")"
} >"$evidence/counts.txt"

if [ ! -s "$evidence/rows.tsv" ]; then
    echo 'readiness: the suite recorded no row' >&2
    failed=1
fi
if [ "$(git status --porcelain 2>/dev/null)" != "$listed_before" ]; then
    echo 'readiness: the working tree changed during the run' >&2
    failed=1
fi

echo "evidence: $evidence"
cat "$commands" "$evidence/counts.txt"
warn_tree
if [ "$failed" -ne 0 ]; then
    echo 'readiness: FAILED' >&2
fi
exit "$failed"
