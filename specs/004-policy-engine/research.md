# Research: Build the Rust Policy Engine

**Feature**: `specs/004-policy-engine` | **Date**: 2026-12-24 | **Spec**: [spec.md](./spec.md)

This file records what was read while planning, what was run in a throwaway directory outside the
repository and what it showed, the design decisions that follow with their reasons and rejected
alternatives, how the design relates to decision 03's proposed contract revisions, and the issues
to file. **Nothing here is a pass.** The observations were made once, on one Linux host, with
throwaway code that is not in the repository. Implementation repeats every one that matters with
the committed code before any of it is reported as a result.

## How to read the labels

| Label | Meaning |
| --- | --- |
| **observed in planning** | Seen in the output of a command run on 2026-12-24 on the planning host (Linux x86_64, rustc and cargo 1.97.0; cargo 1.85.1 where stated), against throwaway code in `/tmp/claude-0/s/018088596268/scratchpad/sp004/ws`. The command is given. Evidence for the plan, not a result of the feature. |
| **documented** | A file of this repository says it. The file is named. |
| **inferred** | Reasoned from documented or observed facts. |
| **untested** | Neither documented in what was read nor observed. |

## What was read

`AGENTS.md`, `README.md`, `CONTRIBUTING.md`, `CHANGELOG.md`, `.specify/memory/constitution.md`
(v1.0.0), `.claude/speckit-next.json`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`,
`.gitignore`, `src/main.rs`, `.github/workflows/ci.yml`, `.github/dependabot.yml`,
`docs/decisions/01-trust.md`, `02-mail.md` and `03-mcp.md` in full, `fixtures/mail/README.md`,
`store.json` and `cases.json`, `tests/mail_contract.rs` (structure and the validation and
evaluation functions), `experiments/mcp/README.md`, its workspace manifest and
`mock/src/{grant,mail,server}.rs`, `specs/prompts/README.md`, `SP-004`, `SP-005` and `SP-006`,
the spec, plan and tasks of `specs/003-mcp-interoperability/`, and the titles of the open issues
(#3 to #38).

## Prerequisites

| Prerequisite of the prompt | Status (documented) | Used here for | Gap |
| --- | --- | --- | --- |
| "A viable local design from 01" | Decision 01: overall `pass`, design-level and untested, for the owner-managed service (L2) under threat model TM-L. PR #11 open; acceptance pending | One shared local profile; identity from the connection only; claimed names select nothing; deny on unknown caller, unknown operation, invalid policy; explicit deny wins; the decision takes (profile, operation, typed arguments, policy) | Not accepted; nothing observed. The engine does not depend on the IPC that is untested (#4) |
| "The fixture contract from 02" | Decision 02: `pass` as a synthetic contract, observed on five of six CI platforms; `macos-aarch64` not observed. PR #22 open | The three arguments, their validation and its order; the result's four fields; the closed provider errors; the illustrative `MailProvider` shape; `fixtures/mail/` | `macos-aarch64` not observed (#38). Storage of bindings and grants, and the reporting of a denial, were left to this feature |
| "A passing local probe from 03" | Decision 03: local interoperability `pass`, observed on five of six CI platforms; `macos-aarch64` not observed. PR #37 open. Contract revisions CR-1 to CR-6 are proposed, not accepted | The order of checks of the stand-in; the provisional `denied`; "a hidden tool is refused like a nonexistent one"; "the policy core takes plain types and names no SDK or protocol type" | `macos-aarch64` not observed (#38). `denied` provisional (#29); error precedence open (#23); repeated keys open (#27) |

No prerequisite fails. The gaps are recorded in the verification record; nothing in this feature
depends on the unobserved platform or on the untested IPC.

**What must not be depended on.** `experiments/mcp/` is read for its order of checks and its
vocabulary only. The engine shares no code with it, and the stand-in `Grant` is not a model for
the policy (its own module documentation says so).

## Observations made in planning

All in the scratch directory named above; none is a result.

| ID | Command or check | Observed |
| --- | --- | --- |
| O1 | A root manifest that is both `[workspace]` (`members = [".", "crates/sammy-core"]`, `default-members` the same, `exclude = ["experiments/mcp"]`) and `[package]`; `cargo test --all-features --locked` at the root | Ran the root package's tests, the member's unit and integration tests and the member's doc-tests. `cargo metadata` listed both packages as default members |
| O2 | The same with the `default-members` line removed | Ran the root package's test target only. The member's tests did not run |
| O3 | `cargo build --manifest-path experiments/mcp/Cargo.toml` with a nested directory holding its own `[workspace]` | Built as its own workspace; unaffected |
| O4 | `cargo fmt --all -- --check`; `RUSTFLAGS="-D warnings" cargo clippy --all-targets --all-features --locked -- -D warnings`; `cargo build --release --locked` at the root | `fmt` reported both packages' files; clippy and the release build covered both packages and passed |
| O5 | `cargo test --all-features --locked --test mail_contract` in the workspace | Selected the root package's test target; no error from the member lacking it |
| O6 | `cargo tree -p sammy-core -e normal`; `cargo tree -p sammy -e normal` | The core: itself only. The root: `sammy-core`, `serde` 1.0.230 (with `serde_core` 1.0.230), `serde_json` 1.0.157, `itoa` 1.0.19, `memchr` 2.8.4, `zmij` 1.0.23. No proc-macro package |
| O7 | `cargo metadata` for those six | Declared `rust-version`: 1.71, 1.71, 1.71, 1.68, 1.61, 1.71. Licences: MIT OR Apache-2.0 (four), Unlicense OR MIT (`memchr`), MIT (`zmij`). All six are already in the repository's `Cargo.lock` |
| O8 | Doc-tests marked `compile_fail` on a type in the member crate, edition 2024, `cargo test --all-features --locked` | Ran and passed, beside an ordinary doc-test of the permitted twin |
| O9 | A `compile_fail,E0599` block whose real error is E0451 | **Passed.** On the stable toolchain the error code is not checked: a `compile_fail` block passes for any compile error |
| O10 | The same forbidden programs built as ordinary examples, one construct each | Struct literal of the sealed type: E0451 (private fields). `Default::default()`: E0277. `From::from(&request)`: E0277. `.clone()`: E0599. Storing the authority in a `'static` slot from inside `search`: E0521 (borrowed data escapes). Passing a bare request to `search`: E0308 |
| O11 | A file with a type error and a privacy error together | Only the type errors were reported; the privacy errors appeared once the type errors were removed. So a block with two constructs can pass for the wrong one |
| O12 | An engine with a process-wide counter for its identity and a generation number; a permit from engine A given to engine B; a permit used after `install` | Both refused; a counting provider saw zero calls; a current permit was served once; `&dyn MailProvider` accepted through a `?Sized` bound |
| O13 | `cargo +1.85 test --all-features --locked` on the sketch (cargo 1.85.1) | All tests and doc-tests passed. Clippy for 1.85 was not installed and was not run |
| O14 | `[workspace.lints.rust] missing_debug_implementations = "warn"` with `RUSTFLAGS=-D warnings` | The sketch needed an explicit `Debug` on every public type; passed once each had one |
| O15 | A hand-written `serde::de::Visitor` building a tree that keeps object members as a list, with `serde` (no `derive` feature) and `serde_json::from_str` | A key repeated at the top level and inside an array element was visible twice; `1.0`, `-1` and `18446744073709551616` arrived as non-unsigned numbers; text after the value, a byte-order mark and 200 nested arrays were errors; errors expose line and column |

