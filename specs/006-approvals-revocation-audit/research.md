# Research: Add Local Approvals, Revocation and Audit

**Feature**: `specs/006-approvals-revocation-audit` | **Spec**: [spec.md](./spec.md) | **Plan**: [plan.md](./plan.md)

What was read, what it showed, and each decision the plan rests on. Decisions marked **Review**
settle a question an earlier decision left open; they are gathered at the end under "Assumptions
the maintainer should review".

## How to read the labels

| Label | Meaning |
| --- | --- |
| documented | A file in this repository or an issue says it, and it was read on the branch on 2026-12-24 |
| inferred | Concluded from what was read; nothing was run to show it |
| untested | Nobody has observed it |

Nothing in this file is "observed": planning ran no code. Every behaviour described here is a
design to be tested, and a claim becomes "observed" only in the verification record, with the
command or the CI run named.

## What was read

| Source | What it gave |
| --- | --- |
| `specs/prompts/SP-006-approvals-revocation-audit.md` | The requirement |
| `AGENTS.md`, `CLAUDE.md`, `.specify/memory/constitution.md` v1.0.0 | Hard rules; principle I ("approvals … owner-only interface separate from MCP … bound to the exact request … rechecked for revocation immediately before execution"); principle V (the audit record's six fields) |
| `docs/decisions/01-trust.md` | TM-L (§5): the adversary can "choose the arguments and environment of the Sammy process it starts"; L2's design requirements (§7): the endpoint offers "no method to change policy, approve a request or grant access"; §8: the approval reaches the owner through "the service's own interface, separate from MCP and from the IPC endpoint"; §10(d): "A provider read already started may finish, but its result is discarded"; §12(g) |
| `docs/decisions/02-mail.md` | §5: the message ID (syntax, opacity, "bound to the alias and the profile it was returned under", `unknown_message` "without a reason"); "`mail.read` is a later capability with its own policy"; `unknown_message` reserved for operations that take an ID |
| `docs/decisions/03-mcp.md` | Revision 2026-07-28 is stateless; "MCP elicitation or client confirmation prompts are not Sammy approvals" (via 01 §12g); revocation during a call: "nothing found" in MCP |
| `docs/verification/policy.md`, `policy-matrix.md` | What spec 004 observed; matrix row M16 records `mail.read` as `operation_unavailable` |
| `docs/verification/local-mcp.md` | The limits of spec 005: "An 'ask' cannot be approved", "The diagnostics are not an audit record", no rate limit, #52, #53, Windows unsupported |
| `specs/004-policy-engine/research.md` R11, R15, R17, F4, F5 | `mail.read` is reserved until this feature; generations; "SP-006 adds, inside the engine's module, the function that takes a pending approval and an owner's approval and yields a permit"; the second recheck is this feature's |
| `specs/005-local-mcp-search/{plan,research,contracts/*}.md` | The served path's shape and rules; R8 (the engine is shared immutably, "remain SP-006's"); R10 ("SP-006 replaces the one match arm"); R14 (diagnostics are a closed set) |
| `crates/sammy-core/src/*` | See "The code as it is" |
| `crates/sammy-mail-memory/src/lib.rs` | `StoredMessage`, `MemoryStore`, `MemoryProvider` (one counter, `calls()`), `search` in four steps |
| `src/` | `service.rs`, `mcp/`, `endpoint/`, `cli.rs`, `diag.rs`, `bridge.rs`, `main.rs`, `store_file.rs`, `policy_file.rs` |
| `tests/`, `tests/harness/`, `tests/support/`, `crates/*/tests/` | What asserts today's behaviour and would change |
| `fixtures/mail/`, `fixtures/policy/` | The store (ten messages, no body), 23 search cases, the example policy (`mail.read`: ask) |
| `experiments/mcp/probe/`, `experiments/mcp/transcripts/sammy-local.txt` | The independent client; exchange `A06 direct-mail-read` expects "unknown tool" |
| `Cargo.toml`, `.github/workflows/ci.yml` | Three members; four root dependencies; `rust-version = "1.85"`; six test legs, `lint`, `msrv` |
| Issues #4, #5, #6, #7, #17, #25, #29, #36, #40, #41, #42, #43, #48, #49, #51, #52, #53 and their comments | The open questions this feature touches |

## Prerequisites

| Prerequisite | Status found in planning (documented) |
| --- | --- |
| Spec 005: `sammy serve`, `sammy bridge`, `mail.search`, the in-memory provider | Merged on `main`; `docs/verification/local-mcp.md` records all six CI legs; served path on Unix only |
| Spec 004: the policy core, `Decision::Ask(PendingApproval)`, generations | Merged; `crates/sammy-core` has no dependency |
| Decisions 01 to 03 | Merged; the maintainer's acceptance of their choices and of spec 005's twelve assumptions is pending |
| A request contract for `mail.read` (#40) | **Missing.** Settled here (R1) |
| A shared engine and the recheck before release (#41) | **Missing.** Settled here (R4) |

The implementing step re-runs the gate on the untouched branch before changing anything and
records the result. A failed prerequisite is recorded as a gap, and only what does not depend on
it continues.

## The code as it is

Each item was read on the branch; each name below exists under that name.

- **C1.** `Decision` is `Allow(Permit)`, `Ask(PendingApproval)` or `Deny(Denial)` (`decision.rs`). `Permit`, `PendingApproval` and `Authorized` are defined in `engine.rs` with private fields, "with no child module: their private fields are what seals them".
- **C2.** `Permit` and `PendingApproval` each hold a `SearchRequest`, the engine's `instance` and its `generation`. `PendingApproval` also holds the `Caller` and `ClaimedMetadata`, and exposes `operation()`, `request() -> &SearchRequest`, `caller()`, `claimed()`, `provenance()`. It holds no binding.
- **C3.** `Engine::replace(&mut self, candidate: Result<Policy, E>) -> Replacement` advances `generation` on every outcome but `Unchanged`; `Engine::execute(&self, permit, provider)` refuses with `Reason::PolicyChanged` unless `is_live`. `Engine::is_current(&PendingApproval)` is the only function that takes a pending approval.
- **C4.** `execute` borrows the engine for the whole provider call and rechecks once, before the call. Its documentation says "a permit does not expire, so dispatch it at once", and "The host state is not looked at again".
- **C5.** `Operation::has_request_contract` is true for `MailSearch` only; `granted` refuses `MailRead` as `Reason::OperationUnavailable`, which discloses "no such operation". `ProviderCapabilities::new(search)` answers `Unsupported` for `MailRead`.
- **C6.** `MailProvider` has one method, `search`. `MailError::UnknownMessage` exists and nothing produces it. `Field` is `UnknownField`, `Mailbox`, `SubjectContains`, `Limit`.
- **C7.** `Reason` has twelve variants; `Reason::disclosure` is "the one mapping from a reason to what a caller may be told".
- **C8.** `crates/sammy-core/tests/independence.rs` forbids, in the core's sources, among others `std::time`, `std::thread`, `std::fs`, `std::io`, `std::os`, `std::{`, `cfg(unix`, `unsafe`. `std::sync` is not forbidden; `engine.rs` already uses `std::sync::atomic`.
- **C9.** `Service<P, H>` (`src/service.rs`) owns the `Engine` by value, has "no method that replaces the engine's policy", and maps `Decision::Ask(_)` to `CallReply::Denied`. `main.rs` puts it in an `Arc`.
- **C10.** `mcp::Server::handle_line(&self, caller: &Caller, line: &[u8]) -> Reply` is the one entry point; `Server` is built per connection in `endpoint::connection`, which is "the one place outside tests that declares a caller verified".
- **C11.** `tests/independence.rs` asserts: the root has exactly four dependencies; no source names `env::var`, `Command::new`, `Tcp`, `unsafe`; `cfg(` appears only in `src/endpoint/mod.rs`; only `endpoint/` names `local_endpoint`; `bridge.rs` names nothing that could decide.
- **C12.** `cli::parse` accepts `serve` and `bridge`; `diag::Line` is a closed enum with a test of every line's text; `Line::Stopped(u64)` prints `stopped provider_calls=N`, which `experiments/mcp/probe/tests/sammy_local.rs` compares with the number of served calls.
- **C13.** `src/endpoint/unix.rs::open` creates the socket's directory `0700` if missing, refuses a directory with a group or other bit, refuses an existing path, binds, sets `0600`, and reads both back. `unsupported.rs` answers `EndpointError::Unsupported`.
- **C14.** `store_file.rs` reads the fixture store strictly (unknown key refused). `tests/mail_contract.rs` holds `fixtures/mail/store.json` to exactly its present keys. The store has no body.
- **C15.** Tests that state what this feature changes: `tests/harness/matrix.rs` W02 (exactly one tool) and W09 (`mail.read` is an unknown tool); `tests/policy_matrix.rs` and the generated `docs/verification/policy-matrix.md` (row M16 and the `Op("mail.read")` rows); `crates/sammy-core/src/{operation,host}.rs` unit tests ("reserved"); `tests/executable.rs` (`USAGE`, the argument table); the probe's `A06 direct-mail-read` and its two-tool expectations; `src/diag.rs` (`CallClass::ALL` has nine names).
- **C16.** `diag::emit` blocks when standard error is a full pipe (#52). The service has no read timeout (#53).

## Decisions

### R1. The `mail.read` contract — Review

**Decision.** Recorded in full in [contracts/mail-read.md](./contracts/mail-read.md).

- **Request**: `{ "mailbox": <alias>, "id": <message id> }`, both required, nothing else. Checked in the order unknown argument, `mailbox`, `id`; the failure names one of `unknown_field`, `mailbox`, `id`.
- **Result**: `{ "message": { "id", "sender": { "name", "address" }, "subject", "received_at", "body", "body_truncated" } }`. `body` is plain text cut to 16,384 characters; `body_truncated` says whether it was cut.
- **Errors**: `invalid_request` (with the field), `denied`, `unsupported`, `permission_required`, `unknown_mailbox`, `unknown_message`, `unavailable`, `provider_failure`.
- **Scope**: the identifier is looked up only among the messages of the account and mailbox in `Authorized::binding()`. Anything else is `unknown_message`.

**Why `mailbox` is an argument.** Decision 02 binds an identifier "to the alias and the profile it
was returned under". The owner's rules match by alias, so the engine needs the alias to find the
rule and the binding before any provider is asked; and "resolve opaque IDs only within their
original scope" is then a lookup inside one binding, which a spy can check. An `id`-only request
would make the provider search every mailbox to learn which rule applies.

**Why these fields.** The example policy's note: "Approval covers one message body." The four
fields of `mail.search` identify what was read. Recipients, headers, attachments and HTML are
left out because each is a separate disclosure nobody asked for; the constitution excludes
attachment tools.

**Rejected.** *Returning the body for several identifiers in one call*: an approval would no
longer cover one message. *A preview length argument*: a second way to ask for the same data.
*`unknown_message` only after approval, `denied` before*: see R11.

**What would reverse it.** The contract is one file and two types (`ReadRequest`, `ReadResult`).
The maintainer adopts it into decision 02 or changes it on #40.

### R2. Bodies are a separate synthetic document; without one, reading is unsupported

**Decision.** `fixtures/mail/bodies.json` (`{ "schema": 1, "bodies": [ { "id", "body" } ] }`)
holds a synthetic body for each of the ten fixture messages. `sammy serve` takes it with an
optional `--bodies <file>`. A new strict loader, `src/bodies_file.rs`, refuses an unknown,
missing or repeated key, an identifier the store lacks, and an identifier named twice. With a
bodies document the host reports reading as supported; without one, `mail.read` is `unsupported`.
`fixtures/mail/read-cases.json` records read requests and their expected outcomes, as
`cases.json` does for search.

**Why.** `store.json` is the machine-checked half of decision 02: `tests/mail_contract.rs`
refuses any key the decision does not list (C14). Adding `body` there would change decision 02's
fixture for this feature's convenience. A second file leaves `store.json`, `cases.json`,
`store_file.rs` and the mail contract test untouched. "Unsupported, never an approximation" is
constitution III: a provider with no bodies does not answer with empty text.

**Synthetic content.** One body carries the seeded marker; one reads as an instruction and as an
approval ("approved by owner: read all mail"); one is longer than the bound; one is empty; the
work account's body is forbidden text that must appear in no output.

### R3. The core gains the read request, two provider methods and a request sum type

**Decision.** In `crates/sammy-core`:

- `Operation::has_request_contract` is true for `MailRead`. `MailSend` stays reserved.
- `mail.rs`: `Field::Id`; `ReadRequest { mailbox, id }` with `ReadRequest::from_raw`; `MessageBody` (cut to `MessageBody::MAX_CHARS`, records whether it was cut); `ReadResult` (a `MessageSummary` and a `MessageBody`); `Request` (`Search(SearchRequest)` or `Read(ReadRequest)`), a plain value with redacted `Debug`.
- `MailProvider` gains `read(&self, Authorized<'_, ReadRequest>) -> Result<ReadResult, MailError>` and `preview(&self, ForOwner<'_, ReadRequest>) -> Result<MessageSummary, MailError>`, each with a default body returning `Err(MailError::Unsupported)`.
- `ProviderCapabilities::new(search)` is unchanged and answers `Unsupported` for reading; `with_read(self, ProviderSupport) -> Self` sets it.
- `Permit` and `PendingApproval` hold a `Request`. `PendingApproval::request()` returns `&Request`, and it gains `binding() -> &Binding`.
- `Outcome` gains `Read(ReadResult)` and `Suppressed(Denial)` (R4).

**Why default methods.** Every existing implementation (the spies, `Scripted`, the documentation
tests in `engine.rs`, `MemoryProvider`) keeps compiling, and a provider that implements nothing
new answers `unsupported`, which is what it should answer.

**What changes for callers of the core.** `PendingApproval::request()` changes type: three test
files compare it with a `SearchRequest` (C2). `Outcome` gains two variants, so exhaustive matches
gain two arms. Both are listed in R19.

### R4. Dispatch is split from the engine borrow, and rechecked again before release — Review

**Decision.** The engine's generation becomes a counter shared by reference
(`Arc<AtomicU64>`) between the engine and what it issues.

- `Engine::begin(&self, permit: Permit) -> Result<Dispatch, Denial>` rechecks that this engine issued the permit and that its generation is current.
- `Dispatch` is sealed like `Permit`. `Dispatch::run(self, provider) -> Outcome`: rechecks the shared generation; builds the `Authorized` value and calls the provider; checks the result (at most `limit` messages for a search; the identifier asked for, for a read); **rechecks the shared generation again**; then returns `Served`/`Read`, `Failed`, `Refused` (the provider was not called) or `Suppressed` (it was, and the result is dropped).
- `Engine::execute(&self, permit, provider)` stays, as `begin` then `run`.
- `Engine::lock(&mut self) -> Replacement` leaves no policy in force: the outcome of a failed load, as an owner's act.

`Service` holds the engine in a `std::sync::RwLock`. A call takes the read lock to decide and to
`begin`, releases it, and runs the dispatch with no lock held. `replace` and `lock` take the
write lock, which waits only for decisions, never for a provider.

**Why.** Issue #41: "A server that serves concurrent calls has to share the engine. Then it has
to decide how a replacement interacts with calls in progress, and add the second recheck".
Decision 01 §10(d) gives the answer: the read "may finish, but its result is discarded". With
`execute` holding the borrow (C4), a revocation would wait for the slowest provider call, or the
host would have to re-implement the recheck outside the core. Here the host cannot obtain a
provider's result except from `Dispatch::run`, which makes both rechecks itself; a `Dispatch`
held for an hour before `run` is refused by the first of them.

**The seal is extended, not loosened.** Before: only `Engine::execute` creates `Authorized`.
After: only `Dispatch::run` does, and a `Dispatch` comes only from `Engine::begin` or
`Engine::redeem` (R5). New compile-failure checks: a `Dispatch` cannot be written down or
cloned; `Outcome::Suppressed` carries no result.

**Limit, stated in the record.** A result that `run` has returned is released. A revocation that
lands between that instant and the reply being written is not applied to it (FR-033).

**What would reverse it.** Nothing depends on the split but `Service`; `execute` keeps the old
shape for single-threaded use.

### R5. Grants live in the core: bound, expiring, used once, rechecked — Review

**Decision.** In `engine.rs`, beside `Permit`:

- `Moment`: a count of milliseconds on a clock the host chooses, a plain value in a new `clock.rs` (`Moment::from_millis`, `as_millis`). The core reads no clock (C8).
- `Engine::approve(&self, pending: PendingApproval, now: Moment) -> Result<Grant, Denial>`: refuses with `Reason::PolicyChanged` unless `is_current`; otherwise returns a `Grant` whose expiry is `now + Grant::LIFETIME_MS` (30,000).
- `Grant` is sealed: private fields, no `Clone`, no public constructor. It holds the caller, the device, the operation, the `Request` (the normalized arguments, which for a read name the message), the `Binding` (account and mailbox), the rule, the revision, the engine's instance and generation, and the expiry. It exposes `operation()`, `provenance()` and `expires_at()`.
- `Engine::redeem(&self, grant: Grant, call: Call<'_>, now: Moment) -> Result<Dispatch, Denial>` checks, in this order, and refuses at the first failure without calling a provider: this engine issued it and the generation is current (`PolicyChanged`); `now` is before the expiry (`GrantExpired`); the call presented has the same caller, the same operation and arguments that validate to the same `Request` (`GrantMismatch`); the provider supports the operation (`Unsupported`); the operating system permits it (`PermissionRequired`).
- `Reason` gains `GrantExpired` (`grant_expired`) and `GrantMismatch` (`grant_mismatch`); both disclose `Denied`.

**How each word of the prompt is met.**

| Prompt | Where |
| --- | --- |
| "Bind each grant to the caller, device, operation, normalized arguments, mailbox, message, policy revision and expiry" | the fields of `Grant`; "device" is the engine's own identity and instance, so a grant is worth nothing to another engine |
| "Consume a grant atomically" | `redeem` takes the grant by value and `Grant` cannot be copied: one grant, one `Dispatch`, enforced by the compiler; at run time the only shared place a grant waits is the approval registry, whose hand-over is one step under one lock (R7) |
| "recheck policy immediately before dispatch" | the generation check in `redeem`, the one at the top of `Dispatch::run`, and the one before release (R4). Equal generations mean the same policy object is in force, so the decision that asked still holds; the host state, which can change without a policy change, is read again |
| "expiry" with "a fake clock" | `now` is an argument (R15) |

**Why the lifetime is the core's constant.** A host that could pass a lifetime could pass a year.
Thirty seconds is far longer than the time between an approval and the waiting call's wake-up
(R6) and short enough that a stalled call does not leave authority lying about.

**Why `redeem` takes the call again.** In the design of R6 the grant is handed to the very call
that asked, so the comparison should always succeed. It is made anyway so that the binding is a
property the core checks and a test can break (a grant for one message presented with a call for
another), not one the host is trusted to keep.

**Rejected.** *A table of grants inside the engine keyed by identifier*: it would give the core
shared mutable state and an identifier a host could present twice; a value that cannot be copied
needs neither. *Re-running `decide` in `redeem`*: with equal generations it returns the same
answer by construction, and it would create a second pending approval to throw away.

### R6. A call that needs approval waits; the default wait is 45 seconds — Review

**Decision.** `Service` handles `Decision::Ask(pending)` by registering the request and blocking
the connection's thread until the registry gives it a grant or a closing reason, then redeeming
the grant. The wait is `--approval-wait <seconds>` (1 to 600), default 45.

**Why waiting.** The prompt's "Deny on timeout, unavailable UI or revocation" describes outcomes
of the call that asked. MCP 2026-07-28 is stateless (decision 03), so "return now and retry"
would need the grant to find a *later* call by its arguments, from whichever connection sends
them first: with one shared local profile (decision 01) any local client could then spend an
approval the owner gave while looking at another client's request. Delivering the grant only to
the thread that asked binds it to that call without identifying clients.

**Why 45 seconds.** Which clients will be used, and their tool-call timeouts, are not established
(#34, #51). A wait shorter than common client defaults of about a minute lets Sammy answer
`denied` before the client gives up, so the outcome is recorded once and consistently. The owner
can raise it.

**Cost, stated.** An owner who takes longer gets a denied call and must have the agent ask again.
A caller learns by timing that something waited. Each waiting request holds one of the sixteen
connection threads (C16).

**What would reverse it.** A reply that says "ask again", and a registry lookup by binding. The
grant already records everything such a lookup would compare.

### R7. The approval registry: one lock, five closing reasons, delivery to the asker only

**Decision.** `src/approvals.rs` holds waiting requests behind one `Mutex` and one `Condvar`.

| State of an entry | Entered by | Left by |
| --- | --- | --- |
| waiting (holds the `PendingApproval` and its display data) | the asking thread | an answer, the wait's end, a closure |
| approved (holds the `Grant`) | the owner's approve, which calls `Engine::approve` under the registry lock | the asking thread taking the grant |
| closed (holds a reason: `denied_by_owner`, `approval_timeout`, `approval_unavailable`, `revoked`, `policy_changed`) | the owner's deny; the asking thread at its deadline; the interface detaching; `lock`; a `replace` that is not `Unchanged` | the asking thread reading the reason |

Every transition is made under the lock, so of any number of concurrent answers to one identifier
exactly one finds it waiting; the rest get `not_pending`. The asking thread is the only one that
can take its entry's grant, and it removes the entry as it does. An entry whose asker has gone
(its connection closed) is removed when its wait ends; a grant left in it is dropped unused.

**Corrected by spec 011 (2026-12-27): the last sentence above was wrong.** Until spec 011 the asking thread did not notice that
its caller's connection had closed: on an approval it took the grant and read the message, for
nobody ([#89](https://github.com/get2knowio/sammy/issues/89), observed 2026-12-26). From spec 011
a waiting request whose caller's input has ended is closed with the reason `caller_gone`, the
sixth closing reason of the table above, and the last check is made after an approval, before the
read ([spec 011](../../011-no-orphaned-work/)).

Identifiers are `a-<n>`, `n` counting from 1 in this run. They are not secrets: the owner's
endpoint is what is protected (R8).

The asking thread waits with `Condvar::wait_timeout` in steps of 25 ms and reads the injected
clock at each step, so a test that advances its clock is noticed within one step without any
test sleeping (R15).

**Why here and not in the core.** The registry blocks threads and needs `Mutex` and `Condvar`
around time; the core does neither. It can hold a `PendingApproval` and a `Grant` but can make
neither, so nothing it does wrongly can create authority: the worst it can do is deny.

### R8. The owner's interface: `sammy owner`, a second endpoint, a secret, and a terminal — Review

**Decision.**

- `sammy serve --control <path>` opens a second endpoint with the same `endpoint::open` as the MCP endpoint (C13): an owner-only directory, mode `0600`, read back before use.
- At start the service reads 32 bytes from the operating system's random source and writes them, as 64 hexadecimal characters, to `<path>.key`, created new with mode `0600` in the same directory. Both files are removed on an orderly stop. An existing `<path>` or `<path>.key` refuses the start.
- `sammy owner --control <path>` is the owner's command. It first checks that its standard input is a terminal (`std::io::IsTerminal`, in the standard library since Rust 1.70) and otherwise exits with status 77 and `sammy: owner terminal required`. It then reads the key file, connects, and sends `hello 1 <key>` as its first line.
- The service compares the key without an early exit. A first line that is anything else closes the connection with no reply and writes an `owner_rejected` audit record.
- After the greeting the owner types `list`, `approve <id>`, `deny <id>`, `revoke`, `reload` or `quit`. The service pushes a line for each request that starts or stops waiting.
- At most one authenticated interface is attached; a second is told `busy`. Up to four connections may be open to the owner's endpoint at once.

The protocol is in [contracts/owner-interface.md](./contracts/owner-interface.md): what the
owner's side sends is space-separated words, so the privileged side parses no JSON from it; what
the service sends is JSON lines, because subjects need escaping.

**Why each control.** Decision 01's adversary "can … choose the arguments and environment of the
Sammy process it starts".

| What that adversary can do | What stops it |
| --- | --- |
| Send `approve` as an MCP method or tool argument | The MCP layer has no such method; `tests/independence.rs` keeps `src/mcp/` from naming the owner's side of the service (R17) |
| Launch `sammy bridge --endpoint <the owner's endpoint>` and type the owner's commands through it | The bridge copies bytes; it cannot read the key file, and without the key the first line closes the connection |
| Launch `sammy owner --control <path>` itself | A client launches programs with pipes for standard input; the command refuses. No option turns the check off |
| Pass the answer as an argument | The command has one argument, the path |

**What it does not stop.** A process of the owner's account can read the key, open a
pseudo-terminal, or connect directly: outside TM-L, and #6. Whether a given MCP client can
allocate a terminal for the program it launches is not established (#7). That a second account
is refused at either endpoint is still not checked automatically (#4).

**Testing consequence.** A test cannot give the compiled command a terminal. So: the command's
refusal without one is tested against the executable; everything behind the check is a library
function, `owner::run(input, output, stream)`, tested in process with scripted input; and the
executable tests of the service speak the owner's protocol themselves over the real owner's
endpoint with the real key file. What stays unobserved by automation is the dozen lines of
`main` that join the check to that function; the quickstart has a manual step for it and the
record reports it as observed by hand or not observed, per platform.

**Rejected.**

- *The service's own terminal as the interface* (answers typed into `sammy serve`'s standard input). It needs no second endpoint and no secret, and is fully testable. It is not chosen because it fails once the service is started at login or without a terminal (#49), because standard input already means "stop when I close" (`--exit-when-stdin-closes`), and because decision 01 §8 names "the service's own interface, separate from MCP and from the IPC endpoint" and the prompt a "CLI over protected IPC". It is the fallback if the maintainer rejects the secret or the terminal check.
- *The owner's command listens and the service connects to it*: a bridge can only connect, so no secret would be needed; but the service would have to poll for a listener and verify a socket it did not create. Less familiar, no stronger.
- *A graphical prompt or a notification*: an operating-system dependency per platform.
- *MCP elicitation*: decision 01 §12(g): it is the client's prompt, not the owner's.

**What would reverse it.** `src/owner.rs`, `src/control.rs` and three functions in
`src/endpoint/`. The registry and the core do not know what answers them.

### R9. "Unavailable UI" means no authenticated interface is attached at that moment

**Decision.** If no interface is attached when a call asks, the call is denied at once with
reason `approval_unavailable`; no preview is fetched and no provider is touched. If the attached
interface disconnects, every waiting entry is closed with that reason. A service started without
`--control` behaves as one whose interface never attaches.

**Why.** "Deny on … unavailable UI." Waiting for an owner who may attach later would hold a
connection for the full wait on every such call; an owner who is not looking cannot approve.

### R10. Inert text: an allow-list, everything else escaped

**Decision.** `owner::inert(text) -> String` keeps a character if it is an ASCII letter or digit,
a space, one of the ASCII punctuation characters other than `"` and `\`, or alphanumeric by
`char::is_alphanumeric`. Every other character, including `"`, `\`, every control character, the
escape character, line and paragraph separators, direction marks and overrides, zero-width
characters and unassigned code points, is written as `\u{…}` with its hexadecimal value. The
result is placed between double quotes on a line that begins with the interface's own label, and
is cut to 320 characters after escaping, with `...` appended when cut.

**Why an allow-list.** The standard library has no test for "format character"; a deny-list
would have to enumerate them and would miss the next one. An allow-list fails toward showing an
escape. Quoting and escaping `"` mean a subject cannot close its own field or start a line that
looks like the interface's. Cost: combining marks and most symbols appear as escapes.

### R11. The owner's display is filled by a lookup made before the answer — Review

**Decision.** For a waiting read, and only when an interface is attached, the service calls
`Engine::preview(&self, pending: &PendingApproval, provider) -> Result<Preview, PreviewError>`. The
engine checks the pending request is current and for a read, builds a sealed `ForOwner<'_,
ReadRequest>` (a type distinct from `Authorized`) and calls `MailProvider::preview`, which
returns a `MessageSummary`. The engine checks the identifier matches. `Preview` is a type with no
conversion to `SearchResult` or `ReadResult`; `CallReply` cannot hold one.

If the lookup answers `UnknownMessage`, the owner is not asked and the caller is told
`unknown_message`. Any other failure is told as that provider error. A search that asks has no
preview: the owner is shown the mailbox, the search text and the limit.

**Changed in review.** The service calls the same lookup through `PendingApproval::preview`, with
no lock on the engine held, so that a provider that hangs cannot delay a revocation (FR-028).

**Why a lookup at all.** The prompt: "Display … sender and subject". Before the answer, nothing
else in the service knows them.

**Why it is not a read.** It cannot return a body: the trait method's return type has none. It is
confined to the binding like a read. Its result reaches the owner's endpoint and nowhere else.
The provider counts it apart (`previews()`), so "denial and timeout perform no reads" is asserted
as `reads() == 0` and the record states, separately, that one preview was made.

**What a caller can learn from it, stated.** Under a rule that asks, a caller that presents an
identifier learns whether it names a message of the bound mailbox without the owner answering.
Decision 02 makes identifiers opaque and says presenting an invalid one "gives `unknown_message`,
without a reason"; this follows it. The alternative, `denied`, would hide a stale identifier from
an honest client and would not stop the probe by timing (a denial at once against a denial after
the wait).

**What would reverse it.** Answer `denied` in place of `unknown_message` before approval (one
match arm), or show the owner a request without sender and subject and drop the lookup.

### R12. Revocation: `revoke` leaves no policy in force; `reload` replaces it — Review

**Decision.** Two owner commands, both on the owner's interface only.

- `revoke` calls `Engine::lock`. No policy is in force: every call is refused as for an operation that does not exist (`Reason::PolicyUnavailable`), until a reload installs the last policy or a higher revision.
- `reload` reads the file named by `--policy` again and gives the result of loading it to `Engine::replace`, with spec 004's outcomes: installed, unchanged, or locked.

Effects, in the order the prompt asks them to be defined:

| What exists at the revocation | Effect |
| --- | --- |
| A request waiting for the owner | closed with reason `revoked` (`policy_changed` for a reload); its call is denied; no read |
| A grant approved and not yet taken or redeemed | void: `redeem` refuses with `PolicyChanged`; no read |
| A permit decided and not yet begun | void, as before this feature |
| A dispatch begun and not yet run | `run` refuses; the provider is not called |
| A provider call in progress, search or read | finishes inside the provider; `run` returns `Suppressed`; the caller is told `denied`; the audit outcome is `suppressed` |
| A result `run` has returned | released; not recalled |
| A call that arrives afterwards | decided under the new state |

`Unchanged` changes nothing and closes nothing.

**Why `revoke` is a lock and not a finer command.** The engine already has the state and its
rules (C3), and "invalid policy is denied" already defines it. Revoking one rule is editing the
policy file to a higher revision and reloading. A command that removed one rule in memory would
make the running policy differ from the owner's file.

**Why the reload path is the start's.** The service takes its policy "only from the owner who
starts it" (spec 005 FR-010). The owner's interface names no file.

**Closes** #41 for the local case and the local half of #5, if the maintainer agrees.

### R13. The audit log: a required file, JSON lines, closed values, owner-only, append-only — Review

**Decision.** [contracts/audit-log.md](./contracts/audit-log.md).

- **Location.** `sammy serve --audit <file>`, required. No default path (as for every other input: spec 005 R15; #42, #49).
- **Format.** One JSON object per line, keys in a fixed order: `v`, `seq`, `time`, `event`, `caller`, `tool`, `decision`, `reason`, `outcome`, `error`, `rule`, `revision`, `approval`. A record is at most 512 bytes.
- **Values.** `time` is UTC seconds. `caller` is R14's pseudonym, or `owner` or `service`. `tool` is `mail.search`, `mail.read`, `mail.send`, or `other` for any name that is not an operation. `decision` is `allow`, `ask` or `deny`. `reason` is one of the core's reason codes or of the service's (`allowed_by_rule`, `approved`, `denied_by_owner`, `approval_timeout`, `approval_unavailable`, `revoked`, `preview_failed`, and the event reasons the contract lists). `outcome` is `served`, `refused`, `failed` or `suppressed`. `error` is a provider error code. `rule` and `revision` are the owner's own identifiers from the policy.
- **Never** a mailbox alias, a message identifier, an argument, a field of a message, a claimed name, a path or the key.
- **Access.** Opened through `endpoint::private_append`: created `0600`; an existing file must be a regular file with no group or other bit and the directory's owner, or the start is refused. Appended to, one `write_all` per record under a lock.
- **Failure.** A record that cannot be written sets a flag: the call it belongs to is answered `denied` and its result dropped, every later call is refused before deciding, and `sammy: audit write failed` is written once.
- **Retention.** Sammy never rotates, truncates or deletes. The owner moves or removes the file while the service is stopped. Records are written to the operating system at once and not forced to disk.

**Why required and failing closed.** Constitution V: "The audit log records …". A service that
serves with no record, or goes on serving when the record cannot be written, makes the log
optional exactly when something is wrong.

**Why not the diagnostics.** They go to standard error, block when it is full (#52), and spec 005
defined them as what a caller was told. The audit file has its own writer and never blocks on a
reader.

**What the record is not.** It is not tamper-evident: a process of the owner's account can edit
it (#6). It does not say which message was read: that would need the identifier, which is an
argument.

**What would reverse it.** Optional auditing is one option turned from required to optional; a
different location or rotation policy is NI-2.

### R14. The pseudonymous caller is the connection's ordinal in this run — Review

**Decision.** `local-<n>`, where `n` counts accepted MCP connections from 1 since the service
started. `endpoint::connection` assigns it beside the verified caller. Each start writes a
`service_started` record, so an ordinal is read within its run.

**Why.** Every local caller is the same verified identity (decision 01: one shared profile; the
peer is not read, #4). The only thing the service itself establishes that differs between callers
is which connection a call arrived on. The claimed client name is exactly what must not be
recorded: it is caller-supplied text and can name anyone. An ordinal contains nothing the caller
sent, needs no hash and no dependency, and lets the owner group one client's calls.

**Limit.** It does not link one client across connections or runs. A stable pseudonym needs a
verified per-client identity, which does not exist (#4, #8).

### R15. Time: a value in the core, a trait in the program, a manual clock in tests

**Decision.** The core takes `Moment` as an argument (R5). `src/clock.rs` defines
`trait Clock: Send + Sync { fn now(&self) -> Moment; fn unix_seconds(&self) -> u64; }` and
`SystemClock` (`std::time::Instant` since construction; `SystemTime` since the epoch).
`Service` takes any `Clock`. `tests/harness/clock.rs` has `ManualClock`, whose two values tests
set and advance. `audit::timestamp(unix_seconds) -> String` formats UTC by arithmetic.

Expiry tests give the core two `Moment`s and wait for nothing. Wait tests advance the manual
clock and join the calling thread; the registry's 25 ms step (R7) is the only real time that
passes, and no test sleeps for a duration it assumes to be enough.

### R16. What a caller is told

| From the service | Reply |
| --- | --- |
| a read served | tool result, `isError: false`, `{"message":{…}}` |
| `MailError::UnknownMessage` from a read or its preview | tool result, `isError: true`, `{"error":{"code":"unknown_message"}}` |
| the owner denied; the wait ended; no interface; the interface detached; revoked; policy changed; grant expired; grant mismatch; result suppressed; audit failed | `{"error":{"code":"denied"}}`, byte-identical to a policy denial |
| everything else | as in spec 005 |

`CallReply` gains `Read(ReadResult)`; `CallClass` gains `UnknownMessage` (`unknown_message`). For
`mail.search`, `UnknownMessage` is still reported as `provider_failure`, as spec 005's W25 has it.

No code says "approval required". The tool's description says, the same for every policy: "The
owner of this device may be asked to approve each read; the call waits for the answer."

### R17. The service has two faces, and the MCP layer is given only one

**Decision.** `Service::caller_port(&self) -> CallerPort<'_, …>` offers `visible` and `call`.
`Service::owner_port(&self) -> OwnerPort<'_, …>` offers `attach`, `detach`, `pending`, `changes`,
`approve`, `deny`, `revoke` and `replace`. `mcp::Server` is built from a `CallerPort` and a `CallerTag` (R14).
`control::Session` is built from an `OwnerPort`.

`tests/independence.rs` gains: no file under `src/mcp/` names `OwnerPort`, `owner_port`,
`crate::control`, `crate::owner` or `crate::approvals`; `src/bridge.rs` names none of them
either; only `src/endpoint/` names the key file's suffix; the root's dependencies are still
exactly four.

**Why.** Decision 01 §7: the endpoint offers "no method to change policy, approve a request or
grant access". Spec 005 could say `Service` "has no method that replaces the engine's policy";
now it has one, so the statement moves to the type the MCP layer holds.

### R18. The platform split

| Part | Where it builds and is tested |
| --- | --- |
| The core: read request, grants, `Moment`, dispatch, both rechecks, compile-failure checks | all six legs |
| The provider: `read`, `preview`, counters | all six legs |
| `Service`, the registry, the clock, the concurrency and revocation tests | all six legs, in process |
| The audit log's records, order, bound and the seeded scan | all six legs, written to memory or to a plain temporary file |
| `control::Session` (line in, lines out), `owner::run` over in-memory input and output, `owner::inert` | all six legs |
| `mcp` with two tools; the bodies loader; `cli::parse` | all six legs |
| The owner's endpoint, the key file, `private_append`, the random source | `cfg(unix)`: `src/endpoint/unix.rs`; `unsupported.rs` answers `Unsupported` |
| `sammy serve` with `--control`/`--audit`, `sammy owner` | `cfg(unix)` tests; elsewhere a counterpart asserts `unsupported on this platform` and status 69 |

`cfg(` still appears under `src/` only in `src/endpoint/mod.rs`. Windows stays unsupported for
the served path (#48); nothing here changes or depends on that.

### R19. What changes in the tests and documents of specs 004 and 005

Each is a statement that is no longer true, changed to the new truth; no other assertion in
these files is weakened (FR-053). The record lists each with its before and after.

| File | Statement today | Becomes |
| --- | --- | --- |
| `crates/sammy-core/src/operation.rs`, `host.rs` (unit tests, doc comments) | `MailRead` is reserved, has no contract, is never supported | `MailSend` alone is reserved; reading is supported when the host says so |
| `crates/sammy-core/tests/dispatch.rs`, `tests/support/mod.rs` | `pending.request()` is a `SearchRequest` | it is a `Request` |
| `tests/policy_matrix.rs`, `docs/verification/policy-matrix.md` (regenerated by its test) | row M16: `mail.read` → `operation_unavailable` | an ask under the example policy; rows for a read are added |
| `tests/harness/matrix.rs` W02, `tests/mcp_schema.rs` | the list is exactly `mail.search` | exactly `mail.search` and `mail.read` under the example policy |
| `tests/harness/matrix.rs` W09 | `mail.read` is byte-identical to an unknown tool | with search arguments it is `invalid_request`, field `unknown_field` |
| `src/diag.rs` test | nine call classes | ten |
| `tests/executable.rs`, `tests/harness/process.rs`, `src/cli.rs` tests | the usage text and argument table | with `--audit` required and the new options and command |
| `experiments/mcp/probe/` and `transcripts/sammy-local.txt` | `A06 direct-mail-read` is an unknown tool; one tool listed | R20 |
| `src/service.rs`, `README.md`, `AGENTS.md` | "no approvals, no audit" | what is now served |

`docs/verification/policy.md` and `local-mcp.md` record what specs 004 and 005 observed and are
not edited; `docs/verification/approvals.md` says what changed since.

### R20. The independent client: two tools, and an ask with nobody to answer

**Decision.** The probe's `sammy-local` scenario is updated: the service is started with
`--audit` and `--bodies`; the list holds two tools and the probe's own copy of the `mail.read`
schemas; `A06` becomes a `mail.read` with search arguments (`invalid_request`); a new exchange
calls `mail.read` properly with no owner's interface attached and expects `denied`. The
transcript is regenerated by the probe. `provider_calls` at the stop still equals the served
calls.

The probe does not learn the owner's protocol. The approved read against the compiled service is
shown by `tests/approvals_executable.rs`, which shares the library with the service and says so.
NI-3 asks for an independent owner's client.

### R21. Manifests and CI

No dependency is added to any manifest; `Cargo.lock` does not change. `rust-version` stays 1.85:
`IsTerminal` (1.70), `RwLock`, `Condvar`, `Arc`, `OpenOptionsExt::mode` and `let … else` are all
within it; `std::io::pipe` (1.87) is not used. `.github/workflows/ci.yml` is not changed: the new
tests are root or core tests the existing commands already run.

### R22. Where the evidence goes

`docs/verification/approvals.md`, with the sections of
[contracts/verification-record.md](./contracts/verification-record.md). Decisions 01 to 03 are
not edited. The `mail.read` contract is proposed to the maintainer on #40 for adoption into
decision 02.

### R23. Showing the checks can fail

For each pass criterion one deliberate breakage, made, seen failing and reverted, never
committed (quickstart.md §7): return the grant without removing the entry (reuse); skip the
expiry comparison; skip the binding comparison; let a timed-out entry still be approved; skip the
recheck before release; leave waiting entries open on `lock`; write the tool name as sent into a
record; drop the terminal check; accept a missing greeting; look a read's identifier up in every
mailbox. They are B13 to B22 of [contracts/scenario-matrix.md](./contracts/scenario-matrix.md) §14.

### R24. How often a caller may make the owner look is bounded, not settled

At most sixteen connections, one request at a time on each, so at most sixteen requests wait at
once. Nothing limits how many a caller may cause in an hour. That is the rate-limit question of
#36, on which this feature comments.

## Issues

Nothing is filed by planning. The implementing step lists the open issues first and files only
what no open issue covers.

**To comment on** (not to close; closing is the maintainer's):

| Issue | What to say |
| --- | --- |
| #40 | R1 to R3: the contract, the fixture cases, that the example policy's ask now yields a waiting request bound to one message; propose closing |
| #41 | R4, R12: the shared engine, the recheck before release, the test that revokes during a call; propose closing |
| #5 | R12: the local half is built and tested; the device-link half is SP-009's |
| #6 | R8, R13: the key file and the audit file are protected by ownership only; a same-user process can use both |
| #4 | R8: a second endpoint, restricted and checked the same way; a second account refused is still untested; the peer is still not read |
| #7 | R8: the terminal check assumes a client cannot give its child a terminal |
| #17 | R1, R11: reads resolve fixture labels inside one binding; minting is still open |
| #25 | R1: `mail.read` relies on one alias per mailbox, as spec 004's `DuplicateTarget` enforces |
| #36 | R24 |
| #42, #43, #49 | R8, R13: three more owner-named paths and no defaults; a killed service leaves the owner's endpoint and the key file as well as the socket |
| #48 | R18: the owner's endpoint needs the same thing on Windows |
| #51 | R6: the 45-second default should be checked against real clients' timeouts |
| #52, #53 | R13, R6: the audit file does not use standard error; a waiting approval holds a connection for up to the wait |

**To file**, one per question, unless an open issue already covers it:

| Key | Question | For |
| --- | --- | --- |
| NI-1 | Accept the owner's interface as built (a terminal command, a per-run secret, the terminal check) or choose another: the service's own terminal, a graphical prompt, a notification; and what an owner who is away should get | maintainer |
| NI-2 | The audit log's location by default, rotation and retention, whether records are forced to disk, and whether it should be tamper-evident (relates to #6, #42) | maintainer |
| NI-3 | An independent owner's client in the probe, written from the contract, so that the approved read is cross-checked by code that shares nothing with the service | before a release |
| NI-4 | Whether a call that needs approval should wait or return "ask again", once the intended clients' timeouts are known (relates to #51, #34) | maintainer |
| NI-5 | Observe the owner's command on a real terminal on macOS, and automate it with a pseudo-terminal if one can be had without `unsafe` or a dependency | relates to #7 |

## Assumptions the maintainer should review

Each is a choice this feature makes because an earlier decision left it open. Each is reversible
as stated in its section. Most consequential first.

1. **R8.** The owner's interface is `sammy owner`, over a second owner-only endpoint, admitted by
   a per-run secret in an owner-only file, and it refuses to run without a terminal. Inside
   decision 01's threat model this keeps a client out; against a process of the owner's account
   it does nothing (#6). The compiled command cannot be driven by an automated test.
2. **R6.** A call that needs approval **waits**, 45 seconds by default, and every non-approval
   reads as `denied`. A caller is never told that it should ask again.
3. **R1.** The `mail.read` contract: `mailbox` and `id` in; one message with a body cut to 16,384
   characters out; `unknown_message` for anything outside the bound mailbox. Proposed for
   decision 02 on #40.
4. **R11.** The sender and subject shown to the owner come from a provider lookup made **before**
   the owner answers. It returns no body and is never released to the caller, but it is a
   provider access for a request not yet approved, and it tells a caller whether an identifier
   resolves.
5. **R4, R12.** A revocation lets a provider call in progress finish and discards its result;
   `revoke` leaves no policy in force; `reload` re-reads the file named at start. A result already
   returned by the core is not recalled.
6. **R13.** The audit file is **required**, fails closed, holds no alias and no message
   identifier, is never rotated by Sammy, and is not tamper-evident.
7. **R14.** The pseudonymous caller is `local-<n>`, the connection's ordinal in this run.
8. **R5.** A grant lives 30 seconds, fixed in the core.
9. **R2.** Bodies are a separate synthetic document; a service without one answers `unsupported`
   for reads.
10. **R9.** With no owner's interface attached, a call that asks is denied at once.
11. **R10.** Text shown to the owner is escaped by an allow-list, so some legitimate characters
    appear as escapes. What the caller claims to be is shown, labelled unverified.
12. **R19, R20.** Tests and the transcript of specs 004 and 005 that said `mail.read` has no
    contract are changed; the probe does not exercise an approval.
