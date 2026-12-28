# Contract: the two commands and the endpoint

**Feature**: `specs/005-local-mcp-search` | **Spec**: [../spec.md](../spec.md) FR-006 to FR-014, FR-025 | **Research**: R1 to R3, R8, R14, R15

## 1. Commands

```text
sammy serve --endpoint <path> --policy <file> --store <file> --device <id> [--exit-when-stdin-closes]
sammy bridge --endpoint <path>
```

- The first argument is the command. Options follow in any order; each takes the next argument
  as its value and may appear at most once.
- For `serve`, the first four options are required. For `bridge`, `--endpoint` is required and
  is the only option.
- Anything else is a usage error: no command, an unknown command, an unknown option, a missing
  value, a repeated option, a required option absent, or a stray argument.
- Neither command reads an environment variable, a configuration file or a default location.
  Neither prompts.
- Arguments are taken as the operating system gives them (`std::env::args_os`); a path need not
  be UTF-8. `--device` must be valid as `DeviceId::parse` defines it, else a usage error.

There is no other command. In particular there is none that serves MCP on the executable's own
standard streams, none that changes a policy and none that stops a running service.

## 2. Exit statuses

| Status | Meaning | Command |
| --- | --- | --- |
| 0 | Orderly end: `serve` stopped by `--exit-when-stdin-closes`; `bridge` after the client closed its end and every reply was delivered | both |
| 64 | Usage error | both |
| 65 | The policy or the store was refused | `serve` |
| 66 | The policy or the store file could not be read, or is larger than 1 MiB | `serve` |
| 69 | Unsupported on this platform | both |
| 73 | The endpoint could not be created, already exists, or is not restricted | `serve` |
| 74 | The service could not be reached, or the connection to it ended while the client's end was open | `bridge` |

## 3. Diagnostics

Everything either command writes to standard error is one of these lines, each ended by a line
feed. `serve` writes nothing to standard output, ever. `bridge` writes to standard output only
the bytes the service sent.

| Line | When |
| --- | --- |
| `sammy: usage: sammy serve --endpoint <path> --policy <file> --store <file> --device <id> [--exit-when-stdin-closes] \| sammy bridge --endpoint <path>` | status 64 (the `\|` is a plain `|` in the output) |
| `sammy: policy file cannot be read` | status 66 |
| `sammy: store file cannot be read` | status 66 |
| `sammy: policy refused: <defect> at <position>` | status 65; `<defect>` and `<position>` are those of the `policy_file::LoadError`, a defect name and a position and no text of the document (spec 004). Corrected at implementation: the error's own `Display` begins `invalid policy document:` or `invalid policy:`, so the line is composed from the two values |
| `sammy: store refused: <defect> at <position>` | status 65; the `Display` of `store_file::StoreFileError`, under the same rule (memory-provider.md §4) |
| `sammy: unsupported on this platform` | status 69 |
| `sammy: endpoint path exists` | status 73 |
| `sammy: endpoint not restricted` | status 73 |
| `sammy: endpoint cannot be created` | status 73 |
| `sammy: serving` | once, after the endpoint is bound, restricted and checked, before the first connection is accepted |
| `sammy: call outcome=<class>` | once per `tools/call` that reached the service (a reply T1 to T9 of mcp-surface.md; not a call refused earlier as E2, E4 or E6), after its reply was written; `<class>` is one of `served`, `unknown_tool`, `invalid_request`, `denied`, `unsupported`, `permission_required`, `unknown_mailbox`, `unavailable`, `provider_failure` |
| `sammy: stopped provider_calls=<n>` | once, on an orderly stop; `<n>` is `MemoryProvider::calls()` in decimal |
| `sammy: service not reachable` | `bridge`, status 74, before anything was forwarded |
| `sammy: service connection closed` | `bridge`, status 74, when the service's end closed first |

No line carries a path, an argument, a caller, a field name, a reason code, a rule identifier or
a time. A diagnostic that cannot be written is dropped; it never becomes a panic.

These lines are not the audit record (SP-006) and nothing keeps them.

## 4. `serve`: start-up order

Each step either succeeds or ends the service with the diagnostic and status shown. Nothing is
opened before the documents are accepted.

1. Parse the arguments (64).
2. On a target without `cfg(unix)`: `sammy: unsupported on this platform` (69). Nothing below
   exists in that build.