## Decisions

Each has the decision, the reason and what was rejected. **Review** marks the ones a maintainer
should look at before the implementation is accepted.

### R1. Crate layout: a workspace with one library crate for the core — Review

**Decision.** The root manifest becomes a workspace whose members are the existing package
(`sammy`, at the root) and one new library crate, `crates/sammy-core`. `default-members` lists
both. `experiments/mcp` is excluded and stays a workspace of its own. Package metadata and lints
move to `[workspace.package]` and `[workspace.lints]` and are inherited.

**Reason.** Constitution IV says the core must not depend on an MCP or OS library, and the prompt
says "separate from MCP and OS libraries". Only a crate boundary makes that a fact the compiler
enforces: a crate can use only what its own manifest names, and the manifest can be asserted by a
test. Modules inside one package (`src/lib.rs`) cannot do this, because every module of a package
sees every dependency of the package, and SP-005 will add `rmcp` and `tokio` to that package.
The prompt's "if the repository is empty, create a minimal Cargo workspace" does not apply
literally (the repository has one package), so the conversion is kept to the one crate the
boundary needs.

`default-members` is what keeps the documented commands true. Without it, the commands in
`AGENTS.md`, `README.md`, `.claude/speckit-next.json` and `ci.yml` would silently stop at the root
package (O2); with it they cover both packages unchanged (O1, O4). **No workflow command changes.**
A test guards the one way this can rot: a third member added without being a default member.

**Name.** `sammy-core`, not `sammy-policy`: the crate also holds the provider interface and the
mail types that adapters depend on, and the README and constitution call it "the core".

**Consumers.** SP-005's server and SP-007/008's adapters depend on `sammy-core`; it depends on
none of them, which is the direction constitution IV requires. SP-006's approval step is added
inside the core, where the sealed constructors are (R17).

