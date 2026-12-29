# Contract: release verification

**Feature**: `specs/012-http-access` | **Spec**: FR-052, FR-053, SC-009, SC-011, SC-012, SC-017

## 1. The claims, program by program

| Claim | Statement after this feature | Rows |
| --- | --- | --- |
| C25 (reworded) | `sammy serve`, `sammy bridge` and `sammy owner` store no mail credential, open no socket of the network and make no network connection, with or without `--http-endpoint` | VC05, VC09 unchanged; VH01, VH08 |
| C42 (new) | `sammy-http` listens on the one loopback address the owner gives and on nothing else, connects only to the service's Unix socket, and resolves no name | VH02 to VH05 |
| C43 (new) | No request is served without a registered client's token, and none that carries `Origin` | VH06, VH07 |
| C44 (new) | With HTTP access on, the service keeps a SHA-256 hash of each client token in an owner-only file; no token is stored | CT02, CT08 |
| C45 (new) | A remote caller is decided by the remote rules only; with none, everything is denied | PR01, PR06 |
| C46 (disclaimed) | The HTTP program's 95 dependencies are not audited; 56 of them contain the word `unsafe` | Doc |
| C47 (disclaimed) | No real agent, private network or second device has been observed | Doc; quickstart.md checklist |

## 2. Rows

| Row | What | How | Where |
| --- | --- | --- | --- |
| VH01 | the root sources still name no network (VC05's rule, unchanged), and `LOCKED` is the 16 it was plus the nine of `sha2` (amended 2026-12-29, the maintainer's choice) | the existing test, its list edited for those nine only | `tests/release_claims.rs` |
| VH02 | `http/src` names no outward connection: `connect(` only on a Unix stream, no `lookup_host`, `ToSocketAddrs`, `UdpSocket`, `TcpStream::connect`, `reqwest`, `process`, `include!`, `unsafe` | a scan of `http/src`, with its own list of spellings it must catch | `tests/release_claims.rs` |
| VH03 | network names occur in `http/src` and in no other source of the repository outside `experiments/` | the same scan | `tests/release_claims.rs` |
| VH04 | the running `sammy-http` holds one listening TCP socket, at the address given, and no other socket of the network, at each step of a run with every kind of call | Linux: the process's socket table, as VC09 | `http/tests/sockets.rs` |
| VH05 | it made no outward connection | Linux: no connected TCP or UDP socket in any sample but accepted ones from loopback; under spec 013, the trace | `http/tests/sockets.rs` |
| VH06 | a request without a token, with an unknown one, with two → 401, provider count 0 | executable | `http/tests/credentials.rs` |
| VH07 | a request with `Origin` → 403, provider count 0 | executable | `http/tests/browser.rs` |
| VH08 | with `--http-endpoint`, the service's sockets are all `AF_UNIX`; without it there is no second socket | Linux: VC09's sampling, one more run | `tests/release_claims.rs` |

The two-`PROGRAM`-constants rule gains `http/src` in what it scans; the count there is zero.
The usage-line rows VO01 and VF01 expect the new line (plan.md, Packaging); the change is listed
in document-corrections.md.

## 3. Labels

VH04, VH05 and VH08 are **Linux only**, as VC09 is. On macOS they are "not observed"; the
static rows VH02 and VH03 are the evidence there. On Windows nothing listens: CL06.

## 4. Spec 013 (`013-independent-safety-checks`, not merged)

Its allowed-sockets table has one line per command of `sammy`, all `AF_UNIX`, and judges only the
program `sammy`. The line this feature needs:

| Program | May create | May name in an address |
| --- | --- | --- |
| `sammy-http` | `AF_UNIX` stream; one `AF_INET` or `AF_INET6` stream | `AF_UNIX`; its own listen address in `bind`; a loopback peer in `accept`. A `connect` or `sendto` naming any family but `AF_UNIX` is a finding |

- **013 first**: this feature adds the line, makes the checker judge `sammy-http` by its path,
  adds a trace case for it, and changes VC11, VC05's sentence and SECURITY.md in one commit, as
  013's contract asks. The three lines for `serve`, `bridge`, `owner` do not change, so 013's
  row does not fail on this feature's service half.
- **012 first**: VH04 and VH05 stand alone. 013's branch is told (a task) to add the line and
  the case when it rebases.

## 5. Privacy row (SC-011)

After the whole `http/` suite and the root suite: a search of the audit files, both programs'
stderr and the test output for every token issued, every 8-character piece of one, and the seeded
synthetic secrets. Zero findings. `http/tests/privacy.rs` and `tests/clients.rs`.

## 6. The record

`docs/verification/http-access.md`: what was run, where, with which commit; the parity counts
(38 cases, 21 refused kinds, 6 listed differences); each limit and its test; the package count;
what is observed, documented, unverified, per platform; the manual checklist with every step
"not observed". `docs/verification/readiness.md` gains the claims and rows above.
