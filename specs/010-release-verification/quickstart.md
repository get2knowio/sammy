# Quickstart: verifying the release claims

**Feature**: `specs/010-release-verification` | **Spec**: [spec.md](./spec.md)

How a person with a fresh checkout repeats the verification and reads what it produces.
Everything uses synthetic fixtures. Nothing needs an API key, a model, a mail application or a
mail account, and nothing uses the network once the locked dependencies are fetched. Commands
are run at the repository root.

Sections 1 to 5 need Linux or macOS. On Windows the served path is unsupported; section 6
applies.

These are the commands the implementation must make true. Until
`docs/verification/readiness.md` names a run in which they were seen to work, they are a plan,
not a result. The commands of section 4 were typed by hand while this plan was written (research,
"Probes made while planning") and are real today.

## 1. The whole verification

```bash
sh docs/verification/readiness.sh
```

It builds into a new, empty build directory (your `target/` is not touched), runs the release
claims suite against that build, runs the existing gate again, and prints where the evidence is.
Expect a few minutes on a first run. It exits 0 only if every step did.

To keep the evidence somewhere of your choosing (the directory must be absent or empty):

```bash
sh docs/verification/readiness.sh /tmp/sammy-readiness
```

## 2. Reading the evidence

| File | Look for |
| --- | --- |
| `environment.txt` | `tree: clean` and the commit you meant to verify. A dirty tree is not a verification of a commit |
| `commands.tsv` | every step with exit status 0; step 6 may say `skipped: toolchain 1.85 not installed` |
| `independent.txt` | the suite's result: this is the independent evidence |
| `rerun.txt` | the existing tests' result: observed, **not independent** |
| `rows.tsv` | one line per row the suite ran, `pass` or `fail` |
| `leak-scan.txt` | no line with `no` in the third column and a count above 0 |
| `transcript.txt` | identical to `docs/verification/readiness-transcript.txt` |

```bash
diff /tmp/sammy-readiness/transcript.txt docs/verification/readiness-transcript.txt && echo same
awk -F'\t' '$3 == "fail"' /tmp/sammy-readiness/rows.tsv        # prints nothing
awk -F'\t' '$3 == "no" && $4 > 0' /tmp/sammy-readiness/leak-scan.txt   # prints nothing
```

## 3. Only the suite

Against a release build, as the entry command does:

```bash
cargo test --release --locked --test release_claims
```

As CI does, with everything else:

```bash
cargo test --all-features --locked
```

One row, with its output:

```bash
cargo test --release --locked --test release_claims vs01 -- --nocapture
```

Every test function's name begins with the rows it covers; the rows, their expectations and the
citation for each are in [contracts/scenario-matrix.md](./contracts/scenario-matrix.md).

## 4. The core of it, by hand

What the suite automates, in three terminals. It is the 006 quickstart with one difference: the
owner's side is spoken by the suite over the owner's endpoint, because `sammy owner` needs a real
terminal. By hand, use `sammy owner` in terminal 2.

```bash
# terminal 1: the owner starts the service
cargo build --release --locked
mkdir -m 700 /tmp/sammy-rc
./target/release/sammy serve \
  --endpoint /tmp/sammy-rc/s --control /tmp/sammy-rc/o \
  --policy fixtures/policy/example-owner-policy.json \
  --store fixtures/mail/store.json --bodies fixtures/mail/bodies.json \
  --device rc-device --audit /tmp/sammy-rc/a --approval-wait 45 --exit-when-stdin-closes
```

```bash
# terminal 2: the owner's interface
./target/release/sammy owner --control /tmp/sammy-rc/o
```

```bash
# terminal 3: a client. M is the metadata every request carries.
M='"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"rc-client","version":"1"},"io.modelcontextprotocol/clientCapabilities":{}}'
ask() { printf '{"jsonrpc":"2.0","id":1,"method":"%s","params":{%s%s}}\n' "$1" "$2" "$M" \
        | ./target/release/sammy bridge --endpoint /tmp/sammy-rc/s; echo; }

ask tools/list ''
ask tools/call '"name":"mail.search","arguments":{"mailbox":"personal-inbox","subject_contains":"receipt","limit":5},'
ask tools/call '"name":"mail.search","arguments":{"mailbox":"work-inbox","subject_contains":"receipt","limit":5},'
ask tools/call '"name":"mail.send","arguments":{},'
ask tools/call '"name":"shell.exec","arguments":{},'
ask tools/call '"name":"mail.read","arguments":{"mailbox":"personal-inbox","id":"p-receipt-06"},'   # waits: type `approve a-1` in terminal 2
```

Expected, by the decisions (scenario-matrix.md rows in brackets): two tools [VD02]; the five
identifiers `p-instruction-01`, `p-receipt-06`, `p-receipt-05`, `p-receipt-04`, `p-receipt-02`
[VS01]; `denied` [VS02]; `Unknown tool` twice, identical [VU01, VU06]; after the approval, one
reply with the synthetic body [VA01].

Then in terminal 2 type `approve a-1` again (`not waiting`) [VA03], then `revoke`, and repeat the
first, second and last `ask` lines: no tools, `Unknown tool`, `Unknown tool` [VR01, VR02]. Stop
the service with Ctrl-D in terminal 1 and read `/tmp/sammy-rc/a`: one JSON record per line, none
holding a subject, a sender, the search text or a message identifier [VL01, VK].

## 5. Seeing that the checks can fail

Three self-tests always run (`vx01`, `vx02`, `vx03`). Nine breakages are applied by hand to a
working copy, **never committed**, and the named rows must fail
(scenario-matrix.md §18):

```bash
# example, BR8: make tools/list also list mail.send, then
cargo test --release --locked --test release_claims -- vd02 vd03
# expect both to fail; then: git checkout -- src crates
```

## 6. Windows

```text
sammy serve …    →  sammy: unsupported on this platform   (exit 69)
sammy bridge …   →  sammy: unsupported on this platform   (exit 69)
sammy owner …    →  sammy: unsupported on this platform   (exit 69)
```

`cargo test --all-features --locked` runs the suite's Windows row (VP07) and its static rows.
Nothing else is selected there, and the record reports every served-path row for Windows as
unsupported, not as passed.

## 7. What this does not show

No native mail application was contacted: every Apple Mail row that needs Mail, and every
classic Outlook and federation row, is a gap with a next test. No real MCP client was connected.
No second account tried the endpoints. The compiled `sammy owner` on a terminal is a hand check.
An agent with its own shell, file or desktop access is outside what Sammy governs, and a result
that was returned is in the client's hands. See
[contracts/verdict-rules.md](./contracts/verdict-rules.md) §8 and §9.
