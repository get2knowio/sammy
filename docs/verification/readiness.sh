#!/bin/sh
# The release verification, from an empty build directory.
#
#   sh docs/verification/readiness.sh [evidence-directory]
#
# Run at the repository root, on Linux or macOS. Contract:
# specs/010-release-verification/contracts/evidence-format.md. It needs no account, key, model or
# mail application, publishes nothing, and writes only in its build and evidence directories.
# On Linux with `strace` installed it also runs the suite under a system-call trace and checks it
# (spec 013), and the suite of the HTTP program (http/, spec 012) the same way; elsewhere those
# steps are recorded `skipped`. http/ needs Rust 1.89.
#
# Every step runs, whatever the one before it did. The status is 0 only if every step passed and
# the working tree was the same at the end. On a tree with uncommitted changes it still runs, says
# so at the start and at the end, and `environment.txt` has `tree: dirty`: such a run is not
# evidence for a commit.

set -u
unset SAMMY_READINESS_OUT SAMMY_READINESS_TRACE SAMMY_HTTP_TRACE SAMMY_HTTP_TARGET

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
    say http_lock_sha256 "$(sha256 http/Cargo.lock)"
    say packages "$(packages Cargo.lock)"
    say sammy_version "$(sed -n '/^\[workspace\.package\]/,/^\[/s/^version = "\([^"]*\)".*/\1/p' Cargo.toml)"
    say experiments_packages "$(packages experiments/mcp/Cargo.lock)"
    say http_packages "$(packages http/Cargo.lock)"
    say strace "$(strace -V 2>/dev/null | sed -n 1p)"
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
# The calls that are traced (spec 013, contracts/network-trace.md): no call that carries what is
# sent or received, so that no key and no message text is in the trace. `?`: aarch64 has no `fork`
# or `vfork`, and a name the tracer does not know is an error.
traced_calls='trace=socket,socketpair,connect,bind,listen,accept,accept4,io_uring_setup,execve,execveat,clone,clone3,?fork,?vfork'

# Row VC11 on the trace of step 4t; it fails unless exactly one test ran and passed.
check_trace() {
    env CARGO_TARGET_DIR="$build" SAMMY_READINESS_TRACE="$evidence/trace-raw.txt" \
        SAMMY_READINESS_OUT="$evidence" \
        cargo test --release --locked --test release_claims -- --ignored --nocapture vc11_ \
        >"$build/vc11.txt" 2>&1
    vc11=$?
    cat "$build/vc11.txt"
    [ "$vc11" -eq 0 ] &&
        grep -q '^test result: ok. 1 passed; 0 failed; 0 ignored' "$build/vc11.txt"
}

# untraced <reason>: steps 4t and 4u did not run
untraced() {
    echo "$1" >"$evidence/traced.txt"
    echo "$1" >"$evidence/trace-check.txt"
    record 4t "$suite, under strace" "$1" 0
    record 4u "$suite -- --ignored vc11_" "$1" 0
}
if step 3 build.txt 'CARGO_TARGET_DIR=<build> cargo build --release --locked' \
    env CARGO_TARGET_DIR="$build" cargo build --release --locked; then
    step 4 independent.txt "CARGO_TARGET_DIR=<build> SAMMY_READINESS_OUT=<evidence> $suite" \
        env CARGO_TARGET_DIR="$build" SAMMY_READINESS_OUT="$evidence" \
        cargo test --release --locked --test release_claims
    if [ "$(uname -s)" != Linux ]; then
        untraced 'skipped: not Linux'
    elif ! command -v strace >/dev/null 2>&1; then
        untraced 'skipped: strace not installed'
    else
        step 4t traced.txt \
            "CARGO_TARGET_DIR=<build> SAMMY_READINESS_OUT=<evidence>/traced strace -f -s 16 --seccomp-bpf -o <evidence>/trace-raw.txt -e $traced_calls $suite" \
            env CARGO_TARGET_DIR="$build" SAMMY_READINESS_OUT="$evidence/traced" \
            strace -f -s 16 --seccomp-bpf -o "$evidence/trace-raw.txt" -e "$traced_calls" \
            cargo test --release --locked --test release_claims
        step 4u trace-check.txt \
            "SAMMY_READINESS_TRACE=<evidence>/trace-raw.txt SAMMY_READINESS_OUT=<evidence> $suite -- --ignored vc11_" \
            check_trace
    fi
else
    echo 'not run: build failed' >"$evidence/independent.txt"
    record 4 "$suite" 'not run: build failed' 0
    untraced 'not run: build failed'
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

# The HTTP program (spec 012): a workspace of its own, built here into <build>/http.
step 5e-fmt rerun.txt 'cargo fmt --manifest-path http/Cargo.toml --all -- --check' \
    cargo fmt --manifest-path http/Cargo.toml --all -- --check
step 5e-clippy rerun.txt \
    'cargo clippy --manifest-path http/Cargo.toml --all-targets --all-features --locked -- -D warnings' \
    env CARGO_TARGET_DIR="$build/http" RUSTFLAGS='-D warnings' \
    cargo clippy --manifest-path http/Cargo.toml --all-targets --all-features --locked -- -D warnings
http_suite='cargo test --manifest-path http/Cargo.toml --all-features --locked'
step 5e-test rerun.txt "$http_suite" \
    env CARGO_TARGET_DIR="$build/http" RUSTFLAGS='-D warnings' \
    cargo test --manifest-path http/Cargo.toml --all-features --locked

# Row VH05 on the trace of step 5t; it fails unless exactly one test ran and passed.
check_http_trace() {
    env CARGO_TARGET_DIR="$build" SAMMY_HTTP_TRACE="$evidence/trace-http-raw.txt" \
        SAMMY_HTTP_TARGET="$build/http" SAMMY_READINESS_OUT="$evidence" \
        cargo test --release --locked --test release_claims -- --ignored --nocapture vh05_ \
        >"$build/vh05.txt" 2>&1
    vh05=$?
    cat "$build/vh05.txt"
    [ "$vh05" -eq 0 ] &&
        grep -q '^test result: ok. 1 passed; 0 failed; 0 ignored' "$build/vh05.txt"
}

untraced_http() {
    echo "$1" >"$evidence/traced-http.txt"
    echo "$1" >"$evidence/trace-http-check.txt"
    record 5t "$http_suite, under strace" "$1" 0
    record 5u "$suite -- --ignored vh05_" "$1" 0
}
if [ "$(uname -s)" != Linux ]; then
    untraced_http 'skipped: not Linux'
elif ! command -v strace >/dev/null 2>&1; then
    untraced_http 'skipped: strace not installed'
else
    step 5t traced-http.txt \
        "CARGO_TARGET_DIR=<build>/http strace -f -s 16 --seccomp-bpf -o <evidence>/trace-http-raw.txt -e $traced_calls $http_suite" \
        env CARGO_TARGET_DIR="$build/http" RUSTFLAGS='-D warnings' \
        strace -f -s 16 --seccomp-bpf -o "$evidence/trace-http-raw.txt" -e "$traced_calls" \
        cargo test --manifest-path http/Cargo.toml --all-features --locked
    step 5u trace-http-check.txt \
        "SAMMY_HTTP_TRACE=<evidence>/trace-http-raw.txt SAMMY_HTTP_TARGET=<build>/http $suite -- --ignored vh05_" \
        check_http_trace
fi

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
    say http_tests "$(results "$evidence/rerun.txt" \
        'cargo test --manifest-path http/Cargo.toml --all-features --locked')"
    say row_records "$(lines "$evidence/rows.tsv")"
    say row_records_not_pass "$(awk -F '\t' '$3 != "pass"' "$evidence/rows.tsv" 2>/dev/null | wc -l | tr -d ' ')"
    say leak_scan_lines "$(lines "$evidence/leak-scan.txt")"
    if [ -f "$evidence/trace.txt" ]; then
        say trace "$(grep -E '^(judged_processes|findings):' "$evidence/trace.txt" | join '; ')"
    else
        say trace skipped
    fi
    if [ -f "$evidence/trace-http.txt" ]; then
        say trace_http "$(grep -E '^(judged_processes|findings):' "$evidence/trace-http.txt" | join '; ')"
    else
        say trace_http skipped
    fi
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
