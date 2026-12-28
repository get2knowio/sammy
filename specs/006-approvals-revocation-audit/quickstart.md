# Quickstart: approvals, revocation and the audit log

**Feature**: `specs/006-approvals-revocation-audit` | **Spec**: [spec.md](./spec.md)

How a person with a fresh checkout approves one read, sees a denial and a timeout, revokes a
grant and reads the audit log, and how a reviewer checks the rest. Everything uses the synthetic
fixtures. Nothing needs an API key, a model, a mail application or a mail account, and nothing
uses the network once dependencies are fetched. Commands are run at the repository root.

Sections 2 to 6 need Linux or macOS. On Windows the three commands report
`sammy: unsupported on this platform` (section 8); sections 1 and 7 apply everywhere.

These are the commands the implementation must make true. Until the verification record
(`docs/verification/approvals.md`) names a run in which they were seen to work, they are a plan,
not a result. Section 5 is done by hand and is reported as such.

## 1. The whole gate

```bash
cargo fmt --all -- --check
RUSTFLAGS="-D warnings" cargo clippy --all-targets --all-features --locked -- -D warnings
RUSTFLAGS="-D warnings" cargo test --all-features --locked
cargo build --release --locked
cargo fmt --all --manifest-path experiments/mcp/Cargo.toml -- --check
RUSTFLAGS="-D warnings" cargo clippy --manifest-path experiments/mcp/Cargo.toml --all-targets --all-features --locked -- -D warnings
RUSTFLAGS="-D warnings" cargo test --manifest-path experiments/mcp/Cargo.toml --all-features --locked
git diff --exit-code main -- Cargo.toml Cargo.lock crates/sammy-core/Cargo.toml crates/sammy-mail-memory/Cargo.toml .github
```

Expected: all succeed; the last prints nothing (no dependency and no workflow changed).

If a 1.85 toolchain is installed: `cargo +1.85 check --workspace --all-targets --locked`.

The approval, concurrency, expiry, revocation and audit checks run in this gate on every
platform, with no socket and no real clock:

```bash
cargo test --locked -p sammy-core --test grants
cargo test --locked --test approvals --test revocation --test audit_log --test owner_console
```

## 2. Start the service (terminal 1)

```bash
cargo build --locked
mkdir -m 700 /tmp/sammy-demo
./target/debug/sammy serve \
  --endpoint /tmp/sammy-demo/s \
  --control /tmp/sammy-demo/o \
  --policy fixtures/policy/example-owner-policy.json \
  --store fixtures/mail/store.json \
  --bodies fixtures/mail/bodies.json \
  --device demo-device \
  --audit /tmp/sammy-demo/audit.jsonl \
  --approval-wait 45 \
  --exit-when-stdin-closes
```

Expected on standard error: `sammy: serving`. `ls -l /tmp/sammy-demo` shows `s` and `o` as
`srw-------`, and `o.key` and `audit.jsonl` as `-rw-------`.

If any of `s`, `o` or `o.key` is left over from a service that was killed, remove it first.
Never remove `audit.jsonl` to make the service start: it is the owner's record.

## 3. The owner's interface (terminal 2)

```bash
./target/debug/sammy owner --control /tmp/sammy-demo/o
```

Expected: a line saying it is attached to `demo-device` and that requests wait 45 s. It must be
run in a terminal: with its input redirected it prints `sammy: owner terminal required` and
exits 77.

## 4. A client that asks to read (terminal 3)

There is no MCP client in this repository to type into, so the request is one line given to the
bridge, exactly as an MCP client would give it:

```bash
{ printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"mail.read","arguments":{"mailbox":"personal-inbox","id":"p-receipt-06"},"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"quickstart","version":"0"},"io.modelcontextprotocol/clientCapabilities":{}}}}'; cat; } \
  | ./target/debug/sammy bridge --endpoint /tmp/sammy-demo/s
```

(The exact metadata member names are those of `tests/harness/mod.rs`; if this line and the
harness differ, the harness is right and this file is corrected.)

The command waits. When the reply has been printed, end it with Ctrl-D.

Corrected by spec 011 (2026-12-27): the line was `printf … | sammy bridge`. The `cat` keeps the client's input open: the service
now treats a caller whose input has ended as gone, and closes its waiting request
([spec 011](../../011-no-orphaned-work/)).

