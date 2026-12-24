# Research: Deliver the First Local MCP Search

**Feature**: `specs/005-local-mcp-search` | **Date**: 2026-12-24 | **Spec**: [spec.md](./spec.md)

This file records what was read while planning, what was run in a throwaway directory outside the
repository and what it showed, the design decisions that follow with their reasons and rejected
alternatives, how the design relates to decision 03's recommendation and proposed contract
revisions, and the issues to reference, comment on and file. **Nothing here is a pass.** The
observations were made once, on one Linux host, with throwaway code that is not in the
repository. Implementation repeats every one that matters with the committed code before any of
it is reported as a result.

Several earlier decisions left a question open that this feature must answer to proceed. Each
such answer is marked **Review** in its heading, is meant to be reversible, and is listed again
under [Assumptions the maintainer should review](#assumptions-the-maintainer-should-review).

## How to read the labels

| Label | Meaning |
| --- | --- |
| **observed in planning** | Seen in the output of a command run on 2026-12-24 on the planning host (Linux x86_64, rustc and cargo 1.97.0; cargo 1.85 where stated), against throwaway code in `/tmp/claude-0/s/018088596268/scratchpad/obs`. Evidence for the plan, not a result of the feature. |
| **documented** | A file of this repository, or a source it pins, says it. The file is named. |
| **inferred** | Reasoned from documented or observed facts. |
| **untested** | Neither documented in what was read nor observed. |

## What was read

`AGENTS.md`, `CLAUDE.md`, `README.md`, `CONTRIBUTING.md`, `.specify/memory/constitution.md`
(v1.0.0), `.claude/speckit-next.json`, `Cargo.toml`, `Cargo.lock` (package names),
`rust-toolchain.toml`, `.gitattributes`, `release-please-config.json`,
`.github/workflows/ci.yml`, `.github/dependabot.yml`, `specs/prompts/SP-005` and `SP-006`,
`docs/decisions/01-trust.md` and `03-mcp.md` in full, `docs/decisions/02-mail.md` sections 1, 2
and 4 to 8, `docs/verification/policy.md`, every file of `crates/sammy-core/src/` (the public
surface in full; `engine.rs`, `decision.rs`, `caller.rs`, `host.rs` and the provider trait in
`mail.rs` line by line), `crates/sammy-core/tests/independence.rs`, `src/main.rs`, `src/lib.rs`,
`src/policy_file.rs`, `tests/support/mod.rs` and `tests/support/conformance.rs`,
`tests/policy_fixture_conformance.rs`, `tests/workspace_layout.rs`, `fixtures/mail/README.md`,
`store.json` and `cases.json`, `fixtures/policy/example-owner-policy.json`, under
`experiments/mcp/`: the three manifests, `README.md`, `mock/src/{main,server,scrub,diag,schema}.rs`,
`mock/tests/common/mod.rs`, `probe/src/{lib,main,scenario,wire}.rs`,
`probe/tests/independence.rs` and `transcripts/local-stdio.txt`; the spec, plan, research,
tasks, quickstart and contracts of `specs/004-policy-engine/`; the titles of the open issues (#3
to #44) and the bodies of #4, #17, #23, #26 to #30, #32 to #34, #36 and #41 to #44, with the
comment on #30.

From the MCP specification at the pin decision 03 uses
(`modelcontextprotocol/modelcontextprotocol@fb2bcf7ed6be7c262d60b4323690b08d08b8c1ad`,
`docs/specification/2026-07-28/`): `basic/transports/stdio.mdx` (the first 80 lines),
`server/discover.mdx` (the request and response) and the lines of `basic/index.mdx` found by
searching for the server-information member and the error codes. Retrieved from
`raw.githubusercontent.com` on 2026-12-24. No other page was read; every other statement about
the protocol here is taken from decision 03, which read more.

Not read: the published specification site (refused by the network policy, as decisions 01 and 03
record); the source of `rmcp`; any documentation of an operating system's local IPC.

## Prerequisites

| Prerequisite of the prompt | Status (documented) | Used here for | Gap |
| --- | --- | --- | --- |
| "Requires 04" | The policy core is merged (`d812692`, PR #45). Its record says pass, observed on all six CI platforms | `Engine::decide`, `Engine::execute`, `Engine::visible_operations`, the sealed `Authorized`, the synchronous `MailProvider` trait, `Disclosure`, `policy_file::load`, the example owner policy | Only the first of decision 01's two rechecks exists (#41); `mail.read` has no request contract (#40); nothing assigns a device identifier (#43) or stores a policy (#42) |
| "The contract [and] fixtures ... from 02" | Decision 02 is merged (PR #22): `pass` as a synthetic contract | The three arguments, matching, order, limit, the four fields, the provider errors; `fixtures/mail/store.json` and the 23 cases | Decision 02 leaves ID minting (#17) and error precedence (#23) open; neither blocks a fake provider that uses the labels |
| "The ... client probe from 02–03" | Decision 03 is merged (PR #37): local interoperability `pass`, observed on all six CI platforms, for a client-launched mock. `experiments/mcp/probe` depends on `serde_json` alone | The wire shapes of its transcript; the probe itself, extended with one scenario | The probe has only ever driven a server it launched directly. The owner-restricted local IPC of L2 is untested (#4), and decision 03 says so |
| Decision 01 (named by the prompt: "the identity boundary selected in 01") | Merged (PR #11). L1 `stop`, L2 `revise`, overall `pass` at design level and untested | The whole process shape (R1 to R3) | Nothing of L2 has been observed on any platform (#4, #6, #7) |

No prerequisite fails. One is weaker than its label suggests: "a passing local probe" passed for
the L1 shape, which decision 01 stops as an enforcement point. This feature is the first to run
the probe across the L2 boundary.

**What must not be depended on.** `experiments/mcp/mock` is read for its wire shapes only. The
server shares no code with it. The fixture provider under `tests/support/` says of itself that it
"is not the fake provider of SP-005"; it stays a test double of spec 004.

## Observations made in planning

All in the scratch directory named above; none is a result.

| ID | Command or check | Observed |
| --- | --- | --- |
| O1 | A function `fn sync<T: Send + Sync>() {}` called as `sync::<sammy_core::Engine>()`, built with `cargo +1.85 run` against `crates/sammy-core` by path | Compiled: an `Engine` can be shared by reference between threads |
| O2 | `std::fs::DirBuilder::new().mode(0o700).create(dir)`, then `std::os::unix::net::UnixListener::bind(dir/"s.sock")`, then `std::fs::symlink_metadata` on both | Directory mode `700`. Socket mode right after `bind`: `755` (the process umask applied). After `set_permissions(0o600)`: `600`, `file_type().is_socket()` true, and the socket's `uid()` equals the directory's |
| O3 | A second `UnixListener::bind` on the same path | `Err(AddrInUse)` |
| O4 | A client that writes two lines, calls `shutdown(Shutdown::Write)`, then reads to the end; a server thread that answers each line and returns at end of input | The client read both replies and then end of file: a half-close carries "no more requests" without losing replies |
| O5 | `UnixListener::bind` on a path with a 120-character final component | `Err(InvalidInput)` |
| O6 | `rustup toolchain list` | `stable` (1.97.0), `1.85` and `1.99` are installed on the planning host, so the declared minimum can be exercised locally |
| O7 | `id -u`; `getent passwd nobody` | The planning host runs as uid 0 and has an account `nobody`, so "a second account is refused" could be tried by hand on this host. It cannot be asserted in CI, which has no second account the test may assume |
| O8 | `curl` of three specification pages at the pin from `raw.githubusercontent.com` | HTTP 200 each. The stdio page says messages are "delimited by newlines, and MUST NOT contain embedded newlines", that the server "MUST NOT write anything to its `stdout` that is not a valid MCP message", and that "the wire format (one newline-delimited JSON-RPC message per line over a reliable bidirectional byte stream) works unchanged over Unix domain sockets ... Custom transports built on such streams SHOULD reuse this framing" |

Everything in O1 to O5 uses the standard library only and compiled with the declared minimum
toolchain.

## Decisions

### R1. Process shape: an owner-started service decides; a client-launched bridge carries — Review

**Decision.** One executable, `sammy`, with two commands.

- `sammy serve` is the service. The owner starts it and names the policy file, the store file,
  the device identifier and the endpoint. It builds the `Engine`, loads the provider, opens the
  endpoint and answers MCP requests. It is the only process that links the policy core's decision
  path to a provider.
- `sammy bridge` is what an MCP client is configured to launch. It takes the endpoint's location
  and nothing else, connects, and copies bytes: standard input to the endpoint, the endpoint to
  standard output. It does not parse a line.

**Why.** The prompt: "Connect the Rust policy core to an MCP stdio server using the identity
boundary selected in 01. Use a thin stdio bridge if the policy runs in an owner-managed process."
Decision 01 gives a server the client launches (L1) the verdict `stop` "as the place where an
owner's policy is enforced" and selects L2, with five required changes (its section 13). Each is
met by construction:

| Decision 01, L2 required change | Here |
| --- | --- |
| (1) the service makes every decision; the relay decides nothing | The bridge has no JSON reader, no policy type and no provider; `tests/independence.rs` asserts what `src/bridge.rs` may name |
| (2) one shared local profile | Every accepted connection is `VerifiedCaller::local_endpoint()` (R9) |
| (3) the relay never starts the service | The bridge spawns no process; the same independence test forbids `std::process::Command` in `src/` |
| (4) unsupported where the endpoint cannot be restricted and checked | R2, R3 |
| (5) no policy or approval method on the endpoint | The endpoint speaks the three MCP methods of R13 and nothing else |

One executable rather than two keeps the quickstart to one build and one path, and lets a root
integration test reach both through `CARGO_BIN_EXE_sammy`.

**Rejected.** *Serve MCP on the executable's own stdio* (the prototype's shape): that is L1. A
"demo mode" that did so over the fake provider would ship the stopped shape in the product
binary, one flag away from misuse. *Two executables*: a second binary target, a second path in
every client configuration, nothing gained. *A relay that parses and re-serializes*: it would be
a second reader of the request that could disagree with the service (the concern of issue #27),
and it would have to be trusted.

**What would reverse it.** Decision 01 names the evidence that would turn L1 into `revise`. If
the maintainer rejects L2, `src/bridge.rs` and `src/endpoint/` are removed and
`mcp::Server::handle_line` (R4) is called on standard input instead; nothing else moves.

### R2. The endpoint: a Unix domain socket in an owner-only directory, standard library only — Review

**Decision.** On targets where `cfg(unix)` holds (the Linux and macOS legs), the endpoint is a
Unix domain socket at the path the owner gives. The service restricts and checks it in this
order, and the first failure ends it with nothing served:

1. If the path's parent directory does not exist, create it (one level) with mode `0700`.
2. Read the parent without following a symbolic link. It must be a directory and have no group
   or other permission bit (`mode & 0o077 == 0`). Otherwise: `endpoint not restricted`.
3. The path itself must not exist (checked without following a link). Otherwise:
   `endpoint path exists`.
4. Bind the listener; set the socket's mode to `0600`.
5. Read both again. The path must be a socket with no group or other bit; the parent must still
   pass step 2; and the socket's owner must equal the parent's owner, which shows the directory
   belongs to the account the service runs as. Otherwise remove the socket and report
   `endpoint not restricted`.
6. Only then write the diagnostic `sammy: serving` and accept connections.

The parent directory is the control, checked before the socket exists: O2 shows the socket is
created with the process umask's mode, and step 4 corrects it only afterwards. The directory
closes that window.

**Why.** Decision 01: "If the service cannot restrict the endpoint to the owner's account and
check that it did, it reports unsupported and serves nothing." The specification allows the
stdio framing over a Unix domain socket (O8). Everything needed is in the standard library and
compiles on 1.85 (O1 to O5), so no dependency, no `unsafe` and no async runtime is added.

**What is and is not shown.** Observed in planning: the modes and the ownership comparison (O2).
Inferred: that the operating system refuses another account that lacks search permission on the
directory. **Untested**: a second account actually being refused, on any platform (#4 asks for
exactly that). The peer's identity is not read: the standard library's `peer_cred` is unstable,
and decision 01 says that with one shared profile "no peer identification is needed".

**Rejected.** *Loopback TCP with a token in an owner-only file*: any account on the device can
connect; the control becomes a secret that must be generated, stored and compared, and its file
needs the same restriction anyway. *An abstract-namespace socket*: Linux only, and it has no
file permissions. *`tokio` for `peer_cred`*: an async runtime and its tree for a check decision
01 does not require (issue #30). *Taking over a stale socket automatically*: a service that
removes a path it did not create is a hazard; the owner removes it.

**Limits to record.** The path must fit the platform's socket address (O5); tests therefore
build short paths. A service that is killed leaves its socket behind and the next start refuses
it (step 3) until the owner removes it. Where the endpoint lives by default is not decided:
the owner names it (issue NI-2).

### R3. Where the endpoint cannot be restricted and checked, Sammy is unsupported — Review

**Decision.** On targets where `cfg(unix)` does not hold (the two Windows legs), `sammy serve`
and `sammy bridge` write `sammy: unsupported on this platform`, serve nothing and exit with
status 69. The choice is made by target configuration: `src/endpoint/unix.rs` under
`#[cfg(unix)]`, `src/endpoint/unsupported.rs` under `#[cfg(not(unix))]`, one interface. Everything
else (the policy core, the provider, the MCP request handling, the store and policy loaders)
is platform-neutral, builds on Windows and is tested there in process.

**Why.** The Rust standard library offers no local IPC on Windows that a program can restrict to
one account *and check*: reading or setting a named pipe's access list goes through the Windows
API, which is `unsafe` to call, and the workspace forbids `unsafe`. Decision 01's rule for that
case is unsupported, and the constitution's is the same ("a platform that cannot enforce the
approved scope reports unsupported rather than approximating it"). Serving on Windows with a
restriction that is assumed and unchecked would be the approximation.

**What this costs, plainly.** After this feature, the served path, the bridge and the
independent client's run exist on Linux and macOS only. On Windows the prompt's pass condition
("a fresh checkout can reproduce the allowed and denied calls") is **not** met and is reported as
unsupported, not as passing. SP-008 (classic Outlook) cannot be reached through MCP until this is
settled.

**Rejected, with what each would need.** (a) *A named pipe with the operating system's default
access list and no check*: breaks "check that it did"; whether the default excludes other
accounts was not read in any retrieved source. (b) *A dependency that wraps the Windows API
safely*: possible, but its `unsafe` would be ours to audit (issue #32 is the same question for
the SDK), none was evaluated, and it should be the maintainer's choice. (c) *Unix domain sockets
on Windows*: not in the standard library's stable surface. Each is a candidate for issue NI-1.

**What would reverse it.** A reviewed way to create, restrict and check a Windows endpoint under
the workspace's rules replaces `unsupported.rs`; no other file changes.

### R4. The protocol layer is written by hand; the MCP SDK is not linked — Review

**Decision.** The three methods are implemented in the root package over `serde_json`, which the
root package already depends on. No MCP library, no async runtime and no derive macro is added.
`mcp::Server::handle_line` takes one request line and returns at most one reply line; it knows
nothing about sockets, threads or processes.

**Why.** Decision 03 recommended building on `rmcp` 3.17.0 "behind an adapter that scrubs the
SDK's error replies", and listed what had to be settled first. Issue #30 put the alternative on
the table: "Decide whether the product takes these, pins older versions, or writes the small
protocol surface itself." Planning weighed the two against the questions decision 03 left open:

| Open question | With `rmcp` 3.17.0 | Written by hand |
| --- | --- | --- |
| Minimum Rust (#30) | 1.89 for the tree (decision 03 §4); the root declares 1.85 and CI checks it | unchanged, 1.85 |
| Dependencies (#30) | 55 packages on Linux, 57 on Windows, an async runtime | none added |
| SDK errors repeat caller input (#26, CR-1) | a transport wrapper must scrub every outbound error; one reply bypasses it | every reply is fixed text written here; there is nothing to scrub |
| Repeated argument key (#27, CR-3) | invisible to the handler | visible; refused (R12) |
| SDK departures from the revision (#33) | `ping` answered before the service opens; an `id` dropped | not inherited (R13) |
| SDK logging and `unsafe` (#32) | to audit before a log subscriber is installed | not linked |
| The provider interface is synchronous (spec 004, R16) | needs a blocking bridge into the runtime | called directly |
| Conformance to the revision | the SDK's authors carry it | ours to carry; held to the committed wire shapes by the independent probe |

The surface is small: three methods, six fixed protocol errors and two result shapes. The probe
of decision 03 already writes and reads the same protocol by hand from the specification text,
and its transcript records byte for byte what the SDK-based mock answered, so there is an
independent reference for every shape this layer emits.

**The cost.** This **differs from decision 03's local recommendation**. Conformance with the
revision, and with each later revision, becomes this project's work. No real MCP client has been
run against either implementation except the Inspector, once, against the mock (decision 03
§10); issue #34 stays open and applies equally to both.

**What would reverse it.** The layer is one module tree (`src/mcp/`) with one entry point. To
adopt the SDK, the maintainer raises the minimum Rust version (R5), replaces `src/mcp/` with an
SDK handler and the scrubber of the prototype, and keeps the probe scenario and the scenario
matrix as the acceptance test: they do not name the implementation.

### R5. The minimum Rust version stays 1.85; no registry dependency is added — Review

**Decision.** `rust-version` in `[workspace.package]` is not changed, and the `msrv` CI job keeps
its command. The root package gains one dependency, the new workspace crate of R6. `Cargo.lock`
gains that one path package and nothing from a registry.

**Why.** The repository's constraint is that the minimum is not raised silently. With R2 and R4
nothing needs a newer compiler, so the honest position is that raising it is **not** the only
way, and it is not done. `experiments/mcp` keeps its own declared 1.89 because its mock still
links the SDK; it stays outside the root workspace and outside the `msrv` job, as today.

**If the maintainer prefers the SDK** (R4 reversed), the minimum must rise to at least 1.89
for the root package, and the `msrv` job and `tests/workspace_layout.rs` with it. That would be
an explicit decision of the maintainer's, not something this feature does.

### R6. The fake provider is a crate of its own that depends on the core alone — Review

**Decision.** A new workspace member, `crates/sammy-mail-memory`, holds `MemoryStore` and
`MemoryProvider`. Its manifest lists exactly one dependency, `sammy-core` by path, and no
development, build or target dependency. It reads no file and no JSON: a store is built from
typed values.

**Why.** "Keep the provider independent of MCP." Spec 004 met the same kind of requirement for
the core with a crate boundary, for the reason its plan gives: "modules in one package share that
package's dependencies, so the boundary would rest on review alone". The provider cannot name
the protocol layer because that layer lives in a package it does not depend on, and
`crates/sammy-mail-memory/tests/independence.rs` asserts the manifest. It is also where SP-007
and SP-008 will look for the reference behaviour, without pulling in a server.

**Rejected.** *A module of the root package*: independence by convention only. *Putting it in
`sammy-core`*: the core would gain data and a second reason to change. *Promoting the fixture
provider of `tests/support/`*: it reads `serde_json::Value` on every call, is `!Sync`, and says
it is not this provider.

### R7. The store document is the fixture format, read strictly by the root package

**Decision.** `src/store_file.rs` turns the text of a store document into a `MemoryStore`. The
format is exactly that of `fixtures/mail/store.json`, `schema` 1, as `fixtures/mail/README.md`
defines it. The loader refuses, as a whole: text over 1 MiB, text that is not one JSON value, a
repeated key, an unknown key, a missing key, a wrong type, `schema` other than 1, a message
whose account or mailbox the document does not declare, a malformed message identifier or time,
and two messages with one identifier. Its errors name a defect and a position and repeat no text
of the document, like those of `policy_file`.

- The document's `aliases` are read for shape and **not used**: the owner's bindings live in the
  policy (spec 004, R13), and a provider takes the mailbox from `Authorized::binding`.
- A message's `unread` and `role` are checked for type and dropped at load. An account's
  `address` likewise. The provider therefore holds nothing it must not return except the account
  key and the mailbox name, which it needs to scope a search.

**Why here.** The loader needs JSON, and the provider crate must not (R6). `policy_file.rs` is
the precedent and is not changed; the two loaders keep separate private trees because the policy
tree discards the numbers the MCP reader must keep.

### R8. Composition: one `Service` value, shared by reference, one thread per connection

**Decision.** `src/service.rs` defines `Service<P, H>`: an `Engine`, a provider `P: MailProvider`
and a host `H: Host`, where `Host` is a one-method trait returning the current `HostState`. It
has two operations, both free of JSON: the tools a caller may be shown, and one call (caller,
claimed metadata, tool name as sent, `RawArguments`) answered with a `CallReply`. Inside one
call it runs `Engine::decide` and, for an allow, `Engine::execute`, back to back.

The endpoint server accepts connections in a loop and gives each its own thread
(`std::thread::scope` is not used: connections outlive no borrowed frame; the service is held in
an `Arc`). Requests on one connection are answered in order. At most 16 connections are served
at once; a further connection is closed without a reply.

**Why this is enough for issue #41 in this feature.** The engine is built once and never
replaced while the service runs (the spec's clarification), so it is shared immutably (O1), no
lock is needed, and a policy cannot change between `decide` and `execute` or before a result is
released. The second recheck of decision 01's flows is therefore trivially true here and is
**not exercised**. Sharing an engine that can be replaced, and the recheck before release, remain
SP-006's (#41, #5); the record says so.

**The host.** The in-memory provider needs no operating-system permission and supports search,
so its host answers `OsPermission::Granted` and `ProviderSupport::Supported`. The trait exists
so that tests can supply the other states and so that a native adapter can report its own.

### R9. The caller is what the endpoint establishes; the client's description is carried and never read

**Decision.** `src/endpoint/` hands every accepted connection to the protocol layer with
`Caller::Verified(VerifiedCaller::local_endpoint())`. Nothing else in the root package calls
`local_endpoint` outside tests. The client's name and version, when its request metadata gives
them as text, become `ClaimedMetadata` on the `Call`; anything else there is ignored. In-process
tests also drive the layer with `Caller::Unknown` and see an empty tool list and the unknown-tool
error for every call.

**Why.** Constitution II and decision 01 §12 (a) to (c). `VerifiedCaller::local_endpoint` is
documented as "only for the code that accepted a connection on the owner-restricted local
endpoint"; R2's check is what entitles the service to call it.

### R10. What a caller is told: the core's five classes on the wire; an "ask" is `denied` — Review

**Decision.**

| From the core | Reply |
| --- | --- |
| `Disclosure::NoSuchOperation` | protocol error `-32602`, message `Unknown tool`, no data |
| `Disclosure::InvalidRequest(field)` | tool result, `isError: true`, `{"error":{"code":"invalid_request","field":<field>}}` |
| `Disclosure::Denied` | tool result, `isError: true`, `{"error":{"code":"denied"}}` |
| `Disclosure::Unsupported` | the same with `unsupported` |
| `Disclosure::PermissionRequired` | the same with `permission_required` |
| `Decision::Ask(_)` | the same as `Denied`; the pending value is dropped |
| `Outcome::Failed(MailError)` | tool result, `isError: true`, code `unknown_mailbox`, `unsupported`, `permission_required`, `unavailable` or `provider_failure`; `UnknownMessage`, which a search cannot produce, is reported as `provider_failure` |
| `Outcome::Served(result)` | tool result, `isError: false`, `{"messages":[...]}` |

The reason code, the rule and the revision never leave the service, not even on its standard
error (R14): the audit record is SP-006's.

**Why `denied` for an ask.** An approval must come through "an owner-only interface separate
from MCP" (constitution I), and none exists. SP-006's prompt says to "deny on timeout,
unavailable UI or revocation"; here the interface is always unavailable. A distinct code would
tell a caller which of the owner's rules ask. The example policy does not reach this path:
`mail.read`, the operation it asks for, has no request contract and is refused as unknown (#40).

**What would reverse it.** SP-006 replaces the one match arm.

### R11. The published schema lists every code, and the server validates every call itself

**Decision.** `tools/list` publishes the input schema of decision 03 §6 unchanged, and an output
schema that is decision 03's with the error codes extended to the seven of R10:
`invalid_request`, `denied`, `unsupported`, `permission_required`, `unknown_mailbox`,
`unavailable`, `provider_failure`. Both are written by hand in `src/mcp/schema.rs` and given in
full in [contracts/mcp-surface.md](./contracts/mcp-surface.md). `tests/mcp_schema.rs` produces
each listed code through `handle_line` and fails on a code that is not listed. This is what issue
#44 asks for ("Done when: SP-005's `mail.search` output schema lists every code the server can
return, with a test that produces each").

The schema describes; it does not enforce. Every call is validated by `SearchRequest::from_raw`
in the core, in decision 02's order, as part of `Engine::decide`. The tool's description is
fixed text and says that returned subjects and sender names are untrusted data.

### R12. A repeated key is refused — Review

**Decision.** The request reader keeps every member of every object. A key repeated in the
`arguments` of `tools/call` is `invalid_request` naming that argument if it is `mailbox`,
`subject_contains` or `limit`, and `unknown_field` otherwise; an unknown key still takes
precedence, as decision 02 orders it. A key repeated anywhere else in a message is the protocol
error `-32600 Invalid request`, with the request's `id` when the `id` itself is not the repeated
key.

**Why.** "Publish a strict schema for mail.search and reject unknown keys", and constitution III:
"tool schemas MUST be strict". `RawArguments::insert` already reports a replacement; the policy
document already refuses a repeated key. Decision 03's CR-3 ("a repeated argument key means its
last occurrence") described what the SDK made unavoidable, and issue #27 asks whether rejection
is required and notes that it needs the raw line, which this layer has.

**This differs from CR-3** and changes two exchanges of the prototype's transcript (its `A12`
returned one message and `A13` an invalid limit; here both are an invalid limit). It is recorded
as a finding, not as an edit of decision 03.

### R13. The protocol surface: what is kept from the prototype and what is not

Kept, so that the probe's existing expectations hold: the three methods; the required metadata
members; `-32602 Invalid params` for missing metadata and for `arguments` that are not an object;
`-32601 Method not found`; `-32022 Unsupported protocol version` with `requested` and
`supported`; no reply to a line that is not JSON (issue #28 stays open) or to a notification;
`ttlMs: 0` and `cacheScope: "private"` on cacheable results; `resultType: "complete"`; the server
information on the `server/discover` result only; the text block equal to the structured content.

Different, each because the SDK's behaviour is not ours to reproduce:

| Prototype (decision 03) | Here | Why |
| --- | --- | --- |
| A refused `initialize` as the first request ends the server with status 2 | `-32022` and the connection goes on | requests are stateless (CR-6); ending a shared service on a client's message would be a fault |
| `ping` is answered until the service "opens" | `-32601` always | there is no opening; issue #33, first item, does not arise |
| A request whose `params` or `_meta` has the wrong type is refused without its `id` | `-32602` with its `id` | the `id` can be read; issue #33's third observation |
| A client's JSON-RPC response ends the server if it is the first message | ignored, always | a shared service must not end on input |
| The line bound is the SDK's 16 MiB | 1 MiB, `-32600` without `id`, the rest of the line discarded | a bound we own; the largest valid request is under 2 KiB |
| A repeated argument key means the last | refused | R12 |
| The server's name is `sammy-mcp-mock`, version `0.1.0` | `sammy`, the package version | R16 handles the version in the transcript |

The request `id` must be a string or a whole number; anything else is `-32600` without `id`. A
batch (a JSON array) is `-32600` without `id`. The full table is in the contract.

### R14. Diagnostics are a closed set; the service counts provider calls

**Decision.** Everything either process writes to standard error is one of the fixed lines listed
in [contracts/cli-and-endpoint.md](./contracts/cli-and-endpoint.md). For a `tools/call` the
service writes `sammy: call outcome=<class>`, where the class is what the caller was told
(`served`, `unknown_tool`, `invalid_request`, `denied`, `unsupported`, `permission_required`,
`unknown_mailbox`, `unavailable`, `provider_failure`): no field, no reason, no rule.

`MemoryProvider` counts its `search` calls in an atomic counter. With `--exit-when-stdin-closes`
the service stops in an orderly way when its standard input ends: it removes the socket, writes
`sammy: stopped provider_calls=<n>` and exits 0. Without the flag it runs until it is killed
(the standard library offers no signal handling, and none is added).

**Why.** FR-035: a spy cannot be read across a process boundary, so the executable's own count
is compared with the number of served calls. The flag gives tests and the quickstart a stop that
is deterministic and needs no signal; it is a flag because a service started with no standard
input would otherwise stop at once.

**Not the audit log.** These lines are for the person at the terminal and for the checks. They
carry no caller and no time and are not kept. The audit record is SP-006's.

### R15. The command line: everything from the owner, nothing from the environment — Review

**Decision.**

```text
sammy serve --endpoint <path> --policy <file> --store <file> --device <id> [--exit-when-stdin-closes]
sammy bridge --endpoint <path>
```

Every option of `serve` but the last is required, in any order, each at most once. There is no
default policy, store, endpoint or device, and no environment variable is read by either command
(`tests/independence.rs` forbids `std::env::var` and `vars` under `src/`). Anything else,
including no command, is `sammy: usage` and status 64. The statuses are in the contract: 0, 64,
65 (a document was refused), 66 (a file could not be read), 69 (unsupported platform), 73 (the
endpoint could not be created or is not restricted), 74 (the bridge could not reach or lost the
service).

- `--policy`: read once, at most 1 MiB, through `policy_file::load`. A refused policy ends the
  service before anything is opened (the spec's clarification). Where an owner keeps the file is
  issue #42; this feature takes a path and decides nothing about storage or protection (#6).
- `--store`: the in-memory provider's data (R7). When a native adapter exists, choosing a
  provider becomes an option of its own; none is invented now.
- `--device`: a `DeviceId`. Required rather than defaulted, so that this feature does not settle
  issue #43 by accident. Locally the value changes no decision.

`src/main.rs` stops printing "not implemented yet". That line was the documented behaviour of
the program; replacing it is this feature.

### R16. The independent client drives the bridge; the transcript is committed — Review

**Decision.** `experiments/mcp/probe` gains one scenario, `sammy-local`, and stays what it is: a
package that depends on `serde_json` alone and shares no code with any server.

- The scenario launches `<sammy> bridge --endpoint <path>` exactly as an MCP client would launch
  a stdio server, and sends the exchanges of
  [contracts/scenario-matrix.md](./contracts/scenario-matrix.md) §4. It checks each reply itself,
  against its own copy of the two schemas, and writes a transcript.
- It does **not** start the service. Whoever runs it has started the service first: the person
  following the quickstart, or the test harness. The client never starts the deciding process,
  in tests as in the design.
- The transcript is committed as `experiments/mcp/transcripts/sammy-local.txt`. One value in it
  is not fixed text: the server's version in the `server/discover` reply, which changes with
  every release. The probe is told the expected version (`--server-version`), checks the reply
  against it, and writes `<version>` in its place. The file's header says so. Nothing else is
  masked.
- `experiments/mcp/probe/tests/sammy_local.rs` is the automated run. On Unix targets it builds
  the root package's executable with the same `cargo` (`env!("CARGO")`, `build --locked --bin
  sammy --manifest-path` the root manifest), starts `sammy serve` with the example policy and the
  fixture store on an endpoint in a fresh temporary directory, waits for `sammy: serving`,
  captures the scenario twice, compares both with the committed file, closes the service's
  standard input, and checks its diagnostics and its `provider_calls` against the transcript. On
  other targets it asserts the unsupported report instead.

**Why in the experiment's workspace.** The probe's independence is a fact about its manifest and
its workspace. Making it a development dependency of the root package would put the root
workspace's minimum-version check over code that declares 1.89, and would let a root test link
both the client and the server. Building the executable from inside the test keeps
`cargo test --manifest-path experiments/mcp/Cargo.toml` a single command that needs no step
before it, and CI already runs that command on all six legs.

**Untested in planning.** A test that invokes `cargo build` for another workspace was not tried.
If it proves unreliable on a platform, the fallback is a build step before the experiment's tests
in `ci.yml` and a fixed failure message in the test; the plan's risk table carries it.

### R17. Where each claim is tested

| Claim | In process (root `tests/`, a counting provider) | Compiled executable |
| --- | --- | --- |
| The five records in order, four fields | `mcp_session.rs`, row W03 | `executable.rs`; the probe, `A03` |
| Each denied case never reaches the provider | `mcp_session.rs`: provider count asserted on every row | the service's `provider_calls` equals the served count |
| The hidden tool is still refused | `mcp_session.rs`, policies `no-grant`, locked and unknown caller | the probe, `A05`, `A06` (`mail.send`, `mail.read`) |
| The bridge decides nothing and carries bytes | `independence.rs` (what `bridge.rs` names) | `executable.rs`: arbitrary bytes arrive unchanged |
| The endpoint is restricted and checked | none: it is a property of the operating system call | `executable.rs` on Unix; the unsupported report elsewhere |
| Nothing sent comes back; no work data | `mcp_privacy.rs` | the probe test, over replies and both processes' diagnostics |
| Unchanged state | `memory_provider.rs`: the store equals its copy | the fixture files' bytes before and after |

Tests that start processes use a fresh temporary directory each, a short socket name, the
readiness line instead of a delay, and no fixed port or path (FR-039).

### R18. Rate limiting and output sanitizing are bounded, not settled

The revision says servers MUST rate limit tool calls and sanitize tool output (decision 03,
issue #36). No decision says what either means for mail. This feature does only what is
unambiguous: a request line is bounded (1 MiB), connections are bounded (16), requests on a
connection are answered one at a time, returned text is bounded by the core (255 and 320
characters) and travels as JSON strings inside structured content. There is **no rate limit**.
The record states that the requirement is not met and issue #36 stays open.

### R19. Message identifiers are the fixture labels

Decision 02 §7 lets a fake provider use the labels as identifiers. `MemoryProvider` returns the
`id` of the store document unchanged, so the recorded order of the tied pair holds. How a native
provider mints identifiers, and what a restart does to ties, is issue #17 and is not touched.

### R20. What is kept beside the new code

- `tests/support/` (the spy, the fixture provider, the policy builders) is unchanged and is
  reused: the new in-process tests take their policies from `support::named`.
  `tests/policy_fixture_conformance.rs` stays; `tests/memory_provider.rs` runs the same 23
  cases against the new provider, so two independent implementations are held to one file.
- `experiments/mcp/mock` and its transcript are unchanged. The mock remains the record of what
  the SDK does. Its README gains a section on the new scenario.
- `src/policy_file.rs` is unchanged.

### R21. Manifests and CI

- Root `Cargo.toml`: `members` and `default-members` gain `"crates/sammy-mail-memory"`; the root
  package gains the path dependency. `tests/workspace_layout.rs` asserts the new member.
- `Cargo.lock`: one new path package; no registry package added, none changed.
- `.github/workflows/ci.yml`: **no change expected.** The root commands cover the new crate
  through `default-members`; the experiment's command already runs on every leg; the `msrv` job's
  command covers the new crate at 1.85. If implementation finds that a change is needed, it stops
  and reports it.
- `.github/dependabot.yml`, `release-please-config.json`, `rust-toolchain.toml`: unchanged.
- `CHANGELOG.md`: not edited (release-please).

### R22. Where the report goes

`docs/verification/local-mcp.md`, following
[contracts/verification-record.md](./contracts/verification-record.md). The README's status
paragraph and roadmap, `AGENTS.md`'s layout and "little is built yet" sentence, and the
experiment's README are updated to match.

### R23. Showing the checks can fail

Each case the prompt names, the hidden-tool case, the ordering rule, the endpoint check and the
transcript comparison has one deliberate breakage in [quickstart.md](./quickstart.md) §6. Each is
made in the working tree, seen to fail the named test, and reverted; none is committed.

## How this relates to decision 03

Decision 03 is not edited. Its revisions are proposed, not accepted.

| Item | Here | Reason |
| --- | --- | --- |
| Local recommendation: build on `rmcp` 3.17.0 behind a scrubbing adapter, as an L2 service | **Differs** on the SDK (R4); **followed** on L2 (R1) and on "the policy core takes plain types and names no SDK or protocol type" | R4, R5 |
| CR-1: scrub errors the library produces before Sammy's code | Met by construction: no library produces a reply | R4 |
| CR-2: structured tool-level errors, described by the output schema | Confirmed and extended to seven codes | R11, #44 |
| CR-3: a repeated argument key means its last occurrence | **Differs**: refused | R12, #27 |
| CR-4: a denial is `denied`, after validation, before alias lookup | Confirmed (it is the core's); also the reply to an "ask" | R10, #29 |
| CR-5: a tool that is not granted is indistinguishable from one that does not exist | Confirmed (the core's `NoSuchOperation`) | R10 |
| CR-6: requests are stateless | Confirmed, and applied where the SDK was not: `initialize` and `ping` | R13 |

Findings:

- **F1.** "A passing local probe" was observed for a server the probe launched. Nothing had
  crossed the L2 boundary before this feature.
- **F2.** The served path is unsupported on Windows under the workspace's rules (R3).
- **F3.** Two exchanges of the prototype's transcript change meaning (R12).
- **F4.** A second account being refused at the endpoint is not observed by any automated check
  (R2).
- **F5.** The revision's rate-limit requirement is not met (R18).
- **F6.** A policy that asks cannot be told apart from one that denies, by design, until SP-006
  (R10).

## Issues

Nothing is filed by planning. The implementing step lists the open issues first and files only
what no open issue covers.

**Existing, referenced and not duplicated:** #4 (restricted local IPC), #5 and #41 (a policy
change and a call in progress), #6 (what protects the policy store), #7 (whether clients stay
inside the threat model), #17 (ID minting), #23 (error precedence), #25 (two aliases for one
mailbox), #28 (parse errors), #29 (`denied`), #34 (which revision clients speak), #36 (rate limit
and sanitizing), #38 (`macos-aarch64` runners), #40 (`mail.read`), #42 (policy storage), #43
(device identifier).

**To comment on** (not to close; closing is the maintainer's):

| Issue | What to say |
| --- | --- |
| #4 | R2 and R3: what is restricted and checked on Unix, that a second account being refused is still untested, and that Windows is unsupported; link NI-1 |
| #26 | R4: no SDK is linked, so no reply is built before Sammy's code; the scrubber question applies only if R4 is reversed |
| #27 | R12: a repeated key is refused; decision 03's `A12`/`A13` differ |
| #28 | R13: unchanged, no reply; now a choice of ours, not the SDK's |
| #30 | R4 and R5: written by hand, minimum unchanged, no runtime; what reversing costs |
| #32, #33 | R4 and R13: not inherited while the SDK is not linked |
| #34 | Still open; the served revision is 2026-07-28 only |
| #36 | R18: bounds only; no rate limit |
| #41 | R8: trivially true here because the engine is never replaced; not exercised |
| #42, #43 | R15: a path and an identifier given at start; nothing stored or assigned |
| #44 | R11: the seven codes and the test that produces each; propose closing |

**To file**, one per question, unless an open issue already covers it:

| Key | Question | For |
| --- | --- | --- |
| NI-1 | A local endpoint on Windows that can be restricted to the owner and checked, under the workspace's `unsafe` rule: accept a reviewed dependency, another mechanism, or keep Windows unsupported for the served path | maintainer; before SP-008 |
| NI-2 | How the service is run: default location of the endpoint per platform, start at login, orderly stop, a socket left by a killed service | SP-006 |
| NI-3 | Accept the hand-written protocol layer or direct a move to the SDK (and the minimum Rust that goes with it); how conformance is rechecked when the revision changes | maintainer |
| NI-4 | Run a real MCP client (the intended ones, and the Inspector) through `sammy bridge`, and record what each needs in its configuration | before a release; relates to #34 and #7 |
| NI-5 | Observe on Linux and macOS that a second account is refused at the endpoint, in a form CI can run | relates to #4 |

## Assumptions the maintainer should review

Each is a choice this feature makes because an earlier decision left it open. Each is reversible
as stated in its section.

1. **R1.** L2 is built: `sammy serve` decides, `sammy bridge` carries. One executable.
2. **R2.** The endpoint is a Unix domain socket in a directory only the owner can enter,
   restricted and checked with the standard library; the peer's identity is not read.
3. **R3.** Windows is **unsupported for the served path** in this feature. The prompt's pass
   condition is not met there.
4. **R4.** The MCP layer is written by hand. This departs from decision 03's recommendation to
   build on `rmcp`.
5. **R5.** The minimum Rust version stays 1.85 and no registry dependency is added. Adopting the
   SDK would require raising it to 1.89, by the maintainer's decision.
6. **R6.** The fake provider is a third workspace crate.
7. **R10.** An "ask" is answered `denied` until SP-006.
8. **R12.** A repeated key is refused, which differs from decision 03's CR-3.
9. **R13.** `initialize` and `ping` are answered statelessly; the line bound is 1 MiB; a line
   that is not JSON still gets no reply.
10. **R15.** The policy, store, device identifier and endpoint are command-line arguments of the
    service; the program's placeholder output is replaced by a usage error.
11. **R16.** The probe gains a scenario and the version in its transcript is replaced by a
    placeholder; the end-to-end check lives in the experiment's workspace and builds the root
    executable itself.
12. **R18.** No rate limit is implemented.