**Rejected.** (b) `src/lib.rs` with modules: no compile-time boundary. A separate workspace like
`experiments/mcp`: the core is the product, and a second lock file and second set of CI steps
would be a cost with no benefit. Two crates (`sammy-policy` and a provider-interface crate): the
sealed request type and the trait that accepts it must be in one crate for the seal to hold.

**Later.** A release tool with a Rust release type will need to know the workspace has two
packages whose versions move together. No release tooling exists in the repository today
(documented: `.github/workflows/` holds `ci.yml`, `codeql.yml`, `dependency-review.yml`,
`pr-title.yml`), so nothing is configured now; both packages inherit one version from
`[workspace.package]` so that one number is bumped.

### R2. The core depends on nothing but the standard library

**Decision.** `crates/sammy-core/Cargo.toml` has an empty `[dependencies]` and no development or
build dependency either. The tests that need to read JSON (the policy document, `fixtures/mail/`)
live in the root package, which is an outside consumer of the core's public interface.

**Reason.** The engine's inputs and outputs are plain values; nothing it does needs a library.
An empty list is the strongest form of FR-006 and the easiest to assert. It also makes "no
`Deserialize` back door into an authorized request" true without a test of serde behaviour: there
is no serialization trait in the crate to implement.

**Rejected.** Putting the policy document parser in the core (R14): it would give the trust core
a JSON parser and five further packages for a job that is not deciding.

### R3. The seal: three values only the engine can make — Review

**Decision.** Three types are defined in the engine's own module with private fields and no
public constructor, and derive nothing that could mint or copy them (no `Clone`, `Copy`,
`Default`, `From`, `PartialEq`):

- `Permit`: what an allow decision yields. Owns the validated request, the rule, the revision and
  the identity and generation of the engine that issued it.
- `PendingApproval`: what an ask decision yields. Owns the same, plus the caller and claimed
  metadata an approval step will display.
- `Authorized<'call, R>`: the only argument `MailProvider::search` accepts. It holds *references*
  to the request and the grant, so it cannot outlive the dispatch that created it.

`Engine::execute(permit, provider)` is the only function that constructs an `Authorized`, and it
does so after rechecking the permit against the engine's current state (R15). Host code never
holds an `Authorized`; it holds a `Permit`, which it can only give back to the engine. Rust's
privacy is by module, so even other modules of the core cannot build these values.

**What this gives.** (1) A provider cannot be called with anything the engine did not allow: the
argument cannot be written down. (2) The recheck before dispatch cannot be skipped, because the
value the provider needs does not exist until the recheck has passed. (3) `execute` takes the
permit by value and the permit cannot be copied, so one allow is dispatched at most once. (4) A
provider that tries to keep the authority for later does not compile (O10, E0521).

**What it does not give.** Whoever constructs an `Engine` chooses its policy. Code in the same
process that builds its own engine with its own policy can authorize whatever that policy allows;
that is the host's composition, part of the trusted program, and is the same limit decision 01
states for a same-user process. A permit is bound to the engine that issued it (O12), so an engine
with a permissive policy cannot be used to mint permits for another.

**Rejected.** Handing `Authorized` to the host and letting it call the provider: the host could
then call late, after the policy changed. A sealed trait or a token parameter: more machinery for
the same guarantee. A runtime flag on the request ("authorized: true"): exactly the public
dispatch path the prompt forbids.

### R4. Evidence that outside code cannot build one: paired doc-tests — Review

**Decision.** Each forbidden program is a `compile_fail` documentation test on the type it
concerns, and each is paired with an ordinary documentation test that is the same program without
the one forbidden construct ("the twin"). The forbidden list is fixed in
[contracts/core-api.md](./contracts/core-api.md) §7 (CF-1 to CF-16). Each block is annotated with
the expected error code, and the verification record states the code actually observed for each,
found by building the block once as an ordinary program outside the repository.

**Reason.** Documentation tests need no dependency, run under the existing `cargo test` on all six
platforms (O8, O13), and sit beside the type they describe. Their weakness is O9: on stable a
`compile_fail` block passes for any error, including a typo. The twin removes most of that risk
(the surrounding program is shown to compile, so the failure is the forbidden line), one construct
per block removes the masking seen in O11, and the recorded error code closes the rest by a
one-off observation.

**Rejected.** `trybuild`: it compares the compiler's error text with a committed file, and the
repository's toolchain is the moving `stable` channel on six platforms, so the committed text
would break on compiler releases; it also adds a development dependency tree. A visibility
argument alone: the constitution asks for an automated test of every access-control requirement.

**Residual risk.** A compiler change could make a forbidden block fail for a new reason while the
intended one is lost. The twin limits this; the annotated code is checked on a nightly toolchain,
which CI does not run. Recorded as a limit in the verification record.

