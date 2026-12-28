# Feature Specification: Independent Safety Checks

**Feature Branch**: `013-independent-safety-checks`

**Created**: 2026-12-28

**Status**: Draft

**Input**: The maintainer's decisions of 2026-12-27 on issues #100 and #101: "(1) Give the release check an outside lever for in-flight revocation and audit-write failure. Accept both claims on the in-process tests for now; add an independent outside check before any release that claims real mail support. Whatever lever makes that possible cannot be enabled in a normal build. (2) Trace the service's system calls in CI and fail on a socket that is not local, so that 'makes no network connection' does not rest on a source scan."

## Overview

The release verification of spec 010 checks Sammy's claims from outside the program: it drives
the compiled `sammy` as a client, as the owner, and by reading the files it writes. Three claims
are not checked that way today.

**A revocation that lands while the provider is reading (claim C11, issue #100).** "A result not
yet released when revocation lands is suppressed." The in-memory provider answers at once, so the
release check has never caused this from outside. It re-runs two tests written with the code
(`rv03`, `k29`; row VR07).

**An audit record that cannot be written (claim C16, issue #100).** "If a record cannot be
written, calls are denied." The audit file must be a regular file of the owner's, and the release
check has had no way to make a write to it fail. It re-runs two tests written with the code
(`l08`, `l09`; row VL08).

**No network connection (claim C25, issue #101).** The evidence is a scan of the sources (row
VC05), a sample of the sockets a running service holds at five moments on Linux (row VC09), and
one trace made by hand. A socket opened and closed between two samples would be missed.

What the feature delivers:

1. **The audit-write failure is caused from outside**, against the real program, with no change
   to it: the suite starts the service under a limit on the size of a file, placed so that a
   chosen record is the first that cannot be written, and observes the replies, the diagnostics,
   the provider's call count and the file.
2. **The in-flight revocation is caused from outside**, against the real program, with no change
   to it: the suite gives the service the largest synthetic documents it accepts, so that a
   search and a read each take long enough to be raced, and sends the owner's `revoke` while the
   call is in progress, many times with a swept delay. It observes that every call the audit
   file records as suppressed was answered `denied` and carried nothing.
3. **No lever exists in the program, and a row says so.** Neither fault needs one. A static row
   fails if the program gains a build feature, a build-profile condition or an environment
   variable that could switch behaviour.
4. **A system-call trace on Linux in CI.** The whole release-claims suite runs under a trace; a
   checker fails on any socket of a process of the program that is not a Unix-domain one, on any
   address of another family, and on the program starting another program. The trace is shown
   able to see a network socket in the same run.
5. **The records are moved, not rewritten.** Rows VR07 and VL08 stay as what they were: re-run
   evidence. New rows carry the outside observations, per platform. Gap G5 is closed for the
   platforms observed, gap G12 is narrowed to macOS, and the rule that let C11 and C16 rest on
   re-run tests becomes a fallback that must be named per platform.

**What this design session observed, and what it did not.** In a Linux x86_64 container, as uid
0, with the debug build of `main` at `2aa2c09` and synthetic fixtures only: the file-size limit
makes the audit write fail at an exact record boundary, and the program then answers as the
contract says; a `revoke` raced against a search or a read over a document of about 1 MiB is
recorded `suppressed` in 11% to 57% of attempts; the existing suite of 95 tests passes under
`strace`, and a prototype checker finds 317 sockets and 503 addresses of the program's 260
processes, all Unix-domain, and finds the suite's own TCP probe. These are experiments with
throwaway scripts, recorded in [research.md](./research.md). **Nothing was run on macOS, on
aarch64, on a GitHub runner or on Windows.** Whether the same mechanisms work on macOS is not
known and is found by CI.

Not in this feature: HTTP access to Sammy (#102); withdrawing a request by an MCP cancellation
(#106); a limit on how fast a caller may ask (#107); serving on Windows (#48); scanning for
encoded copies of the seeded strings (#104); a system-call trace on macOS (#110); any
observation against Apple Mail or Outlook.

Its readers are the maintainer, who decided that both checks are wanted and has to accept how
each is made and what each leaves open, and whoever reads the readiness record before a release.

## Clarifications

### Session 2026-12-28

The maintainer was not available during this session. Each question was answered with the most
defensible option, and the reason is recorded so that the maintainer can overrule it.

- Q: Does the program gain a lever (a test-only build feature, a hidden option, a slow provider) so that the two faults can be caused? → A: **No. The program is not changed at all.** Both faults are caused by means the operating system and the program's own inputs already offer: a limit on file size set before the program starts (C16), and the largest synthetic documents the program accepts, raced against the owner's `revoke` (C11). Reason: issue #100 asks that a lever "cannot be enabled in a normal build"; a lever that does not exist meets that without a proof about which binary was built, and the observation is then of the binary a release would ship, not of a sibling build. A build feature would also be switched on by the `--all-features` gate that CI runs on every leg. Experiments in this session showed both means work on Linux. Consequence, accepted: the C11 check is a repeated race, not a single deterministic step (next question). A static row (VC10) fails if a lever is added later.
- Q: What is recorded when the suite cannot cause a fault on some host (no raced attempt lands in the window within the budget, or the host does not enforce the file-size limit)? → A: The test **fails**, so the run is red; the row is recorded **`not observed`** for that platform with the counts, never `pass` and never `fail`; and on that platform only, the claim falls back to the re-run tests, and the verdict sentence says so by platform. Reason: "never claim an unobserved pass" forbids a quiet pass; a `fail` of a row in the class "execution after revocation" would give the verdict `stop`, which would be false, since nothing wrong was observed. A red run makes a person look.
- Q: Which processes does the trace judge, and how is the suite's own TCP listener (row VC09 opens one on purpose) kept from failing it? → A: A process is judged **from the moment it successfully starts the built `sammy` program until it ends**, with every thread and child it creates: `serve` with each of the three sources of mail, `bridge` and `owner`. The suite's own process is not judged. Its TCP listener is used as the **control**: the check fails if the trace does not show that listener, because a trace that cannot see a network socket proves nothing. Judged processes fail on: a socket of any family but Unix-domain; an address of any other family given to connect, bind or accept; a second kind of asynchronous I/O that can open sockets without those calls; and starting any other program (on Linux neither mail application's helper may be started). Reason: issue #101 asks for the service's processes, and the record's proposed text says the suite's probe must be accounted for; judging by which program a process runs needs no change to how the suite starts anything.
- Q: Where does the trace run: a step of the Linux test legs or a job of its own, on which architectures, and is it part of the entry command? → A: **A job of its own, `trace`, on Linux x86_64 and Linux aarch64**, tracing the release build; and a step of the entry command `sh docs/verification/readiness.sh` on Linux where the tracing tool is installed, recorded as `skipped` (not as a pass) where it is not. macOS is not covered: no equivalent is known to be usable there, and that remainder is issue #110. Reason: a job of its own has a name the record can cite, cannot turn a test leg red because a package could not be installed, and leaves the six test legs as they are; both Linux architectures are already CI legs, so "each platform CI covers" means both. Whether the tool can be installed and used on GitHub's runners is **unverified** until the job runs.
- Q: What becomes of rows VR07 and VL08, of the rule that lets C11 and C16 rest on re-run tests, and how does a later opt-in listener (#102) change the trace's assertion? → A: VR07 and VL08 keep their text and their class: they are additional evidence beside the new rows, never instead of them. The rule becomes: "C11 and C16 may rest on re-run tests on a platform only where their outside rows are `not observed` there, and the verdict names the platform". The `go` sentence loses "with C11 and C16 accepted on the existing tests" where the outside rows passed. The trace's assertion is written once, as a table of what each command of the program may open (today: Unix-domain sockets, for every command), in the contract, in the checker and in the readiness record; a listener added later must change that table, the matrix row and the sentence in `SECURITY.md` in one change, or the row fails. Reason: spec 010's rules say a change to them after the first run is a finding the record must report with its reason, so the change is made openly and narrowly; pinning the allowed set makes a later widening deliberate, as rows VO01 and VF01 do for the usage line.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The release check sees a failed audit write from outside (Priority: P1)

A person deciding on a release reads that "if a record cannot be written, calls are denied". The
release check must have made a record fail to be written, against the compiled program, and seen
what the program then did.

**Why this priority**: it is one of the two claims the maintainer accepted only for now (#100);
the mechanism is exact, not statistical, and was observed to work in this session.

**Independent Test**: start `sammy serve` with the synthetic store under a file-size limit placed
on a chosen record of a known scenario; make the scenario's calls through `sammy bridge` and the
owner's endpoint; read the replies, the diagnostics, the stop line and the audit file.

**Acceptance Scenarios**:

1. **Given** a service whose next record cannot be written, **When** an allowed search is made, **Then** its reply is `denied` and holds no message, `sammy: audit write failed` is written once, and the stop line counts that one call as having reached the provider.
2. **Given** that failure, **When** further searches and reads are made, **Then** each is answered `denied`, the provider's count does not rise, and the diagnostic is not repeated.
3. **Given** a read waiting for the owner whose `approval_answered` record cannot be written, **When** the owner approves, **Then** the read is answered `denied` and the provider's count shows that nothing was read on the strength of that answer.
4. **Given** a read whose request record cannot be written, **When** the read is made, **Then** the owner is never shown the request and the read is answered `denied`.
5. **Given** a service whose start record cannot be written, **When** it is started, **Then** it says `sammy: audit write failed`, ends with status 73, serves nothing and leaves no socket and no key file.
6. **Given** any of these runs, **When** the audit file is read, **Then** it holds exactly the records written before the failure, each whole, and nothing after them.
7. **Given** a host that does not enforce the limit, **When** the check runs, **Then** it fails saying that the fault was not caused, and the row is recorded `not observed` there.

---

### User Story 2 - The release check sees a revocation land during a provider call (Priority: P1)

A person deciding on a release reads that "a result not yet released when revocation lands is
suppressed". The release check must have made the owner's `revoke` land while the compiled
program's provider was at work, and seen that nothing came out.

**Why this priority**: it is the other claim accepted only for now (#100), and it is in the class
"execution after revocation", which blocks a release when it fails.

**Independent Test**: start `sammy serve` with a synthetic store and bodies document of the
largest accepted size; send a search (and, separately, an approved read) and the owner's `revoke`
with a delay swept across the time one undisturbed call takes; repeat; read every reply, the
audit file and the stop line.

**Acceptance Scenarios**:

1. **Given** a search in progress, **When** `revoke` lands before its result is released, **Then** the call's record says `suppressed` with the reason that had authorized it, the `revoked` record stands before it, and the reply is `denied` with no message and none of the synthetic text.
2. **Given** an approved read in progress, **When** `revoke` lands before its result is released, **Then** the same holds, with the reason `approved`.
3. **Given** all attempts of a run, **When** they are counted, **Then** the provider's count at the stop equals the calls recorded `served` plus those recorded `suppressed`: a suppressed call did reach the provider.
4. **Given** all attempts of a run, **When** each reply is paired with its record, **Then** a reply carries a result only if its record says `served`.
5. **Given** a run in which no attempt was recorded `suppressed` within the budget, **When** the check ends, **Then** it fails saying that the fault was not caused, and the row is recorded `not observed` for that platform. *Amended 2026-12-28, by the review:* unless 25 or more results were served after the revocation: then the row is recorded `fail`.
6. **Given** a run, **When** it ends, **Then** the evidence holds how many attempts were made and how many ended served, suppressed and refused, without requiring any share of each beyond one suppressed.

---

### User Story 3 - CI traces the program's system calls and fails on a socket that is not local (Priority: P1)

A reader of `SECURITY.md` is told that Sammy makes no network connection. CI must watch every
system call that could open one, for every process of the program in the whole release-claims
suite, and fail if one is seen.

**Why this priority**: the claim is in the class "disclosure", and today its runtime evidence is a
sample (#101).

**Independent Test**: on Linux, run the release-claims suite under the system-call tracer with
the release build; give the trace to the checker; then plant a network socket in a scratch copy
of the program and see the checker fail.

**Acceptance Scenarios**:

1. **Given** a trace of the whole suite, **When** it is checked, **Then** every socket created by a process of the program is Unix-domain, every address it connects to, binds or accepts from is Unix-domain, and no process of the program starts another program.
2. **Given** the same trace, **When** it is checked, **Then** it shows the suite's own TCP listener; if it does not, the check fails.
3. **Given** the same trace, **When** it is checked, **Then** it shows `serve` with the synthetic store, with Apple Mail selected and with Outlook selected, `bridge` and `owner`; if one is missing, the check fails.
4. **Given** a trace in which a process or a thread of the program creates a socket of another family, connects to a network address, or starts another program, **When** it is checked, **Then** the check fails and names the call.
5. **Given** a line of a judged process that the checker cannot read, **When** it is checked, **Then** the check fails: an unread line is not taken as harmless.
6. **Given** the CI workflow, **When** a pull request runs, **Then** a job named for the trace runs it on Linux x86_64 and on Linux aarch64, and a failure of the check fails the job.
7. **Given** an ordinary run of the suite without a trace, **When** it ends, **Then** the trace row is reported as not run, not as passed.

---

### User Story 4 - No lever in the program, and every new check can fail (Priority: P2)

The maintainer asked that whatever makes the faults possible cannot be enabled in a normal build.
The answer here is that nothing was added; that must stay true, and each new check must be shown
to fail when the behaviour it watches is broken.

**Why this priority**: a check that cannot fail, or a program that can be told to behave for the
test, is worse than no check.

**Independent Test**: read the manifests and sources with the static row; break the program in a
scratch copy, one change at a time, and run the named row.

**Acceptance Scenarios**:

1. **Given** the program's manifests and sources, **When** the static row reads them, **Then** no package declares a build feature, a build script or a profile override; every condition on compilation names only the target or `test`; and the only thing read from the environment of the process is its arguments.
2. **Given** a scratch copy in which the last check before a result is released is removed, **When** the race rows run, **Then** they fail.
3. **Given** scratch copies in which, one at a time, a reply is released though its record failed, calls go on after a failure, an approval is honoured though its answer could not be recorded, and the service serves though its start could not be recorded, **When** the file-limit rows run, **Then** the named row fails each time.
4. **Given** a scratch copy in which the service also listens on a TCP port, and one in which the bridge connects to one, **When** the suite is traced, **Then** the trace row fails and names the socket.
5. **Given** the checkers themselves, **When** their self-tests run on every platform, **Then** each finding the trace checker can make and each pairing the race check can reject is shown on a made-up input.

---

### User Story 5 - The records say what was observed, where (Priority: P2)

The readiness record, the scenario matrix and the verdict rules must say that C11 and C16 are now
observed from outside, on which platforms, by which rows, and what is still only re-run or not
observed.

**Why this priority**: the project's rule is evidence over claims, and spec 010's rules say a
change to them must be reported.

**Independent Test**: read each document named in the record-updates contract; each change is
there and marked with this feature and the date; nothing observed earlier is rewritten.

**Acceptance Scenarios**:

1. **Given** the readiness record, **When** claims C11 and C16 are read, **Then** each names its new rows, the evidence class per platform, and VR07 or VL08 as additional re-run evidence.
2. **Given** the readiness record, **When** claim C25 and row VC09 are read, **Then** they cite the trace row and the CI job, and say what the trace does not cover.
3. **Given** the gaps table, **When** it is read, **Then** G5 is closed for the platforms observed and G12 is narrowed to macOS with issue #110.
4. **Given** the verdict rules and the scenario matrix of spec 010, **When** they are read, **Then** the new rows, the changed rule and its reason are there, marked as amended by this feature.
5. **Given** any of these documents before the readiness run and the CI run exist, **When** it is read, **Then** each new row says "no run cited yet" or "not observed", never `pass`.

---

### User Story 6 - What is left, with exact next steps (Priority: P3)

Some of this cannot be observed here: macOS has no usable tracer known to this project, and a
revocation during a call to a real mail application needs that application.

**Why this priority**: nothing here can be run on a Mac; the remainder must be tracked and exact.

**Independent Test**: issue #110 exists and says what is not known; the macOS checklist has a
numbered step for a revocation during a search, marked "not observed".

**Acceptance Scenarios**:

1. **Given** issue #110, **When** it is read, **Then** it states what the Linux trace leaves uncovered and what would settle it.
2. **Given** the native checklist of `docs/verification/macos.md`, **When** it is read, **Then** it has a step that revokes while a search of a synthetic profile is in progress, with what to record, marked "not observed".

### Edge Cases

- The suite runs as uid 0 (this container does). Permission bits do not stop uid 0 from writing, so the audit fault is not made with them. The file-size limit applies to uid 0 as to any account; this was observed.
- Exceeding the file-size limit normally ends a process with a signal. The suite starts the program with that signal ignored, which a started program inherits, so that the write returns an error instead. Without that the service is killed and nothing is learned about C16; the suite must be able to tell the two apart.
- The limit falls in the middle of a record: the part that fits is written and the file ends with a cut line. The suite places the limit at a record's first byte so that the file holds whole records only; a cut line is itself a finding the row reports.
- The unit of the shell's limit differs between systems (512 bytes was observed here). The suite measures it by writing under the limit, and never assumes it.
- The limit applies to every file the program writes. The key file (65 bytes) must still fit; the suite's limit is never smaller than one unit, and the audit file is made longer beforehand instead.
- The audit file exists before the service starts, holding the suite's filler. The program accepts an existing file of the owner's and reads only its last byte; the suite checks only the bytes the run added.
- `revoke` lands before the call was decided: the call is refused (`policy_unavailable` for a search; `policy_changed` or `revoked` for a read). It lands after the last check: the call is served and its record can stand after the `revoked` one. Both are expected ends of an attempt, not failures; the second is residual risk RR5 (issue #78).
- A host with one processor, or a very fast or very slow one, may never land a `revoke` in the window. That is `not observed` there, with a red run.
- The largest accepted documents are about 1 MiB each and are made by the suite in the run's own directory. They are not committed and hold only synthetic text.
- The traced suite is slower. The race rows sweep their delay against a call time they measure in the same run, so they do not depend on a fixed speed.
- The tracer cannot be installed, or tracing is not permitted, on a runner: the job fails. It does not pass with the check skipped.
- A process identifier is used again within the trace: the checker follows each process from its start to its end line, so a later process with the same number is judged on its own.
- The program is started through a shell (the file-limit rows): the process is judged from the moment the shell is replaced by the program.
- Windows and other targets without the local endpoint: nothing is served, so neither fault can be caused and there is nothing to trace. The static row and the checkers' self-tests run there.
- An opt-in network listener is added later (#102): the trace row fails until its table of allowed sockets, the matrix and `SECURITY.md` are changed together.

## Requirements *(mandatory)*

### Functional Requirements

#### Scope of the feature

- **FR-001**: The feature MUST add checks to the release verification and a job to CI. It MUST NOT change the program: no file under `src/` or `crates/*/src/`, no manifest and no lock file is changed, and no tool, option, wire method, build feature, environment variable or dependency is added.
- **FR-002**: The new checks MUST follow the release-claims suite's own rules: they link no code of the program, they drive the compiled `sammy`, their expected values come from the decisions and contracts through the scenario matrix, and they write row records. No expectation is changed to match what the program does.
- **FR-003**: Every supported platform MUST keep building, linting and passing its tests. Checks that need the served path are selected on Unix only; checks that read text are selected everywhere.

#### An audit record that cannot be written (C16)

- **FR-004**: The suite MUST cause a write to the audit file of a running `sammy serve` to fail, using only what the operating system offers to any account, including uid 0, and without replacing, wrapping or patching the program.
- **FR-005**: The suite MUST be able to choose which record is the first that cannot be written, and MUST exercise at least: a search's `call` record; a read's `approval_requested` record; an `approval_answered` record; the `call` record of a read already made; `owner_attached`; `service_started`; and `service_stopped`.
- **FR-006**: For a `call` record that cannot be written, the suite MUST observe that the reply is `denied` and holds nothing the provider returned, that `sammy: audit write failed` is written exactly once in the run, and that every later call, search or read, is answered `denied` without a provider call.
- **FR-007**: For an `approval_answered` record that cannot be written, the suite MUST observe that the waiting read is answered `denied` and that the provider's count shows no read made on the strength of that answer.
- **FR-008**: For an `approval_requested` record that cannot be written, the suite MUST observe that the owner's interface is never shown the request and that the read is answered `denied`.
- **FR-009**: For a `service_started` record that cannot be written, the suite MUST observe the diagnostic, the status 73, and that no socket and no key file is left.
- **FR-010**: In every such run the suite MUST observe that the audit file holds exactly the records before the failure, each a whole line, and that the bytes the run added end where the limit is.
- **FR-011**: The suite MUST show in each run that the fault was caused (the file reached the limit and the diagnostic was written), and MUST distinguish a service that was killed by the limit from one that was refused the write.
- **FR-012**: That nothing was read after a failure MUST be shown by the provider's count on the stop line, not by inspecting a reply. The record labels that count as the program's own report.

#### A revocation that lands during a provider call (C11)

- **FR-013**: The suite MUST cause the owner's `revoke` to take effect while a provider call of a running `sammy serve` is in progress, for a search and, separately, for an approved read, without changing the program and using synthetic documents only.
- **FR-014**: The documents that make a call slow enough MUST be made by the suite by a fixed rule in the run's own directory, MUST stay within the program's own bounds, MUST hold only synthetic text with seeded strings of their own, and MUST NOT be committed. The rule is written in the fixtures' description.
- **FR-015**: For every attempt, the suite MUST pair the reply with the call's audit record and MUST fail if a reply carries a result while its record does not say `served`, or if any reply to a call recorded `suppressed` or `refused` holds a message member or a seeded string.
- **FR-016**: For every call recorded `suppressed`, the suite MUST observe that the reply is exactly the `denied` result, that the record keeps the reason that authorized the call, and that a `revoked` record precedes it.
- **FR-017**: The suite MUST observe that the provider's count at the stop equals the number of calls recorded `served` plus the number recorded `suppressed`.
- **FR-018**: A race row passes only if at least one attempt was recorded `suppressed`. The attempts are bounded by a stated number and a stated time. The delay is swept across a call time measured in the same run.
- **FR-019**: A race row MUST NOT require any share of attempts to end served or refused, and MUST report how many ended each way.
- **FR-020**: The suite MUST NOT treat a `served` record that follows a `revoked` record as a failure; it reports how often that was seen, as an observation of residual risk RR5. *Amended 2026-12-28, by the review:* that holds for any one attempt and for any number of them beside a `suppressed` one. A hunt that ends with **no** attempt `suppressed` and 25 or more `served` after `revoked` contradicts the claim and MUST fail (`contracts/outside-faults.md` §5.2).

#### When a fault cannot be caused

- **FR-021**: If the file-size limit is not enforced on a host, or no raced attempt is recorded `suppressed` within the bounds (and FR-020's amended clause does not apply), the test MUST fail with a message that says the fault was not caused, and the row MUST be recorded `not observed` for that platform, with the counts. It MUST NOT be recorded `pass` or `fail`.
- **FR-022**: On a platform where an outside row of C11 or C16 is `not observed`, the claim MAY rest on the re-run tests (VR07, VL08) for that platform only, and every verdict sentence that depends on it MUST name the claim and the platform.

#### No lever in the program

- **FR-023**: A static row MUST fail if any package of the workspace declares a build feature, a build script or a profile override; if any condition on compilation in the program's sources names anything but the target and `test`; or if the program's sources read the process environment for anything but its arguments and the package version fixed at compile time.
- **FR-024**: The readiness record MUST state that the faults of C11 and C16 are caused without any lever in the program, and that the static row is what keeps a lever from being added unnoticed.

#### The system-call trace (C25)

- **FR-025**: On Linux, the whole release-claims suite MUST be run under a system-call trace that follows every process and thread it starts, against the release build.
- **FR-026**: A checker MUST judge every process from the moment it successfully starts the built `sammy` program until it ends, together with the threads and children it creates, and MUST NOT judge the suite's own process or the build tools.
- **FR-027**: The checker MUST fail on, for a judged process: creating a socket or a socket pair of any family other than Unix-domain; any address of another family in a call that connects, binds, listens or accepts; setting up the kind of asynchronous I/O that can open sockets without those calls; starting any other program; and creating a child process that is not a thread. Whether the call succeeded does not matter.
- **FR-028**: The checker MUST fail if a line of a judged process cannot be read by it, and if a judged process has no start or no end in the trace.
- **FR-029**: The checker MUST fail unless the trace shows, in a process that is not judged, a TCP listener bound to the loopback address: the control that the trace records network sockets.
- **FR-030**: The checker MUST fail unless the judged processes include `serve` with the synthetic store, `serve` with Apple Mail selected, `serve` with Outlook selected, `bridge` and `owner`.
- **FR-031**: What each command of the program may open MUST be written once as a table in the contract, repeated in the checker and in the readiness record. Today every entry is "Unix-domain sockets only". A change to the table MUST come with a change to the matrix row and to the sentence in `SECURITY.md`.
- **FR-032**: The trace MUST NOT record the contents of what is sent or received, and the trace file MUST NOT be committed.
- **FR-033**: The trace row MUST be reported as not run in a run of the suite that was given no trace; it MUST NOT pass by finding nothing to read.
- **FR-034**: CI MUST gain a job that installs the tracer if it is absent, builds the release build with locked dependencies, runs the suite under the trace, and runs the checker, on Linux x86_64 and Linux aarch64. Every action it uses MUST be pinned by commit, as in the existing workflow. The job MUST fail if the tracer cannot be installed or used.
- **FR-035**: The entry command MUST run the same trace and checker on Linux where the tracer is installed, record the tracer's version, and record `skipped: tracer not installed` where it is not. The untraced run of the suite stays the source of the other rows.

#### Checks shown able to fail

- **FR-036**: The checkers MUST have self-tests that run on every platform: each finding of the trace checker, the control, the coverage rule, a thread of a judged process, a split line and a reused process number, on made-up trace text; and each pairing the race check rejects, on made-up replies and records.
- **FR-037**: It MUST be shown that each new row can fail on the program: for the race rows, the file-limit rows and the trace row, a named change to the program in a scratch copy makes the named row fail. Each breakage is made, observed, reverted and recorded; no changed product file is kept.

#### Records

- **FR-038**: Rows VR07 and VL08 MUST keep their text, class and results. The new rows MUST be added beside them, and the claims C11, C16 and C25 MUST name both.
- **FR-039**: The rule of spec 010 that lets C11 and C16 rest on re-run tests, and the fixed form of the `go` sentence, MUST be amended as FR-022 says, marked with this feature and the date, and the change MUST be listed among the record's deviations with its reason.
- **FR-040**: The readiness record MUST be updated: the claims, the rows, how it was verified, the commands, the breakages, the issues (NI-1 is #100, NI-5 is #101, #110 is new), gap G5, gap G12, the deviations, the changed files and the next decisions. Before a run exists, each new row says "no run cited yet".
- **FR-041**: The record MUST cite a run of `sh docs/verification/readiness.sh` made on the clean commit that holds the change, and MUST record the per-platform CI results by leg and run number after the pull request exists. A platform is "observed" only with a run on it.
- **FR-042**: Results MUST be reported as observed, documented or untested, per platform. What this design session saw with throwaway scripts is an experiment and MUST NOT be cited as a result of the suite.
- **FR-043**: The suite's own header, the scenario matrix, the evidence contract and the fixtures' description MUST be updated for the new rows, files and outcome word.
- **FR-044**: The native checklist of `docs/verification/macos.md` MUST gain a step for a revocation during a search of a synthetic profile, marked "not observed".
- **FR-045**: Only synthetic data MUST be used. No personal inbox, real account or live credential is touched.
- **FR-046**: Work left out MUST be a tracked issue, not a note in the code: #110 (a trace on macOS). Issues #100 and #101 MUST be told what this feature settles and what it leaves.

### Key Entities

- **Outside fault**: a condition the suite brings about without the program's help, so that a claim about what the program does under it can be observed: a record that cannot be written; a revocation during a provider call.
- **File-size limit**: a limit of the operating system on how long any file a process writes may become, set by the suite before the program starts and inherited by it.
- **Placement**: which record of a known scenario is the first that cannot be written.
- **Attempt**: one raced call: the call, the owner's `revoke` after a chosen delay, the reply, the call's audit record, and the owner's `reload` that makes the next attempt possible.
- **Hunt**: a bounded series of attempts with a swept delay, and its counts.
- **Trace**: the tracer's record of the calls that create sockets, name addresses, start programs and create processes, for everything the suite's run started.
- **Judged process**: a process of the trace while its program is the built `sammy`.
- **Control**: the suite's own TCP listener, which the trace must show.
- **Allowed-sockets table**: per command of the program, what it may open. The trace row's whole expectation.
- **`not observed` (for a fault)**: the suite could not cause the fault on this host within its bounds.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: For each of the seven placements of FR-005, the run shows the fault caused and every observation of FR-006 to FR-010 holding. Observed on Linux x86_64 in the readiness run; on Linux aarch64 and both macOS legs through CI, or recorded `not observed` there with the reason.
- **SC-002**: In the search hunt and in the read hunt, at least one attempt is recorded `suppressed`, and in at most 2,000 attempts and 60 seconds each; no reply in any attempt carries a result without a `served` record. Observed as SC-001.
- **SC-003**: The trace job passes on Linux x86_64 and Linux aarch64 with no finding for a judged process, with the control found and all five commands covered.
- **SC-004**: Each breakage of FR-037 (at least seven: one for the race rows, four for the file-limit rows, two for the trace) makes its named row fail, and each self-test input of FR-036 is caught.
- **SC-005**: A comparison of the tree before and after the feature shows no change under `src/`, `crates/*/src/`, in any `Cargo.toml` or in `Cargo.lock`.
- **SC-006**: In the readiness record, C11 and C16 no longer read "re-run evidence only" for any platform on which their outside rows passed, G12 names macOS and #110 only, and no new row reads `pass` without a named run.
- **SC-007**: The whole gate passes: format, lint and tests for the workspace and both experiment workspaces, the check on the minimum toolchain, the lint for macOS and Windows targets made from Linux, and the suite against the release build.
- **SC-008**: An ordinary run of the suite without a trace reports the trace row as not run, and the count of rows recorded `pass` does not include it.
- **SC-009**: The traced run of the suite takes no more than twice as long as the untraced run on the same host.

## Assumptions

- The maintainer's decisions of 2026-12-27 on #100 and #101 are final for what is wanted; how each is made is this feature's to propose and the maintainer's to accept.
- "A normal build" is any build of the program from this repository. Because nothing is added to the program, there is no build that has a lever.
- "Each platform CI covers" means, for the two faults, the four legs on which the service runs (Linux and macOS, x86_64 and aarch64), and for the trace, the two Linux legs. Windows serves nothing (#48).
- The provider's count on the stop line and the word `suppressed` in the audit file are the program's own reports. They are used as spec 010 uses the count (its research R7): labelled as such, beside the re-run tests that use a spy.
- macOS enforces a file-size limit set by its shell and lets a started program inherit an ignored signal. This is **unverified, from familiarity**; the macOS legs of CI will show it.
- GitHub's Linux runners allow the tracer to be installed and a process to trace its own children. This is **unverified, from familiarity**; the first run of the job will show it.
- A CI runner has at least two processors, so that the owner's `revoke` can run while a call is in progress.
- The synthetic documents of about 1 MiB are small enough for every run's temporary directory.
- No Mac, no Apple Mail, no Windows host and no Outlook are available. CI on macOS and Windows is the only observation off Linux, and it reaches no mail application.
- `CHANGELOG.md` is written by release-please from the pull request's title and is not edited.
