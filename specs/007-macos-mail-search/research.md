# Research: Implement macOS Mail Search

**Feature**: `specs/007-macos-mail-search` | **Spec**: [spec.md](./spec.md) | **Plan**: [plan.md](./plan.md)

What was read, what it showed, and each decision the plan rests on. Decisions marked **Review**
settle a question an earlier decision left open, or make a choice this run could not test; they
are gathered at the end under "Assumptions the maintainer should review". One of them (R1) is
not an assumption but a **decision only the maintainer can take**; the design proceeds on the
option that needs no rule relaxed.

## How to read the labels

| Label | Meaning |
| --- | --- |
| documented | A file in this repository, an issue, or a retrieved Apple page says it. The source is named. |
| inferred | Concluded from what was read; nothing was run to show it. |
| unverified | Recalled from general familiarity with macOS and Apple Mail. **No source was retrieved for it in this run or in decision 02.** It is a hypothesis for the native steps to test, not a fact. |
| untested | Nobody has observed it. |

**Nothing in this file is "observed".** Planning ran no code, and no macOS host, Apple Mail or
mail profile existed. A claim becomes observed only in `docs/verification/macos.md`, with the
command or the CI run named, and, for anything about Mail, only from a native step.

## What was read

| Source | What it gave |
| --- | --- |
| `specs/prompts/SP-007-macos-mail-search.md` | The requirement |
| `AGENTS.md`, `CLAUDE.md`, `.specify/memory/constitution.md` v1.0.0 | Hard rules; principles III ("`unsafe` code is forbidden", "MUST return unsupported"), IV (target configuration; core independent of OS libraries), VI (a missing host leaves the adapter unverified, "with the exact remaining steps"); "No mutation by reads ... MUST be verified on each native platform" |
| `docs/decisions/02-mail.md`, in full | The contract (§5), the provider shape (§6), the fixtures and cases (§7), the check (§8), Apple Mail's findings (§9: every contract rule against Mail is `untested`; sources A1–A12), unsupported cases (§12), the probe procedure A1–A12 with its preconditions and stop conditions (§14), open questions #13, #16–#21 |
| `docs/decisions/01-trust.md` (the parts on OS permission and the local threat model), `docs/verification/local-mcp.md`, `docs/verification/approvals.md`, `docs/verification/policy-matrix.md` | The shape of a record; rows M40–M46 (the core's order: `unsupported` before `permission_required`, both before dispatch); limits #52, #53 |
| `crates/sammy-core/src/*` | See "The code as it is" |
| `crates/sammy-mail-memory/` | `MemoryProvider::search` in four steps; `tests/independence.rs` (core alone; no `std::process`, `std::fs`, `cfg(`) |
| `src/` | `service.rs` (`Host`, `MemoryHost`, `Service<P, H>`, `ran`), `cli.rs` (`Serve`, `USAGE`, `parse`), `main.rs` (`serve`), `diag.rs` (`Line`), `store_file.rs`, `endpoint/mod.rs` (the only `cfg` under `src/`), `mcp/reply.rs` (every `MailError` already has a reply) |
| `tests/` | `independence.rs` (four root dependencies; `Command::new`, `process::Command`, `process::{`, `env::var`, `unsafe` forbidden under `src/`; `cfg(` only in `endpoint/mod.rs`), `workspace_layout.rs` (members equal default members), `memory_provider.rs` (G0–G14), `mail_contract.rs` (the oracle C1–C13), `support/` (`FixtureProvider`, `Spy`, policies, `conformance::tally`), `harness/` (`Spy<P>`, `Scripted`, `Gated`, `HostWith`, `Rig`, process helpers) |
| `fixtures/mail/` | `store.json` (two accounts, three mailboxes, ten messages, `unread` kept "so that a native probe can compare it"), `cases.json` (23), `README.md` |
| `Cargo.toml`, `Cargo.lock`, `.github/workflows/ci.yml` | Three members; `unsafe_code = "forbid"`; `rust-version = "1.85"`; six test legs each running clippy, tests and a release build; "target-gated adapter code ... only compiles on its own OS" |
| Issues #6, #13, #17, #19, #20, #21, #23, #24, #25, #41, #49, #52, #53, #63 (bodies and comments, read through the REST interface) | See "Issues" |
| Apple pages retrieved this session | See "Sources" |

## Sources

Decision 02's sources A1 to A12 stand as retrieved there. The pages below were retrieved in this
session, on 2026-12-24 (UTC), at their published addresses on `developer.apple.com`; the first 16
hexadecimal digits of each file's SHA-256 are given so that a later reader can tell whether a
page changed. The "archive" pages are marked by Apple as no longer updated.

| ID | Title | Address | SHA-256 (first 16) | Used for |
| --- | --- | --- | --- | --- |
| S1 | AppleScript Release Notes, 10.4 changes (archive) | `/library/archive/releasenotes/AppleScript/RN-AppleScript/RN-10_4/RN-10_4.html` | `16c9fb2815308d13` | "The osascript command line tool can now call scripts that take parameters. Any arguments following the script will be passed as a list of strings to the direct parameter of the run handler." |
| S2 | JavaScript for Automation Release Notes, OS X 10.10 (archive) | `/library/archive/releasenotes/InterapplicationCommunication/RN-JavaScriptForAutomation/Articles/OSX10-10.html` | `47ba05fada225b77` | The JavaScript OSA component "can be used from ... the osascript command-line tool"; `Application('com.apple.mail')`; a property is read by calling it, `Mail.inbox.messages[0].subject()`; "setting a property sends the set event", `Mail.outgoingMessages[0].subject = 'Hello world'`; a property of every element, `Mail.inbox.messages.subject()`; element access `at`, `byName`, `byId`; `whose`; `push` and `make` create objects; a per-command `timeout`; `app.includeStandardAdditions`; "The symbols from the Foundation framework are available by default" through `$`, and `ObjC.import`; `Library(...)`; `function run() {...}` |
| S3 | JavaScript for Automation Release Notes, OS X 10.11 (archive) | `.../RN-JavaScriptForAutomation/Articles/OSX10-11.html` | `42acf873226deca8` | "exposes an id property and a running property on all Application objects ... these are called as functions": `Mail.running()` |
| S4 | AppleScript Language Guide, Error Numbers and Error Messages (archive) | `/library/archive/documentation/AppleScript/Conceptual/AppleScriptLangGuide/reference/ASLR_error_codes.html` | `418d30cd4500d458` | `-600` "Application isn't running"; `-1712` "The Apple event has timed out"; `-1728` "The referenced object doesn't exist" |
| S5 | `errAEEventNotPermitted` | `/tutorials/data/documentation/coreservices/1527221-anonymous/erraeeventnotpermitted.json` | `d26b824d44305d26` | The declaration `errAEEventNotPermitted = -1743`. The page holds no description. |
| S6 | `AEDeterminePermissionToAutomateTarget` (A12, read again) | `/tutorials/data/documentation/coreservices/3025784-aedeterminepermissiontoautomatet.json` | `643ca6bb3552e265` | Its first parameter is `UnsafePointer<AEAddressDesc>!`: the check-ahead function is a C interface |
| S7 | AppleScript Language Guide, Control Statements (A6, read again) | `.../reference/ASLR_control_statements.html` | `13199efe6f8d2eed` | "By default ... AppleScript waits for two minutes"; on a timeout "AppleScript does not cancel the operation"; `considering`/`ignoring` are "fully Unicode-aware" and case is ignored by default |
| S8 | AppleScript Language Guide, Reference Forms (A4, read again) | `.../reference/ASLR_reference_forms.html` | `acfd577d4cd99a95` | "An application that supports id properties for its scriptable objects must guarantee that the IDs are unique within a container"; an ID "does not change even if the object is moved within the container" |
| S9 | AppleScript Language Guide, Class Reference (A7, read again) | `.../reference/ASLR_classes.html` | `ee18e86312e424b8` | An application's `running` property "returns a Boolean value without launching the application or sending it an event"; "AppleScript has always launched applications if it needed to in order to send them a command" |
| S10 | Scripting Bridge Programming Guide, Using Scripting Bridge (archive) | `/library/archive/documentation/Cocoa/Conceptual/ScriptingBridgeConcepts/UsingScriptingBridge/UsingScriptingBridge.html` | `68c4afdbc9677094` | An Apple example reads `[[message content] get]` from Mail: a message's body text is reachable through Mail's scripting interface |
| S11 | AppleScript Language Guide, About Handlers (archive) | `.../conceptual/ASLR_about_handlers.html` | `010b31a85da0326b` | The run handler |
| S12 | Technical Note TN2065 (archive) | `/library/archive/technotes/tn2065/_index.html` | — | "osascript(1) inherits its environment from the shell it is run from" |

**Not retrieved** (status `not-retrieved`):

| ID | What | Why |
| --- | --- | --- |
| N1 | Apple Mail's scripting dictionary | As in decision 02: it ships inside the application; no web copy is known. **Every Mail term the design names is therefore unverified.** |
| N9 | The `osascript` manual page | The archive address `/library/archive/documentation/Darwin/Reference/ManPages/man1/osascript.1.html` answered 404. Its options (`-l`, `-e`), what it prints and its exit status are unverified; S1 and S2 document only that it runs scripts in both languages and passes arguments. |
| N10 | `errAEEventWouldRequireUserConsent` | The data address by that name answered 404. The value -1744 is unverified. |
| N11 | Any Apple statement of which program the Automation consent is attributed to when a command-line tool sends the event | None was found on `developer.apple.com` in this session. See R2. |
| N2 | `support.apple.com` (Mail and macOS user guides) | The host is refused by this session's network policy (one attempt, HTTP 403 from the proxy). Not worked around. |

## Prerequisites

| Prerequisite | State (documented) |
| --- | --- |
| Spec 002, the mail contract | Merged: `docs/decisions/02-mail.md`, `fixtures/mail/`, `tests/mail_contract.rs`. Its coverage of Apple Mail is `open` and `unverified`. |
| Spec 005, the served path | Merged (`6baf976`). |
| Spec 006, approvals, revocation, audit | Merged (`fb06cd4`); the branch is cut from `510c31d`. |
| A macOS host with a prepared, synthetic Mail profile | **Missing.** The prompt's own rule applies: build, run mock tests, give exact remaining steps, mark native support unverified. |

## The code as it is

Each item was read on the branch; each path and symbol was checked to exist under that name.

- `sammy_core::MailProvider` is synchronous: `search(&self, Authorized<'_, SearchRequest>) -> Result<SearchResult, MailError>`, with `read` and `preview` defaulting to `Err(MailError::Unsupported)`. Only `Dispatch::run` builds an `Authorized`.
- `Authorized::binding()` gives the `Binding` of the policy that allowed the call; `Binding::account()` and `Binding::mailbox()` are "in the form the provider understands", 1 to 256 characters with no control character (`policy.rs`, `is_target`, `MAX_TARGET`). The policy refuses two aliases for one account and mailbox, by exact text.
- `Engine::decide` checks, in order: caller, policy, operation, granted, arguments, rules, **provider support, OS permission**, then the binding. `HostState { os_permission, capabilities }` is an input of each call (`host.rs`); `Service` reads it from a `Host` before each decision and again before redeeming a grant.
- `Dispatch::run` rejects a search result longer than the limit as `ProviderFailure`, and drops a result if the policy changed while the provider ran.
- `Service<P: MailProvider, H: Host>` is generic; `main.rs` builds `Service<MemoryProvider, MemoryHost>` and prints `service.provider().calls()` at an orderly stop. `ran` in `service.rs` maps `MailError::UnknownMessage` from a search to `ProviderFailure`.
- `src/mcp/reply.rs` and `src/audit.rs` already map every `MailError`, including `PermissionRequired`, `Unavailable` and `Unsupported`. No reply or record needs a new code.
- `cli::Serve` has `store: PathBuf` (required) and `bodies: Option<PathBuf>`.
- `tests/independence.rs` is the reason nothing under `src/` may start a program or choose code by target, and why the root manifest lists exactly four dependencies.
- `MemoryProvider` uses the fixture labels as identifiers. `tests/memory_provider.rs` holds it to decision 02 (G0–G7) with helpers private to that file; nothing there can be run against another provider as it stands.

## Decisions

### R1. Mail is reached through `/usr/bin/osascript` and one fixed script — Review, and an owner decision

**Decision**: The provider starts the operating system's script runner, `/usr/bin/osascript`,
with one script whose text is a constant of the provider's crate. The script's text never
contains caller data or owner data. Two arguments follow it: the account and the mailbox of the
authorized binding, each with a fixed two-character prefix. Nothing else is passed.

**Rationale**: The repository forbids `unsafe` (`unsafe_code = "forbid"`, constitution III) and
this run may not add a registry dependency. Sending an Apple event natively means calling the
Apple Event Manager or the Objective-C runtime: a C interface (S6 shows the shape:
`UnsafePointer<AEAddressDesc>`), which Rust can call only from `unsafe` code or through a crate
that contains it. `osascript` is part of macOS, runs both OSA languages (S1, S2) and passes
arguments to the script's run handler (S1). It is the only route found that needs neither rule
relaxed.

**How it meets the prompt's words**:

- "fixed Apple Events": the script is fixed, so the events it sends are a fixed sequence that
  varies only in the two object specifiers built from the binding.
- "avoid arbitrary script execution": Sammy never runs a script it was given. No tool, argument,
  option, file or environment variable can supply or alter the script. A structural test
  constrains the script's text to an allow-list of terms (R8).
- "unescaped query construction": nothing is constructed. The search text is not sent to Mail at
  all (R4), and the binding's two values travel as separate process arguments, with no shell
  between Sammy and the runner.

**What it costs**:

- It introduces the first place in the workspace that starts another program. `tests/independence.rs`
  forbids that under `src/`, so it lives in the new crate, in one file, compiled only for macOS,
  and a structural test pins it there (R11).
- The Automation consent is probably **not Sammy's own** (R2).
- The JavaScript the runner executes could, if the script were ever changed carelessly, reach
  anything the consent and the language allow, including starting programs through the
  Objective-C bridge (S2). The allow-list test is what stands between the fixed script and that;
  it is reviewed text, not a sandbox.
- `osascript`'s own behaviour (options, output, exit status) is unverified (N9). The design
  depends on as little of it as it can: no option beyond the language and the script, the answer
  is self-delimiting on standard output, and the exit status and standard error are not used.

**Alternatives considered**:

- *A native binding written in this repository* (`extern` declarations for the Apple Event
  Manager, or `objc_msgSend`): needs `unsafe`. Rejected for this run; it is the maintainer's to
  allow.
- *A crate that wraps it* (for example the `objc2` family): a new dependency whose own code is
  `unsafe`, and most uses still need `unsafe` blocks at the call site. Also the maintainer's to
  allow.
- *Scripting Bridge or `NSAppleScript`*: Objective-C interfaces; same two obstacles.
- *Reading Mail's data files*: excluded by decision 02 §12.
- *Report `unsupported` on macOS until a native binding is allowed*: honest and safe, but it
  delivers no provider and gives the native steps nothing to test. Kept as the fallback if the
  maintainer rejects this route.

**The owner decision** (cannot be taken here): keep this route, or authorize a native binding
(relaxing the no-`unsafe` rule for one audited module, or adding a dependency) together with
packaging Sammy as a signed application with its own `NSAppleEventsUsageDescription` (decision
02, A1 to A3), so that the consent is Sammy's. The transport seam (R5) means the provider's
logic, tests and contract suite survive either answer.

### R2. Which executable receives the OS grant is not known, and is probably not `sammy` — Review

**Decision**: The design claims nothing about attribution. The record states what is documented
and what is not, and the native checklist observes it (rows N04, N05, N17).

- **Documented**: the consent concerns "APIs that send Apple events" and a usage description in
  the sending application (decision 02, A1, A2). Sammy as built is a plain command-line
  executable with no bundle, no usage description and no signature.
- **Unverified**: that macOS attributes the consent to the "responsible" process of the sender,
  so that with `sammy serve` started from a terminal the prompt names the terminal application
  ("Terminal wants access to control Mail"), and that the grant then covers every program
  started from that terminal. That a service started by `launchd` would be attributed
  differently. That `tccutil reset AppleEvents` clears the grant.
- **Consequence if the unverified part is right**: the grant is wider than Sammy. Any script run
  from the same terminal could drive Mail without a new prompt. This does not widen what Sammy
  does, but it means the OS consent cannot be relied on as a control that only Sammy holds
  (issue #6 asks exactly this).

**Rationale**: no retrieved source settles it (N11); stating a guess as fact would breach
principle VI.

### R3. The script is JavaScript for Automation, not AppleScript — Review

**Decision**: The fixed script is written in JavaScript for Automation and run with
`osascript -l JavaScript`.

**Rationale**: three contract rules are exact in JavaScript and hazardous in AppleScript:

| Rule | AppleScript | JavaScript for Automation |
| --- | --- | --- |
| Exact comparison of the bound account and mailbox (FR-006) | Text comparison ignores case by default and is "fully Unicode-aware" (S7); exactness needs `considering` blocks and is still the language's notion of equality | `===` on strings compares code units (the ECMAScript language; inferred that the runner's engine conforms) |
| Received time in UTC (decision 02 §5) | A `date` is local time (A7); converting needs the offset in force at that date, which `time to GMT` gives only for now (documented A7 as a command with no date parameter; the daylight-saving error is inferred) | A `Date`'s `getTime()` is milliseconds since the epoch in UTC (the language) |
| An answer that cannot be mis-framed by a subject containing any character | Text is joined with delimiters; no escaping facility | Each text is written as hexadecimal UTF-16 code units, so the answer uses only `0-9a-f`, space, hyphen and line feed |

S2 documents the object model the script needs: an application by bundle identifier, a property
of every element in one call, element access by index and by identifier. S3 documents `running()`.

**What is not documented**: that `osascript` passes its trailing arguments to a JavaScript `run`
function as it does to an AppleScript run handler (S1 says "the run handler"; inferred for
JavaScript); that an Apple event error reaches the script as an exception with a numeric
`errorNumber` (unverified); that `running()` in JavaScript, like AppleScript's `running` (S9),
does not launch the application (inferred).

**Alternatives considered**: AppleScript, for which decision 02 already holds sources. Rejected
for the three rows above. The script is one constant behind the transport seam; replacing its
language changes one file and the harness test.

### R4. Sammy fetches the bound mailbox's headers and filters them itself — Review

**Decision**: The script reads, for the one resolved mailbox, four properties of every message
(identifier, subject, sender, received date), each as one bulk request, and returns them all.
The provider normalizes, matches, orders, breaks ties and limits in Rust, reusing the core's
types (`MessageSummary::new` cuts; matching is done on the cut subject).

**Rationale**: decision 02 §9 could not establish how Mail's own filter treats case, diacritics,
prefixes or wildcards, and recommends that "an adapter can post-filter in Rust". Asking Mail to
filter would be correct only if Mail's filter returned a superset of the contract's matches,
which is untested; a subset would silently lose messages. Filtering in Rust makes the rules hold
by construction and identically to the in-memory provider, and it means **the search text never
leaves Sammy's process**: not in the script, not in an argument (where other processes of the
account could read it), not in an Apple event.