3. Read the policy file, at most 1 MiB (66); `policy_file::load` (65).
4. Read the store file, at most 1 MiB (66); `store_file::load` (65).
5. Build `Engine::new(device, policy)`, `MemoryProvider::new(store)` and the `Service`.
6. Open the endpoint (§5) (73).
7. Write `sammy: serving`; accept connections (§6).
8. With `--exit-when-stdin-closes`: when standard input reaches its end, stop accepting, remove
   the socket file, write `sammy: stopped provider_calls=<n>` and exit 0. Connections still open
   end with the process. Without the flag the service runs until it is killed, and then leaves
   its socket file behind.

The service never replaces its policy or its store while it runs.

## 5. The endpoint (`cfg(unix)`)

A Unix domain socket at the given path. `P` is the path's parent directory.

| Step | Action | On failure |
| --- | --- | --- |
| 1 | If `P` does not exist, create it (that one level) with mode `0700` | `endpoint cannot be created` |
| 2 | Read `P` without following a symbolic link: it must be a directory with `mode & 0o077 == 0` | `endpoint not restricted` |
| 3 | The path must not exist (read without following a link) | `endpoint path exists` |
| 4 | Bind the listener at the path | `endpoint cannot be created` (also: the path is too long for a socket address) |
| 5 | Set the socket's mode to `0600` | remove the socket; `endpoint not restricted` |
| 6 | Read both again: the path is a socket with `mode & 0o077 == 0`; `P` still passes step 2; the socket's owner equals `P`'s owner | remove the socket; `endpoint not restricted` |

The service never removes or replaces a path it did not create, and never changes the mode of
`P` if `P` existed.

What this establishes and what it does not: research R2. In one line: the modes and ownership
are checked on every start; that another account is refused is the operating system's part and
is not observed by an automated check (issue #4).

## 6. Connections

- Every accepted connection is a verified local caller:
  `Caller::Verified(VerifiedCaller::local_endpoint())`. This is the only place outside tests that
  constructs one.
- Each connection has its own thread and is served until its peer closes its writing end; the
  replies already due are written, then the connection is closed. *Amended by spec 011 (2026-12-27): a request that is still
  waiting for the owner when the peer's writing end closes is closed by the service and its reply,
  `denied`, is one of those due ([spec 011](../../011-no-orphaned-work/)).*
- At most 16 connections are served at once. A connection accepted beyond that is closed without
  a reply.
- Lines are read and answered as [mcp-surface.md](./mcp-surface.md) says. A failed write ends
  that connection only.
- The endpoint has no other protocol and no other method: nothing reads or changes the policy,
  approves, grants or stops.

## 7. `bridge`

1. Parse the arguments (64). On a target without `cfg(unix)`:
   `sammy: unsupported on this platform` (69).
2. Connect to the socket at the path. On failure: `sammy: service not reachable` (74). The
   bridge does not create a directory, does not start a service and does not retry.
3. Copy standard input to the socket and the socket to standard output, byte for byte, flushing
   standard output after each read. It does not look for line breaks, parse, buffer a whole
   message, or add or drop a byte.
4. When standard input ends, shut down the socket's writing half and go on copying replies until
   the socket's end; then exit 0. *Amended by spec 011 (2026-12-27): the bridge is unchanged, but the service now takes this
   shutdown to mean that the caller has gone, so a request still waiting for the owner at that
   moment is closed. A client that wants the answer keeps its input open ([spec 011](../../011-no-orphaned-work/)).*
5. If the socket ends or fails while standard input is still open:
   `sammy: service connection closed` (74).

What the bridge's source may name is checked by `tests/independence.rs`: no `serde`, no
`sammy_core`, no `sammy_mail_memory`, no `crate::mcp`, `crate::service`, `crate::policy_file` or
`crate::store_file`, and no process spawning.

## 8. Platforms

| Target | `serve`, `bridge` | Everything else |
| --- | --- | --- |
| `cfg(unix)`: the Linux and macOS legs | as above | built and tested |
| otherwise: the Windows legs | `sammy: unsupported on this platform`, status 69, nothing served | built and tested in process: the core, the provider, `mcp::Server::handle_line`, both loaders |

The split is made by `#[cfg(unix)]` and `#[cfg(not(unix))]` on the two modules under
`src/endpoint/` and nowhere else in `src/`.
