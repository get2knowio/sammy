# Data Model: Independent Safety Checks

**Feature**: `specs/013-independent-safety-checks` | **Spec**: [spec.md](./spec.md) | **Contracts**: [contracts/](./contracts/)

Nothing is stored by the program for this feature, and the program has no new value. Everything
here belongs to the release-claims suite, to its evidence directory, or to CI.

## 1. Where each value lives

| Value | Lives in | Made by | Read by |
| --- | --- | --- | --- |
| The unit of the shell's file-size limit | memory of the suite, once per run | a probe through `/bin/sh` | the placement arithmetic |
| A scenario's record lengths | memory of one test | an unlimited run of the scenario | the placement arithmetic |
| The filler | the first line of `<run dir>/a` | the suite, before the service starts | nobody; skipped by the audit checks |
| The generated store and bodies | `<run dir>/big-store.json`, `<run dir>/big-bodies.json` | the suite, by the rule of outside-faults.md §3 | `sammy serve`, once, at start |
| An attempt | memory of a hunt | the hunt | the pairing check |
| The trace | `<evidence>/trace-raw.txt` or `$RUNNER_TEMP/sammy-trace.txt` | `strace` | row VC11 |
| The trace's path | the environment variable `SAMMY_READINESS_TRACE`, **of the suite**, not of the program | the trace job; the entry command | row VC11 |
| The allowed-sockets table | network-trace.md §3; one constant in `tests/readiness/trace.rs`; the readiness record, C25 | this feature | VC11; a reader |

`SAMMY_READINESS_TRACE` and `SAMMY_READINESS_OUT` are read by the test binary. The program reads
no environment variable, and row VC10 keeps it so.

## 2. Entities (suite)

| Entity | Fields | Rules |
| --- | --- | --- |
| `Limit` | `unit: u64` (bytes), `units: u64` | `units ≥ 1`; `unit` measured, never assumed; absent when the host does not enforce the limit |
| `Placement` | `scenario` (SA or SB), `k` (1-based record), `lengths: Vec<u64>` | `limit > Σ lengths[..k−1]`; filler length = `limit − Σ lengths[..k−1]`, at least 1 and ending in a line feed |
| `Caused` | `exited: bool`, `file_len: u64`, `diagnostic: bool` | the fault was caused iff exited (not signalled), `file_len == limit`, and the diagnostic was seen |
| `Attempt` | `delay_us`, `reply: String`, `record: Value` (the call's audit record), `revoked_before: bool` | the *n*-th reply pairs with the *n*-th `call` record of the hunt |
| `Hunt` | `attempts`, `suppressed`, `served`, `refused`, `served_after_revoked`, `t_us`, `seconds`, `count` (from the stop line) | bounds: 25 suppressed, 2,000 attempts, 60 s; none suppressed and 25 served after revoked is a failure; `count == served + suppressed + 3` |
| `End` | `Pass`, `Fail(String)`, `NotCaused(String)` | outside-faults.md §5.2; `NotCaused` fails the test and writes `not observed` |
| `Traced` (per process number) | `program: Option<PathBuf>`, `words: Vec<String>`, `judged: bool`, `unfinished: Option<String>`, `ended: bool` | judged iff `program` is the program under test; inherited on creation; reset when the number ends |
| `Finding` | `key` (F1 to F8), `number`, `line` | network-trace.md §4 |
| `Summary` | judged by command; sockets and addresses by family; control lines; findings | written to `trace.txt` |

## 3. Row records (`rows.tsv`)

| Value | Written by | Meaning |
| --- | --- | --- |
| `pass` | every row, as today | every check of the row held |
| `fail` | every row, as today | a check did not hold |
| `not observed` | VR10, VR11, VL11, VL12, VL13 only | the row could not cause its fault here; **the test failed**; no evidence for the claim on this platform |

The guard that writes a row's record when a test ends (`tests/readiness/evidence.rs`) gains a way
for a test to declare the third ending before it fails. No other row may use it; VX05 holds a
case for the declaration.

## 4. Evidence files added

| File | Lines | Holds synthetic or run data only |
| --- | --- | --- |
| `faults.tsv` | one per placement run | yes: numbers and the owner's answer line |
| `race.tsv` | one per hunt | yes: counts, a time and two lengths |
| `traced.txt` | the traced run's output | yes |
| `traced/` | the traced run's own evidence | yes |
| `trace-raw.txt` | the trace | paths of run directories and argument words; **no payload**; never committed |
| `trace-check.txt`, `trace.txt` | VC11's output and its summary | yes |

## 5. State of a row over a run

```text
(VR10, VR11)  start → documents made → T measured → attempts … → stop → pair
                 pair → Pass | Fail | NotCaused
(VL11–VL13)   probe unit → (no limit here → NotCaused)
                 → measure scenario → for each placement: fill, start limited, drive, stop
                 → caused? no → NotCaused ; yes → expectations → Pass | Fail
(VC11)        no SAMMY_READINESS_TRACE → Fail ("no trace given")
                 → read → findings, control, coverage → Pass | Fail
```

## 6. What does not change

The program's sources, manifests, lock file, options, wire protocol, audit record, fixtures under
`fixtures/`, and every existing row's expectation.