### R5. Order of checks — Review

**Decision.** FR-022's order: (1) caller verified, (2) policy in force, (3) operation known,
(4) operation granted at all, (5) arguments valid, (6) rules resolved over the validated
arguments, (7) provider support, (8) OS permission; then allow or ask; and (9) at dispatch, the
policy is still the one in force.

**What each position reveals.**

| Step | Looks at | A caller learns from a refusal here | Why it is placed here |
| --- | --- | --- | --- |
| 1 | The connection's verdict | Nothing: "no such operation" | A caller that is not verified is not served; nothing about it is worth evaluating |
| 2 | Whether a valid policy exists | Nothing: "no such operation" | With no policy nothing is granted |
| 3 | The operation name | Nothing: "no such operation" | Deny unknown operations |
| 4 | The policy's rules for that operation, not the arguments | Nothing: "no such operation", the same for every argument | Decision 03, CR-5: an ungranted tool is indistinguishable from a nonexistent one, and is refused before its arguments are read |
| 5 | The arguments against the public contract | Which one field is malformed. The contract is public, and only a profile that is shown the operation gets this far | Decision 02: an invalid request never reaches a provider; decision 03: validation precedes the mailbox check |
| 6 | The validated arguments against the rules | `denied`, with no reason | Rules need typed arguments. Decision 03, CR-4: after validation, before any alias is resolved |
| 7, 8 | The device's state | `unsupported` or `permission_required` | Last, so that only a call the owner already covers learns the device's state, and so that a call outside the policy is always `denied` and never "fix the permission and try again" |
| 9 | Engine identity and generation | `denied` | Constitution I: rechecked immediately before execution |

The README lists four checks (adapter support, OS permission, policy, approval) and calls them
separate; it does not order them. All four must pass here; the order is chosen for what a refusal
reveals. Support comes before OS permission because a platform with no adapter has no permission
state worth reporting.

**Against decision 03's stand-in.** Its order is: tool granted, arguments valid, mailbox within
the grant, provider. Steps 4, 5 and 6 here are the same three in the same order. Steps 1 to 3 and
7 to 9 are additions the stand-in had no need of. There is no reordering. The one difference in
outcome is F2 below.

