# Sammy

<!-- Badges -->
[![CI](https://github.com/get2knowio/sammy/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/get2knowio/sammy/actions/workflows/ci.yml)
[![Security policy](https://img.shields.io/badge/security-policy-blue)](SECURITY.md)
[![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-blue)](LICENSE)
<!-- /Badges -->

> **Status:** early. A local MCP server with two tools, `mail.search` and
> `mail.read`, over **synthetic mail** held in memory, on Linux and macOS
> ([try it](#try-it)). The owner can approve or deny each read at a terminal,
> revoke access, and read a local audit log
> ([evidence](docs/verification/approvals.md)). An Apple Mail adapter for
> `mail.search` (`serve --apple-mail`, macOS) is built and tested against a
> stand-in, and is **unverified**: it has never been run against Apple Mail
> ([evidence](docs/verification/macos.md)). A classic Outlook adapter for
> `mail.search` (`serve --outlook <profile>`) is built and tested against a
> stand-in, and is **unverified**: it has never been run against Outlook
> ([evidence](docs/verification/windows.md)). The served path is unsupported on
> Windows ([#48](https://github.com/get2knowio/sammy/issues/48)), so no agent can
> reach Outlook through Sammy. No real MCP client has been run against it, only
> the repository's own probe. The design decisions
> (`docs/decisions/`) await the maintainer's acceptance. An
> [example owner policy](fixtures/policy/README.md) and its tests
> ([evidence](docs/verification/policy.md)) are included.

Sammy is a local [MCP](https://modelcontextprotocol.io/specification/) server
written in Rust. It lets you choose which actions an AI agent can take on your
computer. The same tools and permission rules travel across operating systems,
while native adapters handle the work on each machine.

> *"Find the last five receipts in my personal inbox. Ask before opening any
> message. Never send mail."*
>
> The agent calls the same tools on macOS and Windows. Sammy checks each
> request, chooses the configured mail app, and returns only the fields you
> allowed.

## Try it

On Linux or macOS, from a checkout, with nothing but the Rust toolchain:

```bash
# the owner starts the service, which makes every decision
sammy serve --endpoint <path> --policy <file> (--store <file> [--bodies <file>] | --apple-mail | --outlook <profile>) \
            --device <id> --audit <file> [--control <path>] [--approval-wait <seconds>] \
            [--http-endpoint <path>]

# what an MCP client launches over stdio: it copies bytes and decides nothing
sammy bridge --endpoint <path>

# the owner's interface, on a terminal: approve, deny, revoke, reload
sammy owner --control <path>
```

The [quickstart](specs/006-approvals-revocation-audit/quickstart.md) gives the
exact commands with the fixtures: an approved read, a denial, a timeout, a
revocation and the audit log. The policy, the store and the bodies are files the
owner names on the service's command line; a client passes only the endpoint's
path. `mail.read` waits for the owner (45 s unless `--approval-wait` says
otherwise) and is denied when nobody can answer. One approval releases one body,
once. Approval cannot be given through MCP or by any argument a client sends.

A waiting request whose caller has gone is closed: it leaves your list and can no
longer be approved, and nothing is read. A caller has gone when its connection's
input has ended, so a client must keep its input open while it waits: a read that
needs approval and is piped in as `printf … | sammy bridge` is denied. There is a
last check after your approval; a caller that leaves after it still has the
message read once. A caller cannot cancel one request and stay connected
([#106](https://github.com/get2knowio/sammy/issues/106)).

The owner's commands:

| Command | Effect |
| --- | --- |
| `list` | Show the requests that are waiting |
| `approve a-N` | Release that one request's message body |
| `deny a-N` | Refuse it |
| `revoke` | Withdraw every permission at once; both tools disappear |
| `reload` | Read the policy file again and install it |
| `scope` | Show the [owner scope](#what-the-owner-controls) in force and how many items it holds in each bound mailbox |
| `client add <name> [expires=<days>]` | Register a remote client and show its token, once; with `expires=` (1 to 3650) the token ends after that many days |
| `client list` | Show the remote clients: when each was registered, when its token ends (or `never`), and when it was last used since the service started |
| `client revoke <name>` | Take a client's token out of use and close its waiting requests |
| `quit` | Leave; waiting requests are refused |

A result that was already returned to a client is not recalled by a later
`revoke`. The same holds for a caller that leaves after the last check: the
message is read and the audit log says `served`.

**Apple Mail (unverified).** With `--apple-mail` in place of `--store`,
`mail.search` asks Apple Mail through `/usr/bin/osascript` and one fixed,
read-only script, over the account and mailbox your policy binds to the alias.
`mail.read` is unsupported. It has never been run against Apple Mail; try it
only with a test profile that holds synthetic mail, following
[the checklist](docs/verification/macos.md). On Linux the service starts and
answers `unsupported`. The script has a 30 second limit of its own and asks
Mail nothing further once it has passed; this too has not been observed against
Mail, and it does not end a single request that Mail never answers.

**Classic Outlook (unverified).** With `--outlook <profile>` in place of
`--store`, `mail.search` asks the running classic Outlook, through Windows
PowerShell and one fixed, read-only script, for the headers of the one store and
folder your policy binds to the alias, in the named profile. `mail.read` is
unsupported. It has never been run against Outlook, and it **cannot be reached**:
the served path is unsupported on Windows
([#48](https://github.com/get2knowio/sammy/issues/48)). Off Windows the service
starts and answers `unsupported`. See
[the record and checklist](docs/verification/windows.md).

**The audit log.** `--audit` is required. The service appends one JSON line per
call and per owner action, and refuses calls it cannot record. The file is
created readable and writable by the owner's account only, and the service
refuses a file that others can access. A request dropped because its caller left
is recorded as `abandoned`. `served` means the core released the answer towards
the caller's connection, not that anyone received it. The log holds no message content, sender,
subject, search term, message identifier or client name. It is **not rotated**
and **not tamper-evident**: any process running as the owner's account can edit
or remove it.

The service restricts its sockets to the owner's account and checks the modes
before it serves anything; that another account is refused by the operating
system is not checked automatically
([#4](https://github.com/get2knowio/sammy/issues/4)). The owner's socket also
needs a key written beside it for that run, which a process running as the
owner's account can read. On Windows all three commands report that they are
unsupported.

## HTTP access (opt-in)

An agent that cannot start a local program can reach the same two tools over HTTP, through a
separate program, [`sammy-http`](http/README.md). Nothing listens unless the owner turns it on: the
service takes `--http-endpoint <path>` (which needs `--control`), and the owner starts the program,
which listens **on a loopback address only** and speaks plain HTTP. It is not needed for local use.

```bash
cargo build --locked --manifest-path http/Cargo.toml        # Rust 1.89 or later
sammy serve … --control run/c --http-endpoint run/h
http/target/debug/sammy-http --listen 127.0.0.1:8732 --service run/h
sammy owner --control run/c      # then: client add laptop-agent   (the token is shown once)
```

Only agents on the owner's own machines are served, directly or through a forwarder the owner runs
on a private network. An agent hosted in a vendor's data centre is not. **It has been tested here
on loopback, with synthetic mail and the official SDK's client only: not with any real agent
product, private network or second device**
([#119](https://github.com/get2knowio/sammy/issues/119),
[record](docs/verification/http-access.md)).

A remote caller is decided by the `remote` rules of the policy file and by no other
([how to write them](fixtures/policy/README.md#rules-for-remote-callers-remote-spec-012)):

1. The remote profile is empty and denies everything until the owner writes a rule there.
2. "Ask" keeps the owner in the decision for each read.
3. "Allow" for `mail.read` there sends message bodies to whoever presents that client's token,
   with nobody asked and nothing shown at the device.
4. A token does not expire unless the owner asks when adding the client
   (`client add <name> expires=<days>`). Without that, an "allow" rule goes on working, with
   nobody there, for as long as the client is registered.
5. Revoking the client is how to stop it.

`last used` in `client list` is the time of the last request accepted with that token, whatever
became of the request. It is kept in memory only: after a restart it says `not since start`,
which does not mean the token was never used. Expiry goes by the system's clock; what a wrong
clock does is in [SECURITY.md](SECURITY.md).

| Limit | Value |
| --- | --- |
| HTTP connections at once; requests on one connection | 32; 1 |
| Time for the headers; for the body; for the answer to be taken | 5 s each |
| Header block; body; bytes behind a waiting request | 16 KiB; 1 MiB; 64 KiB |
| Connections to the service's remote endpoint at once | 32 |
| Calls of one client in a minute | 60 |
| Requests of one client waiting for the owner at once | 2 |
| Requests of one client put before the owner in a minute | 6 |
| Registered clients | 32 |

For what a remote rule allows outright, the 60 calls a minute are the only one of these limits for
each client: such calls are not put before the owner.

Not noticed: a caller that leaves after the last check, and one whose departure something between
it and Sammy hides by keeping its own connection open.

The claim is made program by program. `sammy serve`, `sammy bridge` and `sammy owner` open no
network socket and make no network connection. `sammy-http` listens at the address given and
connects to nothing but the service on the same device; on Linux that is watched as it runs, and
elsewhere it rests on reading its sources. No part of Sammy connects to another machine. The HTTP
program is built on outside packages (81 on Linux x86_64, not audited, 58 of them containing
`unsafe`); the service is not built on them.

## What the owner controls

An example policy. Local clients cannot be told apart, so they all share one
local profile:

| Tool | Decision | Scope |
| --- | --- | --- |
| `mail.search` | Allow | Personal inbox only. Search subjects and return up to five senders, subjects, dates and opaque message IDs. |
| `mail.read` | Ask each time | Show the account, sender and subject locally. Approval covers one message body. |
| `mail.send` | Deny | Even if the mail app supports sending. |
| Everything else | Deny by default | Includes attachments, arbitrary scripts, shell access and desktop control. |

Today the owner reviews requests and revokes access with `sammy owner` in a
terminal. A menu bar or system tray app could do the same later, and show recent
decisions.

**Owner scope (optional).** A policy may name a *marker*: a mailbox the owner keeps for the
purpose, or a mark the owner puts on messages. With an owner scope in force, an agent sees only
messages that carry the marker at the moment Sammy fetches them. Everything else is absent: a
search does not return it, and a read of its identifier is answered like an identifier that
names nothing. Sammy never sets or clears a marker; the owner does that in the mail
application. Without an owner scope, Sammy behaves as before.

The scope does not make marked mail safe to act on, and anything that can file mail into the
marker puts it in scope. [SECURITY.md](SECURITY.md#what-it-does-not-protect-against) has its
limits.

Built and tested with the synthetic store. For Apple Mail, a mailbox can be the marker; a mark
cannot yet. **Nothing about the owner scope has been observed with Apple Mail. Checks OS01 to
OS04 have not been run.** ([record](docs/verification/owner-scope.md)) With classic Outlook,
every search under a policy that has an owner scope is refused as `unsupported`.

At the owner console, `scope` shows the scope in force and how many items the mail source counts
in each bound mailbox; each approval shows the scope and that count for its own mailbox. While
`scope` counts, the console does nothing else: a `revoke` typed after it waits, and a request that
arrives meanwhile is not shown. With Apple Mail that may be up to about 60 seconds (read in code,
not observed).

## Two ways to reach the same tools

Sammy runs independently of the model, agent framework and cloud provider. The
device owner sets policy. The local Rust core makes the final decision on every
call.

| Mode | Request path | What to validate |
| --- | --- | --- |
| Local | MCP client → Sammy on the same device → native adapter | Can the owner protect policy and approval controls from the calling process? |
| Federated | Remote MCP client → gateway → paired Sammy device → native adapter | Can the device verify the caller, reject stale requests and revoke access while connected? |

**Proposed connections.** Local clients launch a stdio relay that decides
nothing. It forwards each request to an owner-managed service, which the client
does not start and which makes every decision
([decision 01](docs/decisions/01-trust.md)). For federation, test Streamable
HTTP at the gateway and a separate authenticated outbound connection initiated
by the device. The laptop needs no public listening port, and local work should
continue when the gateway is down. HTTP access on the device itself
([HTTP access](#http-access-opt-in)) is opt-in and not needed for local use.

A prototype of the federated path exists outside the program, in
[`experiments/remote/`](experiments/remote/README.md), on synthetic data and
loopback only ([evidence](docs/verification/remote.md)); it is not a supported
path.

**Four separate checks** determine what a caller can do:

1. The adapter must support the operation.
2. The OS must permit it.
3. The owner's policy must cover the arguments and the profile the call arrives
   under: the shared local one, or that of a paired gateway.
4. Any required approval must still be valid.

A gateway may restrict access further. Discovering a tool grants no authority
to run it.

## One Rust core, native adapters

1. **MCP server.** Uses the identity verified by the local service or paired
   connection, and ignores agent names supplied as tool arguments. It
   advertises the tools that connection's profile allows and validates every
   call, including direct calls to hidden tools.
2. **Policy engine.** Checks the tool, account, resource and arguments, and
   denies unknown requests. If approval is required, Sammy binds it to the
   exact request and checks for revocation before execution.
3. **Provider interface.** Passes a typed, authorized request to the selected
   adapter. A Rust trait such as `MailProvider` defines shared operations and
   result types. Each adapter reports which operations it supports.
4. **Response and audit.** Filters the output to permitted fields and logs the
   client, tool, decision and outcome locally. Message contents and search
   terms stay out of the log.

### Mail as the first portability test

| Platform | Candidate implementation | What to verify |
| --- | --- | --- |
| macOS | Apple Mail through fixed Apple Events commands, with the user's Automation consent | Can we search one mailbox and return headers without opening messages or changing read status? |
| Windows | Classic Outlook through its COM object model where installed | Account scoping and security prompts. New Outlook is evaluated separately because it lacks the same COM interface. |

When a feature is unavailable, Sammy should say so. Switching to a cloud
service such as Microsoft Graph would require separate consent, because it
changes where requests go and how credentials are managed.

The same pattern could support calendars, files and notifications. Each
capability gets its own narrow interface, so granting mail access never
requires granting a general command runner.

## Security boundary

Sammy can enforce rules only on actions that pass through it. An agent with
independent shell access or desktop control could bypass those rules. Run
adapters with the minimum OS privileges available and isolate agents from
alternate access paths.

**First design question.** Can Sammy tell two agents, or two local clients,
apart? [Decision 01](docs/decisions/01-trust.md) says no. All local clients
share one local profile, and all callers through one paired gateway share one
remote profile.

## Roadmap

### First prototype

- [ ] Define `mail.search` with a mailbox identifier, subject filter, result
      limit and fixed set of returned fields.
- [ ] Build a fake mail provider with personal and work inboxes. Test that a
      denied call never reaches the provider.
- [ ] Run the same tests against Apple Mail and classic Outlook. Document
      unsupported behavior for each app.
- [ ] Revoke access during a session and repeat the search. Verify that Sammy
      denies it and records the decision without storing message data.

Success means the same MCP request finds the permitted receipts on both
platforms, leaves the mailbox unchanged and reveals nothing from the work
account.

### Validation and implementation sequence

The work is planned as ten prompts, run in order against this repository. Each
leaves its evidence in the checkout for the next one to read.

| Step | What it establishes | Deliverable |
| --- | --- | --- |
| 01 | Validate the trust boundary: whose identity Sammy can enforce | `docs/decisions/01-trust.md` |
| 02 | Prove the mail contract works across platforms | `docs/decisions/02-mail.md`, `fixtures/mail/` |
| 03 | Test MCP interoperability before choosing the transport | `docs/decisions/03-mcp.md`, `experiments/mcp/` |
| 04 | Build the Rust policy engine | Rust core, example owner policy, policy tests |
| 05 | Deliver the first local MCP search (first end-to-end demo, synthetic mail) | Runnable server, fake mail provider, quickstart |
| 06 | Add local approvals, revocation and audit | Owner approval interface, audit log, concurrency tests |
| 07 | Implement macOS mail search (after 05) | macOS provider, `docs/verification/macos.md` |
| 08 | Implement Windows mail search (after 05) | Windows provider (built, unverified), `docs/verification/windows.md` |
| 09 | Prototype a paired remote device (after 06, if the trust model supports it) | Opt-in gateway and device prototype; prototype: `experiments/remote/`, `docs/verification/remote.md` |
| 10 | Verify the release claims against the actual evidence | `docs/verification/readiness.md`, regression suite |

Rules that hold for every step: use synthetic data only, never query a
personal inbox, report observed, documented and untested results separately,
and never claim an unobserved pass.

## Development

Requires a stable Rust toolchain (pinned by `rust-toolchain.toml`, with
`rustfmt` and `clippy`).

```bash
cargo build
cargo test
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
```

`unsafe` code is forbidden crate-wide. `cargo run` alone prints the usage line;
see [Try it](#try-it).

The release verification is one command, `sh docs/verification/readiness.sh`;
what it found is in [docs/verification/readiness.md](docs/verification/readiness.md).

CI (`.github/workflows/ci.yml`) runs fmt and clippy, then clippy, tests and a
release build on Linux, macOS and Windows, each on x86_64 and aarch64, for the root workspace
and for `http/`. One more job checks that the root workspace compiles on its minimum Rust, 1.85,
and `http/` on its own, 1.89; another checks advisories, licences and sources of both
(`deny.toml`).

### Spec-driven workflow

The repository is initialized with [Spec Kit](https://github.com/github/spec-kit)
for Claude Code. Its state lives in `.specify/` and its skills in
`.claude/skills/`:

| Skill | Purpose |
| --- | --- |
| `/speckit-constitution` | Establish project principles |
| `/speckit-specify` | Write a feature specification |
| `/speckit-clarify` | Resolve underspecified areas of a spec |
| `/speckit-plan` | Produce the implementation plan |
| `/speckit-tasks` | Generate the dependency-ordered task list |
| `/speckit-analyze` | Check spec, plan and tasks for consistency |
| `/speckit-implement` | Execute the tasks |
| `/speckit-next` | Run the whole pipeline for one spec, unattended after a single confirmation, through to a pull request |

The ten prompts in the sequence above live in [`specs/prompts/`](specs/prompts/).
`/speckit-next` with no argument picks the lowest-numbered one whose spec has
no `plan.md` yet; its repo profile is `.claude/speckit-next.json`.

## Prior art

| Precedent | Lesson for Sammy |
| --- | --- |
| [Grok Bot local execution](https://docs.grok.com/grok-bot/security/approvals-and-auto-review#local-execution) and [mobile capabilities](https://docs.grok.com/grok-bot/mobile) | A cloud bot can delegate work to a desktop with separate approvals. The public docs describe behavior without specifying the desktop wire protocol. |
| [OpenClaw handshake](https://docs.openclaw.ai/gateway/protocol/handshake) and [node hosts](https://docs.openclaw.ai/nodes/node-host) | Device pairing, and the distinction between supported categories, commands and current permissions. Its docs treat a gateway and its nodes as one trust domain, so it is not a precedent for a local decision the gateway cannot override; that is Sammy's own requirement. |
| [Claude Code Remote Control](https://code.claude.com/docs/en/remote-control) | A local session can receive work through outbound connections. |
| [MCP specification](https://modelcontextprotocol.io/specification/) | Reuse `tools/list` and `tools/call`; verify SDK compatibility. |
| [Windows On-device Agent Registry](https://learn.microsoft.com/en-us/windows/ai/mcp/overview) and [Apple App Intents](https://developer.apple.com/documentation/appintents) | OS discovery, consent and structured actions. Verify actual mail access separately on each platform. |
| [JMAP for Mail](https://www.rfc-editor.org/rfc/rfc8621.html) | The distinction between querying messages, fetching fields and submitting mail. |
| [CaMeL](https://arxiv.org/abs/2503.18813) and [AgentDojo](https://arxiv.org/abs/2406.13352) | Treat retrieved mail as untrusted. Instructions embedded in a subject cannot authorize another action. |

Related: [Docker MCP Gateway](https://github.com/docker/mcp-gateway) for tool
management and isolation, the [MCP Filesystem Server](https://github.com/modelcontextprotocol/servers/tree/main/src/filesystem)
for directory restrictions, and the [Rust MCP SDK](https://github.com/modelcontextprotocol/rust-sdk)
for the server implementation.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Report vulnerabilities privately, as
described in [SECURITY.md](SECURITY.md).

## License

[GNU Affero General Public License v3.0](LICENSE).
