# Contract: document corrections

**Feature**: `specs/012-http-access` | **Spec**: FR-027a, FR-052, FR-054, FR-055, FR-061, FR-063

## 1. Sentences that change

| File | Today | After |
| --- | --- | --- |
| `SECURITY.md`, "Where secrets and credentials live" | "Sammy stores no credentials. It holds no mail password, token or key, and makes no network connection." | Per program: `sammy serve`, `sammy bridge` and `sammy owner` hold no mail password and make no network connection. With HTTP access on, the service keeps a hash of each client token in an owner-only file, and a separate program, `sammy-http`, listens on a loopback address the owner gives and connects nowhere but to the service. |
| `SECURITY.md` | — | a new section, "HTTP access": who it serves and who it does not (FR-054); the token travels unencrypted on loopback and the private network must encrypt between devices (FR-013); the five statements of FR-027a; what is not noticed (FR-039); the limits; the dependency cost in the words of C46 |
| `README.md`, the line about a public listening port | "The laptop needs no public listening port…" | unchanged, and one sentence added: HTTP access is opt-in, loopback only, and not needed for local use |
| `README.md` | — | a section "HTTP access (opt-in)": the two commands, registering a client, the five statements, the limits table, "not observed with any real agent" |
| `AGENTS.md` | statements about no network and no dependency beyond two | per program; `http/` named as the one place where network code and the SDK may be; its gates |
| policy file documentation | — | the `remote` member and the five statements |
| `docs/verification/readiness.md` | C25 | reworded; C42 to C47 and rows VH01 to VH08 added |
| `tests/release_claims.rs`, expected usage line | the line without the option | the line with `[--http-endpoint <path>]`; recorded here as a changed assertion (FR-061): the line is pinned once in `tests/readiness/expect.rs` (`USAGE`), which VO01/VF01, VB02 and VI09/VB03 compare with. Made in PR 1 |
| `tests/executable.rs` X01 | the usage line without the option | the line with it. Made in PR 1 |
| `tests/owner_console.rs` OC13 | the console's `help` text | the same with the three `client` commands. Made in PR 1 |
| `tests/harness/mod.rs`, `abandoned_means_caller_gone` | `abandoned` if and only if `caller_gone` | or `client_revoked` on a `call` record of a `remote-` caller. Made in PR 1 |
| `tests/independence.rs`, `only_the_endpoint_declares_a_caller_verified` | `local_endpoint` only in `endpoint/` | exactly one `local_endpoint` and one `remote_endpoint`, both in `endpoint/mod.rs` (FR-075); lines that are only comments are not counted, because the module's documentation names the function. Made in PR 1 |

In PR 1 the README and SECURITY.md say that the service can accept remote callers through a
private socket and that **no HTTP program exists yet**. PR 2 replaces that sentence.

## 2. The constitution

Not amended. The pull request says: "the device MUST NOT need a public listening port" stays
true: the listener is opt-in, on loopback only, and not needed for local use (FR-055).

## 3. Issues told (FR-063)

A comment on each of #102, #90, #9, #36, #53, #106, #107, #101 saying what this feature settles
and what it leaves, by REST, after PR 2 is open. #27 is told that the remote repeat is refused.
`CHANGELOG.md` is not edited.