**Rejected.** Device checks first (the README's listing order): a caller with a narrow grant could
probe the device's permission state with out-of-scope calls, and the answer to an out-of-policy
call would change with device state. Rule matching before validation: rules would have to match
on unvalidated text.

### R6. Precedence: deny, then ask, then allow — Review

**Decision.** Among matching rules the most restrictive effect wins, independent of written
order. The decision names the first rule, in document order, that has the winning effect.

**Reason.** Deny over allow is constitutional. Ask over allow: both permit, and ask is the one
that keeps the owner in the loop; if a broad allow could override a narrower ask, adding a
convenience rule would silently remove an approval the owner had asked for. Order independence
means a policy cannot be made more permissive by reordering it. Overlapping rules with different
effects are a valid policy (the precedence rule exists for them); what is invalid is two rules
with one identifier.

**Rejected.** First match wins: order-dependent, and the usual source of "the deny I added at the
bottom did nothing". Most specific wins: needs a specificity order across scopes that does not
exist yet.

### R7. Reason codes and what a caller is told; `denied` confirmed — Review

**Decision.** Twelve internal reason codes (FR-025) and five disclosure classes (FR-026), mapped in
[contracts/decision-matrix.md](./contracts/decision-matrix.md) §3. `denied` is confirmed as
decision 03 proposed it (CR-4): one code, no reason, no mailbox name, no messages. A stale permit
is also `denied`.

**Reason.** The audit record of SP-006 needs to say why; the caller must not be told. Keeping the
two as separate enumerations with one mapping function means an adapter cannot leak a reason by
formatting the wrong value. The invariant "not shown ⇔ refused as no such operation" (FR-027)
gives SP-005 one rule for both `tools/list` and `tools/call`.

**Error precedence** (issue #23) follows from R5: no such operation, then `invalid_request`, then
`denied`, then `unsupported`, then `permission_required`, then the provider's own errors
(`unknown_mailbox`, `unavailable`, `provider_failure`).

### R8. Identity: a verified caller, an unknown caller, and claims that are neither — Review

**Decision.** `Caller` is `Verified(VerifiedCaller)` or `Unknown`. `VerifiedCaller` is opaque;
its one constructor today is `local_endpoint()`, to be called only by the code that accepted a
connection on the owner-restricted endpoint (SP-005). It maps to `Profile::Local`. A remote
identity is added later as another constructor (for example `paired_gateway(..)`) mapping to
another profile, without changing `Caller`, `Call` or `Engine`. `ClaimedMetadata` (client name and
version) is a separate type with no conversion to either; it travels in the call so that a
pending approval can show it "for information" (decision 01, L2 table), and the decision
functions never read it.

**Reason.** Decision 01: local callers cannot be told apart, so one shared profile; names are
unverified. An unverified identity can therefore only ever get the shared profile (if the
connection is verified) or a denial (if it is not). The public constructor is not a loophole: the
core cannot verify a connection (it has no OS library), so it must trust the code that did, and
the type's job is to keep that fact separate from anything the caller wrote.

**Rejected.** Leaving claimed metadata out of the core entirely: then "client metadata grants
nothing" could only be shown by the absence of a parameter, and SP-006 would have to thread the
name around the engine. A tool description has no representation in the core at all; it is
server-authored text of SP-005.

### R9. Device — Review

**Decision.** `DeviceId` is a validated identifier (the alias grammar, 1 to 64 characters) given
to the engine when it is built. Every decision's provenance carries it, and permits and pending
approvals are bound to the engine instance. The policy document does not name a device.

**Reason.** The prompt asks for the device as a distinct type; decision 01 says each device has
its own policy and decides alone; SP-006 will display the "source device" and bind a grant to it.
Locally the value changes no decision, so nothing more is built. How the identifier is assigned
and kept is NI-5.

### R10. OS permission and provider support are inputs, not queries

**Decision.** `HostState { os_permission: OsPermission, capabilities: ProviderCapabilities }` is
passed with each call. `OsPermission` is `Granted` or `Missing` (missing, refused or withdrawn).
`ProviderSupport` is `Supported` or `Unsupported`; `ProviderCapabilities` holds one per
implemented operation and answers `Unsupported` for any other. Neither type has a `Default`.

**Reason.** The engine then calls a provider for exactly one thing, an authorized search, so the
spy can assert a total of zero calls of any kind for a disallowed case. It also keeps the core
free of any notion of how a platform reports consent.

### R11. Operations: a closed set, two of them reserved

**Decision.** `Operation` is `MailSearch`, `MailRead`, `MailSend`, parsed from the exact strings
`mail.search`, `mail.read`, `mail.send`. `MailRead` and `MailSend` are *reserved*: a policy can
name them, they have no request contract and no provider method. A call to a reserved operation
is refused at check 4 as "operation not available" when a rule allows or asks for it, or as
"operation denied"/"not granted" otherwise; in every case the caller is told "no such operation".

**Consequence, stated plainly.** Under the example policy `mail.read` is "ask", and a call to it
does **not** produce a pending approval in this feature. A pending approval needs an exact,
validated request to bind to, and `mail.read` has no contract until SP-006. The ask path is
exercised with `mail.search` under a test policy. NI-2 tracks the contract.

### R12. Raw and validated arguments

**Decision.** `RawArguments` is the core's own type: at most one `RawValue` per key, where
`RawValue` is `Text(String)`, `Number(f64)` or `Other` (null, boolean, array, object). Inserting
an existing key replaces the value and reports that it did. `SearchRequest::from_raw` applies
decision 02's rules in its order and returns `InvalidRequest { field }` with the closed `Field`
set. `MailboxAlias`, `SubjectNeedle` and `Limit` are separate validated types with their own
`parse` functions, public because being valid is not being authorized.

**Reason.** The core cannot name a JSON library, and the transport adapter needs a target type
that can express "the wrong type" so that the core, not the adapter, applies the contract.
Numbers as `f64` are enough to judge "a whole number from 1 to 5 by value". One value per key
means validation, rule matching and the provider necessarily act on the same value; what a
repeated key on the wire means stays the adapter's rule (decision 03, CR-3; issue #27).

### R13. Policy model; alias bindings live in the policy — Review

**Decision.** `PolicyDraft` is unvalidated plain data (strings and lists). `Policy::new(draft)`
is the only way to obtain a `Policy` and applies every semantic rule of
[contracts/policy-document.md](./contracts/policy-document.md) §4. A policy has a revision, a
profile, bindings (alias, account, mailbox) and rules (identifier, operation, effect, optional
alias scope, optional note). A rule may name only declared aliases.

**Reason.** Validity is then a property of the type: wherever a policy comes from (a file today,
an owner interface later), the engine can only be given a valid one. Decision 02 left "how
bindings and grants are stored" to this feature; putting bindings beside the rules gives the owner
one document to review and lets a misspelt alias in a rule be caught when the policy is loaded
instead of silently matching nothing. The account and mailbox strings are opaque to the engine;
their native form is each adapter's to define (SP-007, SP-008).

**Not included, on purpose.** A rule cannot narrow the result fields or the limit below the
contract's. The result type carries exactly four fields and the engine enforces the authorized
limit (R16), so there is nothing to filter today. NI-1 tracks whether owners need narrowing.

### R14. The policy document: JSON, loaded outside the core — Review

**Decision.** The example owner policy is `fixtures/policy/example-owner-policy.json`, JSON with a
`schema` number (1), in the same conventions as `fixtures/mail/`. Reading the text into a
`PolicyDraft` is done by a module of the root package, `sammy::policy_file`, which takes a string
(it opens no file) and depends on `serde_json` and on `serde` without its `derive` feature. It
parses into a small tree that keeps every object member in order, and walks that tree itself,
rejecting a repeated key, an unknown field, a missing field and a wrong type at every depth, with
a closed error kind and a location made only of the format's own field names and indexes.

**Reasons.**

- *JSON.* Its parser is already locked in this repository, the fixtures use it, and a reviewer
  needs no new syntax. It has no comments, so each rule may carry a `note`.
- *Why not TOML.* Comments would be nicer for a hand-edited policy, but a TOML parser adds
  packages that are not in the lock file today, for a format a later owner interface will write
  mechanically anyway.
- *Why not Rust-only.* "Reject invalid policy" and "example owner policy" are deliverables; a
  policy that exists only as Rust code is not something an owner can review, and would leave the
  document's failure modes (repeated keys, unknown fields) for a later spec to discover.
- *Why outside the core.* R2. The semantic rules stay in the core (`Policy::new`); only syntax is
  outside.
- *Why no `derive`.* Derived deserialization reports errors as text that repeats what the document
  contains (an unknown field's name, an unexpected value). A policy path pointed at the wrong file
  would put that file's content into an error. The hand-walked tree gives closed kinds and
  positions instead (FR-018), and needs no proc-macro packages (O6).
- *Repeated keys.* `serde_json`'s own map keeps the last occurrence silently, which is the gap of
  issue #27 for arguments. The tree keeps both and the walk rejects the document (O15). Issue #27
  itself, which concerns tool arguments, is not decided here.

**Dependencies added (FR-008).** To the root package, as runtime dependencies: `serde` (no default
features, `std`) and `serde_json`. Both were already locked as development dependencies; six
packages enter the root's normal tree (O6), none with a declared toolchain above 1.71 (O7), all
MIT or Apache-2.0 compatible. The core gains none.

**Flagged.** The root package gains a library target (`src/lib.rs`) beside its placeholder binary.
SP-005 decides whether the service lives there.

### R15. Revisions, generations and losing the policy — Review

**Decision.** The engine is either *in force* (it holds a policy) or *locked* (it holds none, and
remembers the last policy it had). It keeps a private generation number that increases on every
change of state. A permit and a pending approval record the engine's identity and the generation
at which they were decided. `execute` refuses, with reason "policy changed" and no provider call,
unless both still match. Nothing is re-decided.

`Engine::replace(candidate)` is the one way to change policy and takes the *result* of loading, so
a failed load cannot be forgotten:

| Candidate | Engine becomes | Earlier permits and pendings |
| --- | --- | --- |
| Valid, revision higher than the current or last one | in force with it | void |
| Identical to the policy in force | unchanged | still valid |
| Identical to the last policy, while locked | in force with it | void (the lock already voided them) |
| Valid, revision the same or lower, different content | locked | void |
| Invalid (an error) | locked | void |

**Reason.** "A changed revision must invalidate what was decided under the old one." Binding to a
private generation, not to the revision number, means a policy whose author forgot to advance the
number still cannot leave old permits usable; rejecting it outright means it also cannot take
effect unnoticed. Locking on a bad replacement is "invalid policy is denied" applied to reloads
(decision 01, 12h: "including at a recheck"): keeping the old policy would leave a grant in force
that the owner may have just tried to remove.

**Limits (FR-037).** A result already returned is not recalled. `execute` borrows the engine for
the length of the provider call, so on one engine value a replacement cannot happen during a call;
how the engine is shared between concurrent calls, and the second recheck before a result is
released that decision 01's flows show, are SP-006's (NI-3; issue #5 for the remote case).

### R16. The provider interface is defined here, synchronous, with bounded results — Review

**Decision.** `MailProvider` has one method,
`fn search(&self, request: Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError>`.
The result types (`SearchResult`, `MessageSummary`, `Sender`, `MessageId`, `ReceivedAt`) and
`MailError` follow decision 02 §6. Their constructors apply the contract's bounds (identifier and
time syntax; subject and name cut to 255 characters, address to 320). After a provider returns,
the engine refuses to release a result longer than the authorized limit and reports
`provider_failure`.

**Reason.** Decision 02 assigned "the provider types" to SP-005, but the seal needs the trait and
its argument in the same crate as the engine, and the spy needs something to implement. So the
boundary is defined here and SP-005 implements it; it may refine the result types. Synchronous,
because the core may not name an async runtime, the native calls behind the adapters block, and a
synchronous trait can be called from any runtime SP-005 picks (issue #30). The trait has no
capability or status method: those are inputs (R10).

### R17. A pending approval that SP-006 can resume

**Decision.** `PendingApproval` exposes read-only what an approval step must show and bind: the
operation, the validated request, the caller, the claimed metadata, the device, the rule and the
revision. It has no public constructor, cannot be copied, and no function in this feature accepts
it except `Engine::is_current(&PendingApproval)`. SP-006 adds, inside the engine's module, the
function that takes a pending approval and an owner's approval and yields a permit.

**Reason.** Because the constructors are private to the engine's module, the resume step must be
written there, where it is reviewed with the seal, and cannot be bolted on from outside.

### R18. Redaction

**Decision.** No type that can hold caller-supplied or provider-supplied text derives `Debug`;
each implements it by hand and prints a fixed placeholder (and nothing derived from the text, not
even its length). Only `Denial`, `Reason`, `Disclosure`, `Field`, `Operation`, `Effect`, the
policy and file errors and the identifiers the owner wrote (`RuleId`, `DeviceId`,
`PolicyRevision`) implement `Display`. `missing_debug_implementations` is enabled as a workspace
lint so that every public type has a deliberate `Debug` (O14). `MailboxAlias` is redacted even
though its alphabet is harmless, because the same type carries what a caller sent.

**Test.** One test builds a value of every public type with the marker
`synthetic-marker-7f3a` (the marker of decision 03) in every text position and asserts it is in no
`{:?}`, `{:#?}` or `{}` rendering, nor in any error.

### R19. The decision matrix is a committed file the test regenerates

**Decision.** `docs/verification/policy-matrix.md` is generated from the engine's *observed*
answers to the rows of one table in the test, and the test compares the committed file with a
fresh rendering byte for byte (the method of decision 03's transcript). Each row is also compared
with its expected values in the table. On a mismatch the test prints the fresh rendering so that
it can be reviewed and committed. The rows are fixed in
[contracts/decision-matrix.md](./contracts/decision-matrix.md) §4.

### R20. Test doubles and the fixture contract

**Decision.** Two test doubles under the root package's `tests/support/`: a spy that counts calls
and returns an empty result, and a fixture provider that counts calls and answers from
`fixtures/mail/store.json` by decision 02's rules, taking its bindings from the engine
(`Engine::bindings`), which is the owner's configuration. Neither is shipped, and neither is the
in-memory provider of SP-005. All 23 recorded cases are sent through the engine under a test
policy that binds and allows both aliases.

**Changed in review.** The fixture provider takes the mailbox from `Authorized::binding`, not from
a copy of `Engine::bindings`: a copy goes stale when a policy binds the alias to another mailbox.

**Where the tests live.** The core's own tests (unit tests, documentation tests, independence,
redaction) need no dependency. The matrix, the revision scenarios, the policy document and the
fixture conformance are integration tests of the **root package**: they use the loader and
`serde_json`, and they reach the engine only through its public interface, which is the vantage
point the pass criterion ("through a public dispatch path") is about. `cargo test` at the root
runs both sets (O1).

**Expected difference (F2).** The two cases that expect `unknown_mailbox` for an alias nobody
declared (`alias-not-bound`, `alias-for-unbound-mailbox`) are policy denials under the engine and
reach no provider. `unknown_mailbox` is shown instead with a declared, allowed alias bound to a
mailbox the store does not have.

### R21. Manifests and CI

**Decision.** Root `Cargo.toml`: `[workspace]`, `[workspace.package]`, `[workspace.lints]`, the
path dependency, `serde` and `serde_json` moved from development to runtime. `Cargo.lock`
regenerated with the same versions for existing packages. `.github/workflows/ci.yml` and
`.github/dependabot.yml`: **no change** (the commands cover default members; Dependabot's `/`
entry covers a workspace). A test at the root asserts that `members` and `default-members` are
the same list and that `experiments/mcp` is excluded.

**Minimum toolchain.** The declared 1.85 is not exercised by CI, which runs `stable`; that
predates this feature (issue #30). The sketch passed its tests on cargo 1.85.1 (O13).
Implementation repeats that once locally where the toolchain can be installed and reports it as
observed once, not in CI.

**Changed in review.** `ci.yml` gained one Linux job, `msrv`, that runs `cargo +1.85 check` over
this workspace: the first implementation used syntax that stable accepts and 1.85 does not, and
no job would have shown it. It adds no action and no permission.

### R22. Where the report goes

**Decision.** `docs/verification/policy.md` (the directory `AGENTS.md` names for verification
evidence), with the sections of [contracts/verification-record.md](./contracts/verification-record.md).
`README.md`, `AGENTS.md` and `CHANGELOG.md` are updated to say the core exists.

### R23. Showing the checks can fail

**Decision.** For each of the eight named cases and for the seal, one deliberate breakage of the
engine is listed in [quickstart.md](./quickstart.md) §5. Each is made in the working tree, the
failing test is recorded, and the change is reverted; none is committed.

## How this relates to decision 03's proposed contract revisions

The revisions are proposed, not accepted. Nothing in decision 03 is edited.

| Revision | Relation | Detail |
| --- | --- | --- |
| CR-1: errors produced before Sammy's code runs must be scrubbed | Not the core's; supported | No core error or rendering carries a caller's value (R18), so an adapter adds no leak by formatting one |
| CR-2: tool-level errors are structured and the output schema describes them | Extended (F1) | The disclosure classes are the closed set the schema must list |
| CR-3: a repeated argument key means its last occurrence | Unchanged, not decided | The core receives one value per key (R12). Issue #27 stays open |
| CR-4: a denial is the tool-level code `denied`, after validation and before alias lookup | Confirmed | R5 step 6, R7. Also used for a stale permit. Proposed answer to issue #29: keep `denied` |
| CR-5: a tool that is not granted is indistinguishable from one that does not exist | Confirmed and extended | Also covers an unknown caller, no policy in force, an operation denied as a whole, and a reserved operation (R7, R11) |
| CR-6: requests are stateless | Consistent | A decision depends on the call, the policy and the host state only. A permit is bound to an engine generation, not to a connection |

**Findings** (differences or additions, for the verification record):

- **F1.** The mock's output schema lists three tool-level codes (`invalid_request`,
  `unknown_mailbox`, `denied`). The engine can also produce `unsupported` and
  `permission_required`, and decision 02's provider errors include `unavailable` and
  `provider_failure`. SP-005's schema must list all of them. NI-6.
- **F2.** Under the mock's grant `all`, an alias bound to nothing reached the provider and gave
  `unknown_mailbox`. No policy can allow an undeclared alias here, so the same request is `denied`
  and reaches no provider. This is consistent with CR-4 and changes two of the 23 recorded cases
  when they are run through the engine (R20). The fixture contract itself is unchanged: it
  describes a provider, and a provider given a declared but unresolvable alias still answers
  `unknown_mailbox`.
- **F3.** The stand-in had no caller, policy-state, support or permission checks. Their positions
  are R5's. No shared step is reordered.
- **F4.** Decision 01's flows recheck revocation twice, before the provider is called and before
  the result is released. This feature implements the first. The second has nothing to observe
  while the engine is used from one place (R15) and is SP-006's (NI-3).
- **F5.** The example policy's `mail.read: ask` cannot yet produce a pending approval (R11).

## Issues

**Existing, referenced and not duplicated:** #4 (local IPC), #5 (revocation and a call in
progress), #6 (what protects the policy store), #9 (per-caller tool lists), #17 (ID minting),
#18 (length bounds), #23 (error precedence), #26 (SDK echoes input), #27 (repeated argument key),
#29 (`denied`), #30 (toolchain and async runtime), #38 (`macos-aarch64`).

**To comment on** (not to close; closing is the maintainer's): #29 with R7 (confirmed as
proposed); #23 with R5 and R7 (the precedence the engine implements); #27 with R12 and R14 (the
core takes one value per key; the policy document rejects a repeated key); #30 with R16 and R21
(synchronous provider interface; the declared 1.85 observed once, not in CI).

**To file**, one per question:

| Key | Question | For |
| --- | --- | --- |
| NI-1 | Should an owner's rule be able to narrow what `mail.search` returns (fewer fields, a lower limit)? | a later spec |
| NI-2 | `mail.read` needs a request contract before the example policy's "ask" can produce a pending approval | SP-006 |
| NI-3 | Share the engine between concurrent calls, and recheck the policy before a result is released | SP-005, SP-006 |
| NI-4 | Accept or change the owner policy document (JSON, schema 1, bindings beside rules) and decide where it is stored | maintainer, SP-005 |
| NI-5 | How the device identifier is assigned and kept | SP-005, SP-009 |
| NI-6 | The `mail.search` output schema must list every tool-level code the engine and providers can produce | SP-005 |

## Decisions a maintainer should review

R1 (workspace and `default-members`), R3 and R4 (the seal and its evidence), R5 (order of checks),
R6 (ask over allow), R7 (`denied` confirmed; five disclosure classes), R8 and R9 (caller and
device), R13 and R14 (bindings in the policy; JSON; loader in the root package with two runtime
dependencies), R15 (locking on a bad replacement), R16 (provider interface defined here,
synchronous).