**Scope**: the script addresses `accounts` (identifiers only), the `mailboxes` of the one
resolved account (names only) and the `messages` of the one resolved mailbox. It never touches
the application-level message lists, the combined inbox, another account's mailboxes or a smart
mailbox. If Mail cannot address the messages of one account's mailbox this way (untested,
decision 02 §9 "Scope"), the script fails and the provider cannot serve; the native steps then
record the limitation and the provider is changed to report `unsupported` on macOS, as the
prompt requires.

**Cost and bound**: the whole mailbox's headers are fetched on every search. A mailbox of more
than 5,000 messages is answered `unsupported` (the script counts before reading); an answer of
more than 32 MiB likewise. Both numbers are guesses to be tuned after N18; a real inbox may
exceed them (NI-3).

**Consistency**: the four bulk reads are separate requests. The script reads the identifier list
first and again last and fails with `changed` if the two differ, so that parallel lists are not
silently misaligned.

**Alternatives considered**: a Mail-side `whose` filter, then per-message reads (unknown
semantics; rejected above); per-message property reads for every message (four events per
message instead of four in all); reading newest-first and stopping early (the tie rule needs
every message sharing the last second, and Mail's order is unknown).

### R5. A transport seam: everything but the process start is platform-neutral

**Decision**: The crate defines

```rust
pub trait Transport {
    fn run(&self, script: &FixedScript, target: &Target<'_>) -> Result<Vec<u8>, TransportError>;
}
```

`FixedScript` has no public constructor: the only value is the crate's own. `Target` holds the
binding's account and mailbox. `AppleMailProvider<T: Transport, I: IdSource>` implements
`MailProvider`. The answer parser, normalization, the sender rule, the UTC formatter, matching,
ordering, identifiers and the error mapping are plain Rust with no `cfg`. `SystemTransport` is
the one real transport; its type exists on every target, and `SystemTransport::new()` returns
`None` except on macOS.

**Rationale**: every rule that does not need Mail can then be tested on all six CI legs with a
stand-in transport, and the same contract suite runs against both providers. Only the few lines
that start `osascript` are compiled for macOS alone.

### R6. The answer format is ASCII, line-based and self-delimiting

**Decision**: [contracts/apple-mail-provider.md](./contracts/apple-mail-provider.md) §4. A header line,
then either `ok <n>`, `n` message lines and `end`, or `error <kind>` and `end`. Every text is
hexadecimal UTF-16 code units. The parser is strict: any deviation is `provider_failure`.

**Rationale**: no JSON parser is available to a crate that depends on the core alone, and a
hand-written one is a liability. Subjects are untrusted and may contain any character; a format
that cannot contain them raw cannot be mis-framed by them. The closing `end` line makes
truncation detectable without the runner's exit status (N9).

### R7. Account by identifier, mailbox by exact name — Review

**Decision**: `Binding::account()` is compared with Mail's `id` of each account;
`Binding::mailbox()` with the `name` of each mailbox of that account. Exactly one match each, or
`unknown_mailbox`. After resolving by position the script re-reads the resolved mailbox's name
and fails with `changed` if it is no longer the bound name. After the last header it reads the
names again and fails with `changed` unless the bound name is still there once, at the same
position (added in review: a position can come to mean another mailbox while the script runs).

**Rationale**: the prompt asks for "stable identifiers". An account's display name can be edited
by the user; an `id` property, where an application has one, "must" be unique within its
container and does not change on a move (S8). A mailbox identifier is not known to exist, so the
name within the account is the most stable handle available.

**Unverified**: that Mail's `account` has an `id` and that it is stable across restarts; that
`mailboxes` of an account lists `INBOX` and every other mailbox by a name unique within the
account; how a nested mailbox is named; that the messages of a mailbox exclude those of
mailboxes nested in it. N02, N03, N15 and N16 observe these. "On My Mac" mailboxes, which belong
to no account, are not addressable by this design.

**"Duplicate mailbox names"** is read two ways and both are handled: the same name in two
accounts (the fixtures have `INBOX` twice; the account identifier disambiguates), and one name
twice within the bound account (`unknown_mailbox`, nothing read).

### R8. The read-only guarantee is the script's text, checked three ways

**Decision**:

1. **One place to review**: the script is two constants in one file,
   `crates/sammy-mail-apple/src/script.rs`: an entry line, the only text that names the Mail
   application, and a body that takes "how to get the application" as a parameter.
2. **A structural test on every platform** (rows S01 to S08): every `.name` in the script is on
   an allow-list (`accounts`, `mailboxes`, `messages`, `id`, `name`, `subject`, `sender`,
   `dateReceived`, `running`, `byId`, `at`, and seven language members); there is no assignment
   to a member (S2: "setting a property sends the set event"); and none of a deny-list occurs
   (`content`, `source`, `attachment`, `readStatus`, `push`, `make`, `delete`, `move`, `send`,
   `open`, `activate`, `launch`, `quit`, `ObjC`, `$`, `Library`, `includeStandardAdditions`,
   `doShellScript`, `eval`, `Function`, `System Events`, a second `Application(`).
3. **A native step** (N10 to N12): a read-only snapshot of every message's read state, each
   mailbox's count and unread count and each message's mailbox, taken before and after the whole
   case run, must be identical.

**Rationale**: whether reading a message's properties changes its read state is `untested`
(decision 02 §9, `unread-flags`). No test without Mail can show it; what can be shown without
Mail is that Sammy sends nothing but property reads. S10 shows a body is one property away, which
is why `content` is on the deny-list.

### R9. Identifiers are a keyed hash for this run of the provider — Review

**Decision**: `MessageId` = 16 lowercase hexadecimal digits of a 64-bit hash, keyed with a
random key drawn when the provider is built (`std::hash::RandomState`), over the bound account,
the bound mailbox and Mail's identifier for the message. If two messages of one mailbox would
get the same identifier, or Mail reports one identifier twice, the search is `provider_failure`.
The key source is a trait (`IdSource`) so that tests can fix the tied pair's order both ways.

**Rationale**: meets decision 02's syntax, opacity (the key never leaves the process) and
minimum lifetime (same message, same identifier, while the provider runs), with no table to
bound. It needs no dependency.

**Left open, for #17**: identifiers do not survive a restart, so the order of two tied messages
can differ between runs; that is within the contract as written ("a provider that mints new IDs
after a restart may then return the other"). `mail.read` for Apple Mail would additionally need a
way back from an identifier to a message (NI-6).

### R10. Errors, their order, and what the host reports — Review

**Decision**: [contracts/apple-mail-provider.md](./contracts/apple-mail-provider.md) §6 maps every
outcome to one `MailError`. The order, first that applies: not macOS → `unsupported`; the runner
cannot be started, or Mail is absent or not running → `unavailable`; consent refused →
`permission_required`; account, then mailbox → `unknown_mailbox`; over the bound →
`unsupported`; anything else → `provider_failure`; a deadline at any point → `unavailable`.

`AppleMailHost` reports search as supported exactly when a system transport exists, read as
unsupported, and **the OS permission as granted**.

**Rationale for the host**: the core refuses a call before dispatch when the host says the
permission is missing. The only way to know ahead of time is the check-ahead function, a C
interface (S6). Probing Mail at start would query it with no authorized request, against "check
the policy before querying". Remembering a refusal would stop Sammy from ever noticing that the
owner had since granted it. So the consent is discovered when an authorized search first asks
Mail, and a refusal comes back from the provider as `MailError::PermissionRequired`. The caller
is told `permission_required` either way; the audit record differs (an allowed call that failed,
instead of a denied one).

**Unverified**: -1744 (N10) and every error number Mail or the runner actually produces for a
refused consent, a missing application or a vanished object. The mapping is a table; the native
steps N06 to N09 correct it.

### R11. Structure: a third crate, core-only, with the one `Command`

**Decision**: `crates/sammy-mail-apple/`, depending on `sammy-core` by path alone. Platform choice
is in `src/transport/mod.rs`; the program's path and arguments are in `src/transport/system.rs`,
compiled for `target_os = "macos"`; the bounded process runner it uses, with the one
`Command::new`, is in `src/transport/runner.rs`, compiled for macOS and, in the crate's own unit
tests only, for other Unix targets, so that Linux can test the deadline and the bound against
ordinary programs without the product containing a process start there. The root package gains `src/provider.rs`: an enum of the two providers and of the two
hosts, with no `cfg`. `Cargo.lock` gains one path package and no registry package.

**Rationale**: `tests/independence.rs` forbids `Command::new` and `cfg(` under `src/`; the
constitution wants platform code behind target configuration and adapters at the edges. The enum
keeps `Service<P, H>` generic and lets one `main` choose at run time.

**Tests that change** (FR-049): `tests/independence.rs` (five dependencies; new rows D10 to
D14), `tests/workspace_layout.rs` (the new member), `src/cli.rs` unit tests and the X-rows that
construct `Serve` or assert the usage text. Listed in scenario-matrix.md §12.

### R12. Selecting the provider: `--apple-mail` in place of `--store`

**Decision**: `sammy serve ... (--store <file> [--bodies <file>] | --apple-mail)`. Exactly one
source. `--apple-mail` with `--store` or `--bodies`, or neither source, is a usage error (64). No
environment variable and no configuration file.

**Rationale**: the smallest change that cannot alter the synthetic path. A valueless flag avoids
a provider name that a typo could turn into something else.

### R13. Off macOS the service starts and answers `unsupported`

**Decision**: with `--apple-mail` on another platform, the service prints the fixed line
`sammy: apple mail unsupported on this platform`, serves, and the host reports search
unsupported, so the core answers `unsupported` with no provider call.

**Rationale**: decision 02 §12 gives `unsupported` as the tool-level outcome where "no adapter
exists for the operating system". Serving makes that outcome observable through the compiled
service on the Linux CI legs. **Alternative**: refuse to start with status 69, as `serve` does on
Windows; simpler for an owner to notice, but it tests nothing. The maintainer may prefer it.

### R14. A deadline of 30 seconds, one call at a time

**Decision**: one `osascript` at a time behind a lock; a call that gets no complete answer
within 30 seconds is `unavailable` and the runner is killed and reaped. Standard error is
discarded; standard input is closed; the environment is empty.

**Rationale**: a hung Mail must not hold a connection forever (#53), and killing the runner is
the only way to bound it: on its own timeout the scripting system "does not cancel the
operation" (S7). Serializing avoids sixteen runners at once.

**Known consequences, recorded as limits**: the first search after start shows the consent
prompt; if the owner takes more than 30 seconds it is answered `unavailable`, and the next
search succeeds or is refused according to the answer (untested: what killing the runner does to
a prompt on screen; N06). A queue of waiting calls can each wait up to the deadline. A panic in
the provider still leaves no audit record (#63, unchanged). Whether an empty environment stops
the runner from working is untested (N01); S12 shows only that it inherits one.

### R15. The sender is split by one documented rule

**Decision**: [contracts/apple-mail-provider.md](./contracts/apple-mail-provider.md) §5: text ending in
`<...>` gives the address inside and the trimmed, unquoted text before as the name; otherwise
text containing `@` and no space is an address; otherwise it is a name; empty parts are null.

**Rationale**: Mail is believed to give the sender as one text (unverified). Two extra requests
per message to have Mail split it would multiply the events. The rule is pure and tested
everywhere; N13 compares its result with the fixtures (`p-receipt-01` has no name). Issues #20
and #24 stay open.

### R16. The shared contract suite

**Decision**: `tests/support/provider_contract.rs`: a `ContractStore` (accounts, mailboxes,
messages with their fixture labels), a `ProviderUnderTest` trait (build a provider from a store;
say whether identifiers are the labels or the provider's own), and rows P01 to P14 written once.
`tests/provider_contract.rs` runs them against `MemoryProvider` and `AppleMailProvider` over a
stand-in transport. Results are compared by message (the subject identifies a fixture message);
for a provider with its own identifiers the tied pair must be in ascending order of those
identifiers and the member inside a limit must be the smaller (decision 02 §7).

**Rationale**: the prompt's "shared contract tests", and SP-008 needs the same suite.
`tests/memory_provider.rs` is left as it is: its rows are not weakened or moved.

### R17. On the macOS CI legs the script's logic runs under the real runner, against a stand-in

**Decision**: unit tests compiled only for macOS (in `crates/sammy-mail-apple/src/transport/system.rs`)
build a harness script from the product's script **body** and a replacement entry line that
passes a JavaScript object imitating the few Mail terms used, filled from fixture data; run it
with `/usr/bin/osascript -l JavaScript` exactly as the system transport would (same options,
empty environment, prefixed arguments); and feed the output to the product's parser. The
harness text is asserted to contain no `Application(`.

**Rationale**: it turns several unverified points into things CI can observe on hosted macOS
without touching Mail: that the runner accepts the options and an empty environment, that
arguments reach a JavaScript `run`, that the return value arrives on standard output in the
expected framing, that the hexadecimal encoding and the error paths behave. It observes nothing
about Mail's dictionary, consent, or the real object model.

### R18. What the native steps need: two tools and a checklist

**Decision**: (a) `examples/apple_mail_native_check.rs` in the root package: runs every recorded
case through the engine and the real provider for two account identifiers given on its command
line, prints expected and returned fixture labels and a verdict, prints no message text, and
stops if a non-fixture message comes back. It has a second mode for one binding and one expected
code. (b) `docs/verification/apple-mail-snapshot.js`: a read-only script the person runs
themselves, before and after, to list read state, counts and membership. (c)
`fixtures/mail/eml/`: the ten fixture messages as message files generated from `store.json` and
kept in step by a test. (d) [contracts/native-checklist.md](./contracts/native-checklist.md).

**Rationale**: the tool is compiled and linted on every leg, so it cannot rot, and it makes the
comparison mechanical. The snapshot reads read state, which the product must never do, so it is
kept out of the product crate. How the messages get into Mail with their received times is #19
and is not solved here; the checklist records the method used.

### R19. No workflow change

**Decision**: `.github/workflows/ci.yml` is not edited. The new crate is a default member, so
the existing clippy, test and build steps cover it on all six legs and `msrv` checks it at 1.85.

**MSRV**: `BuildHasher::hash_one` (1.71), `Child::kill`/`wait`, `mpsc::recv_timeout`, threads.
Nothing newer than 1.85.

### R20. Where the evidence goes

`docs/verification/macos.md`, with the sections of
[contracts/verification-record.md](./contracts/verification-record.md). Decision 02 is not edited:
its Apple Mail row stays `unverified`, `open`. README.md and AGENTS.md change their status lines
to "an Apple Mail adapter is built and unverified".

### R21. Showing the checks can fail

Breakages B1 to B12 of scenario-matrix.md §13, each made, seen to fail a named row, and
reverted.

## Issues

Proposed comments and new issues. **None is filed by the design; filing is a task.**

| Issue | What this feature adds |
| --- | --- |
| #13 Verify the mail contract against Apple Mail | The provider, the checklist and the tools exist; nothing was observed; stays open |
| #6 Same-user processes and the mail permission | R2: the consent is probably not Sammy's own |
| #17 ID minting | R9: per-run keyed hash for Apple Mail; restart changes identifiers |
| #19 Loading fixtures natively | `fixtures/mail/eml/`; method still unsettled |
| #20, #24 Sender and subject text | R15; control characters are returned as Mail gives them |
| #21 What counts as a message | Whatever `messages` of the mailbox lists; untested |
| #23 Error precedence | R10's order among the provider's own errors |
| #25 Two aliases | Relied on as enforced |
| #49 How the service is run | The launcher decides the consent's attribution (R2) |
| #53, #63 | R14: one call at a time, a 30-second deadline; a panic still leaves no record |
| NI-1 (new) | Owner decision: keep the `osascript` transport, or authorize a native binding and a signed application (R1, R2) |
| NI-2 (new) | Observe which program holds the Automation consent for each way of starting the service; decide whether that is acceptable |
| NI-3 (new) | Large mailboxes: the 5,000-message bound and whole-mailbox fetch; a Mail-side prefilter once its semantics are observed |
| NI-4 (new) | An owner's way to list Mail's account identifiers and mailbox names for writing bindings; "On My Mac" mailboxes |
| NI-5 (new) | The host reports the OS permission as granted and consent is found at dispatch; decide whether a check-ahead is wanted |
| NI-6 (new) | `mail.read` for Apple Mail |

## Assumptions the maintainer should review

Most consequential first. The first is a decision, not an assumption.

1. **R1 — owner decision.** Mail is reached by starting `/usr/bin/osascript` with one fixed
   script. This is the only route that needs neither `unsafe` nor a new dependency, and it adds
   the first process start to the workspace. The alternative (a native binding, and a signed
   application so the consent is Sammy's) relaxes a hard rule and is yours to choose.
2. **R2.** Which program macOS names in the consent is unknown; it is probably the program that
   started Sammy, so the grant is probably wider than Sammy.
3. **R4.** Every search fetches the headers of the whole bound mailbox and filters in Sammy; a
   mailbox over 5,000 messages is `unsupported`. Exact and private, possibly too slow or too
   small for a real inbox.
4. **R3.** JavaScript for Automation instead of AppleScript, on archived documentation.
5. **R7.** The binding's `account` is Mail's account identifier and `mailbox` is the exact name;
   both terms are unverified, and local "On My Mac" mailboxes cannot be bound.
6. **R10.** The host reports the OS permission as granted; a refusal surfaces from the provider.
   The audit record for a refused consent is "allowed, failed", not "denied".
7. **R13.** Off macOS the service starts and answers `unsupported`, rather than refusing to
   start.
8. **R9.** Identifiers are per run; a restart changes them and may change which of two tied
   messages is returned.
9. **R14.** A 30-second deadline, one call at a time; the first search may time out behind the
   consent prompt.
10. **R15.** The sender is split by Sammy's own rule.
11. **R17.** The macOS CI legs run `osascript` on a harness that addresses no application. If
    you would rather CI never start the runner at all, drop rows H01 to H06.
12. **R12.** `--apple-mail` as a flag exclusive with `--store`.
13. **R18.** An example program and a snapshot script are committed as verification tools.