## 5. Approve, deny, let it lapse (terminal 2, by hand)

Terminal 2 shows the request: the caller's pseudonym, what the client claims to be marked as
unverified, the device, the mailbox, the rule, and the message's sender and subject in quotes.

- Type `approve a-1`. Terminal 3 prints one reply holding the synthetic message with its body.
- Run the line of section 4 again and type `deny a-2`. Terminal 3 prints `"code":"denied"`.
- Run it again and type nothing. After 45 s terminal 3 prints the same `denied` reply and terminal 2 prints `closed a-3: approval_timeout`. `approve a-3` now prints `not waiting`.
- Run it again and, in terminal 2, type `approve a-1`. It prints `not waiting`: an approval is not reusable.
- Quit the owner's interface (`quit`) and run section 4's line: it is denied at once. Start the interface again for the next section.

This section is the only check of the compiled `sammy owner` on a real terminal. Automated
tests drive the same code below the terminal check (`tests/owner_console.rs`) and the same
endpoint (`tests/approvals_executable.rs`).

## 6. Revoke, reload, and the audit log

In terminal 2 type `revoke`. Then in terminal 3:

```bash
printf '%s\n' '{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"quickstart","version":"0"},"io.modelcontextprotocol/clientCapabilities":{}}}}' \
  | ./target/debug/sammy bridge --endpoint /tmp/sammy-demo/s
```

Expected: an empty tool list. Searches and reads are now answered as for a tool that does not
exist. Type `reload` in terminal 2: it prints `reload: installed` and the list has two tools
again.

Then read the record:

```bash
cat /tmp/sammy-demo/audit.jsonl
grep -c '"event":"call"' /tmp/sammy-demo/audit.jsonl
grep -E 'p-receipt-06|Fixture Books|personal-inbox|quickstart' /tmp/sammy-demo/audit.jsonl
```

Expected: one JSON object per line as `contracts/audit-log.md` §7 shows; the count equals the
number of `tools/call` lines sent; the last command prints nothing.

Stop the service with Ctrl-D in terminal 1. Expected: `sammy: stopped provider_calls=1`
(one approved read), and `s`, `o` and `o.key` are gone while `audit.jsonl` remains.

## 7. Seeing that the checks can fail

Each line is a change made to a working copy, the test that must then fail, and nothing else. No
change is committed. The full table is `contracts/scenario-matrix.md` §14.

| ID | Change | Run | Must fail |
| --- | --- | --- | --- |
| B13 | `Registry::approve` reports success for an entry already approved | `cargo test --locked --test approvals` | Q05 |
| B14 | `Engine::redeem` skips the expiry comparison | `cargo test --locked -p sammy-core --test grants` | K14, K15 |
| B15 | `Engine::redeem` skips the comparison with the call | the same | K16 to K19 |
| B16 | `Registry::approve` accepts an entry past its deadline | `--test approvals` | Q10 (the test in which nothing else looks) |
| B17 | `Dispatch::run` skips the recheck after the provider | `--test grants`, `--test revocation` | K29, RV03 |
| B18 | `revoke` does not close waiting entries | `--test revocation` | RV01, RV11 |
| B19 | a record also holds the name as sent | `--test audit_log` | S01, L11 |
| B20 | `main` skips the terminal check | `--test approvals_executable` | X24 |
| B21 | a missing greeting is accepted | `--test owner_console` | OC02 |
| B22 | `MemoryProvider::read` searches every mailbox | `--test memory_provider`, `--test read_session` | G9, R13 |

## 8. Windows

```text
sammy serve … --audit a.jsonl     →  sammy: unsupported on this platform   (exit 69)
sammy owner --control o           →  sammy: unsupported on this platform   (exit 69)
```

Nothing is created, including the audit file. The checks of section 1 that need no endpoint run
and must pass.

## 9. What this does not show

No real MCP client was connected, so whether one waits 45 s for a tool call is not known. A
process running as the owner's account can read `o.key` and answer, and can edit `audit.jsonl`.
The owner's interface shows the sender and subject of a message before the owner answers. See
`research.md`, "Assumptions the maintainer should review".
