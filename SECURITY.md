# Security Policy

Sammy decides which actions an AI agent may take on someone's computer, so a
flaw in it can expose exactly what it is meant to protect. Reports are welcome.

## Supported versions

**Status: pre-release.** There are no releases yet, so only `main` is supported.

Security fixes ship in a new release on the latest supported line. We do not
backport them unless a table here says so.

Version tags exist in the repository, but no release has been published and no
binaries are built or distributed.

## Reporting a vulnerability

Do not open a public issue.

Report privately through GitHub: on the repository's **Security** tab, choose
**Report a vulnerability**
(<https://github.com/get2knowio/sammy/security/advisories/new>).

Include what you observed, the steps to reproduce it, the platform and mail
app involved, and what an attacker gains. Use synthetic data in the report;
never include real message contents or credentials.

The maintainer, [@pofallon](https://github.com/pofallon), acknowledges every
report within 7 days. Once a report is confirmed, we share a plan for the fix;
we do not promise a fix date. We follow a 90-day coordinated-disclosure window.

## Security model

This is the short form. [Decision 01](docs/decisions/01-trust.md) is the full
trust analysis. Most of it is design-level reasoning, not observed test
evidence, and it says which is which.

### What Sammy trusts

- **The owner.** Whoever starts `sammy serve`, writes the policy file and
  operates the owner console is the owner. Sammy relies on the operating
  system's account ownership and file permissions to keep it that way.
- **The host.** The operating system, its file permissions, for Apple
  Mail the system's own `osascript` and macOS Automation consent, and for
  classic Outlook the system's own Windows PowerShell and Outlook's object
  model. For each allowed Outlook search, Sammy starts PowerShell, a general
  interpreter, with one fixed script compiled into the program; no text from an
  agent is given to it. PowerShell does not confine that script: only its fixed
  text keeps it narrow. This has never run against Outlook.
- **The owner's files.** The policy, audit log and fixture store are files the
  owner names on the service's command line.

Sammy does not trust the MCP client, the agent or model behind it, any
argument a client sends, or text returned by a mail provider. Mail subjects
and senders are data, never instructions or authority.

### What it protects, and from whom

Sammy protects the owner's mail from an AI agent that reaches it only through
Sammy's MCP tools.

- Every call is checked against the owner's policy before a provider is asked
  anything. The service the owner started makes that decision; the bridge a
  client launches only copies bytes.
- Search returns normalized headers from the one account and mailbox the owner
  bound. Reading a message body needs the owner's approval, given at the owner
  console and never through MCP; one approval releases one body, once.
- Revoking leaves no policy in force and voids waiting requests and grants.
- A waiting request whose caller has gone (its input has ended) is closed: it
  cannot be approved and nothing is read, and the log says `abandoned`. A caller
  that leaves after the last check, which follows your approval, still has the
  message read once; `served` does not mean delivered. So does one that had sent
  more than 65,536 bytes behind its request: its leaving is not noticed.
- Sammy exposes no shell, generic script, send, delete or attachment tool.
- The audit log records decisions without message contents or search text. If
  a record cannot be written, calls are denied.
- With an owner scope in the policy, an agent sees only items that carry the owner's marker
  when they are fetched. The mail source applies the limit before it matches, sorts or cuts a
  result, and Sammy's core refuses to release an answer in which any item was not reported as
  carrying the marker. A scope Sammy cannot apply serves nothing: Apple Mail applies no mark and
  classic Outlook applies no kind of marker, and every search of either under such a scope is
  refused. A mailbox as the marker with Apple Mail is built and unverified: it has been run
  against a stand-in only.

### What it does not protect against

- **An agent with its own access.** Sammy governs only actions that pass
  through it. An agent with shell, file or desktop access under the owner's
  account can read mail directly, rewrite the policy or audit log, or imitate
  the owner console. Do not give an agent that access, or run it as another
  user or in a sandbox.
- **Telling local clients or agents apart.** Any process of the owner's account
  can connect to the local socket, and all of them share one policy. Remote
  clients are told apart by their tokens ([HTTP access](#http-access)).
- **A flood of requests.** Nothing limits how fast a local caller can ask and leave, so
  one can bury a genuine request in your console and grow the audit log
  ([#107](https://github.com/get2knowio/sammy/issues/107)). None of them is given
  anything without your approval.
- **What a request costs before you answer it.** To show you an approval Sammy looks up the
  message (for a read) and, under an owner scope, asks the mail source for a count, once for each
  request put before you. With Apple Mail a count is a whole run of the search script, so where a
  rule asks about searching, callers can keep Mail working without any approval: a local caller
  without limit, a remote client at most 6 times a minute. The caller is told neither the count
  nor that there was one, but its answer comes later by as long as the count took, which reflects
  how much mail the mailbox holds.
- **Revoking at once while `scope` counts.** The console takes one word at a time. A `revoke`
  typed after `scope` is applied when the counts are done, with Apple Mail after up to about 60
  seconds (read in code, not observed); requests that arrive meanwhile are not shown and may run
  out of time, which denies them.
- **Other users of the machine and root.** The service's socket is owner-only
  in an owner-only directory; nothing beyond OS permissions stands behind it.
- **Tampering with the audit log.** It is append-only by convention, not
  tamper-evident.
- **What a result reveals once returned.** A returned header or approved body
  cannot be recalled.
- **The owner scope limits what an agent can see. It does not make that mail safe:** a marked
  message can still contain text written to mislead an agent.
- **Anything that can file mail into the marker puts it in scope:** the owner's own mail rules,
  the mail service's filters, and any other program or device signed in to the account.
- **A mailbox as the marker holds whatever is in the mailbox.** With Apple Mail the scope is a
  mailbox, not a choice made message by message. Whether mailboxes nested inside it, or
  messages shown there by a conversation view, are left out has not been observed. The marker is
  the mailbox's name alone: a mailbox of the same name in each account that the policy binds is
  in scope, and one in an account it does not bind is never asked for.
- **A mail source that reports wrongly.** Sammy's core checks what the mail source reported
  about each item. It cannot check that the report is true.
- **How long a search takes.** With a mark as the marker, a search reads the whole mailbox, so
  its duration, and a refusal of a mailbox that is too large, reflect how much mail the mailbox
  holds, marked or not.
- **Which scope was in force, from the audit log alone.** The log records the policy's revision
  number and nothing about the scope. To know later which scope a revision had, keep each
  revision of the policy file. Within one run Sammy refuses a changed policy that keeps its
  revision number; across a restart nothing checks it.

Apple Mail support is built but has not been verified against Apple Mail
(see [docs/verification/macos.md](docs/verification/macos.md)); the claims
above are unproven for it. Its script ends itself after 30 seconds, between
requests of Mail only; that does not bound a single request Mail never answers. Classic Outlook support is likewise built and has not
been verified against Outlook (see
[docs/verification/windows.md](docs/verification/windows.md)). On Windows the
served path is unsupported. Nothing about the owner scope has been observed with Apple Mail.
Checks OS01 to OS04 have not been run.

### HTTP access

Off unless the owner asks for it, in two parts. `sammy serve --http-endpoint <path>` makes a
second owner-only socket, the remote endpoint, which takes one request per connection with a
registered client's token. `sammy-http` ([`http/`](http/README.md)), a separate program the owner
starts, listens on a loopback address and hands each well-formed request, unchanged, to that
socket. The service alone decides.

**Who it serves.** A caller on the owner's own machine, or one that a forwarder the owner runs
brings from a private network to the loopback address. An agent hosted in a vendor's data centre
is not served. Nothing here has been tried with a real agent product, a private network or a
second device ([#119](https://github.com/get2knowio/sammy/issues/119)).

**The token travels unencrypted** on loopback; Sammy has no certificate option. Between devices,
the private network must encrypt.

**Before you allow anything:**

1. The remote profile is empty and denies everything until the owner writes a rule there.
2. "Ask" keeps the owner in the decision for each read.
3. "Allow" for `mail.read` there sends message bodies to whoever presents that client's token,
   with nobody asked and nothing shown at the device.
4. A token does not expire unless the owner asks when adding the client
   (`client add <name> expires=<days>`). Without that, an "allow" rule goes on working, with
   nobody there, for as long as the client is registered.
5. Revoking the client is how to stop it.

- The owner registers and revokes clients at the console (`client add`, `client list`,
  `client revoke`). A token is shown once. Sammy keeps a SHA-256 hash of it in an owner-only file
  beside the socket (`<path>.clients`), and the token nowhere. The hash is the `sha2` package's, tested here against the published vectors. That package and the
  eight it brings into the service's lock file (one of them `libc`) were not audited by this project. Sammy cannot tell two holders of one token apart.
- **Expiry** is opt-in, per client, and set once: `client add <name> expires=<days>`, 1 to 3650.
  From that moment on the service refuses the token as it refuses an unknown one, closes that
  client's waiting requests and drops a result still being looked up (the audit log says
  `credential_expired`). A result already returned is not recalled. The client stays registered,
  holding its name and one of the 32 places, until it is revoked.
- **Expiry goes by the system's clock.** A clock set forward ends tokens early. While the
  service runs it also counts the time that passes, so a clock set back does not lengthen a life;
  the time the computer sleeps may not be counted. After a restart a token is judged by the clock
  as it then is: **a clock set back gives an expired token its life back.** Revoke a client that
  must stay out.
- **"Last used"** (`client list`) is the time of the last request accepted with a token, whatever
  became of it: not what was asked, not from where, and not how often. It is held in memory only;
  after a restart it says `not since start`. It does not show refused attempts.
- A clients file with an expiring token in it (schema 2) is refused by a `sammy` built before
  expiry, which then does not start at all.
- A request with an `Origin` header is refused, so a web page in a browser cannot use the access
  point; the `Host` header is checked; a credential is needed on every request.
- **Not noticed:** a caller that leaves after the last check still has the message read once; so
  is a caller whose departure something between it and Sammy hides, by keeping its own connection
  open.
- **Limits**, fixed: 32 HTTP connections at once, one request on each; 5 s each for the
  headers, for the body and for the answer to be taken; 16 KiB of headers, 1 MiB of body and 64 KiB
  behind a request that waits; 32 connections to the service's remote
  endpoint; for each client 60 calls a minute, 2 requests waiting for the owner at once and 6 put
  before the owner a minute; 32 registered clients. For what a remote rule allows outright, the 60
  calls are the only bound for each client. A process or peer without a token can hold a place for
  some seconds, and can do so again and again with all 32, which keeps remote callers out. It gets
  nothing by it, and local clients keep their own places.
- If `client revoke` answers `store_failed`, the client is stopped only until the service is
  started again: repeat the command once the file can be written.
- A clients file that is damaged or that others can access stops `sammy serve` from starting at
  all, for local clients too.
- **Outside code.** `sammy-http` is built on the official MCP SDK, `tokio` and `hyper`. On Linux
  x86_64 that is 81 packages from outside this repository; **they are not audited, and 58 of them
  contain the word `unsafe`** in their sources. The service, the bridge, the console and the core
  are built from none of them.

### Where secrets and credentials live

Sammy holds no password, token or key for any mail account, and `sammy serve`,
`sammy bridge` and `sammy owner` open no network socket and make no network
connection. With the remote endpoint on, the service keeps a hash of each client
token in an owner-only file; no token is stored. `sammy-http`, run only if the
owner starts it, listens at the loopback address and port given and connects to
nothing but the service on the same device: on Linux that is observed as it runs
(its socket table and a system-call trace, on synthetic data), elsewhere it rests
on reading its sources. No part of Sammy connects to another machine. The prototype under
`experiments/remote/` is not part of Sammy; it opens loopback connections and
keeps keys in files, and nothing here covers it.

- With Apple Mail, the accounts and their credentials stay in Mail and the
  macOS keychain. Access rests on the Automation consent macOS grants, which
  may attach to the program that launched Sammy and not to Sammy itself
  (unverified, [#66](https://github.com/get2knowio/sammy/issues/66)).
- With classic Outlook, the accounts and their credentials stay in Outlook.
  The object model has no per-application grant and no narrower one: a program
  in Sammy's position could do far more than the fixed script asks (unverified,
  `docs/verification/windows.md`).
- The policy and audit log are plain files protected only by file permissions.
  The audit log holds decisions, not message data.
- Approvals and grants live in the service's memory and end with the process.

## Scope

In scope, for example:

- A call reaching a provider without passing the owner's policy.
- An approval that can be reused, forged, or granted through model-supplied
  arguments.
- Execution continuing after access was revoked.
- Data outside the permitted fields, account or mailbox appearing in a
  result, error or log.
- Text returned from a provider (such as a mail subject) being treated as an
  instruction or as authority.

Out of scope: Sammy can enforce rules only on actions that pass through it. An
agent with independent shell access or desktop control can bypass it, and that
is a documented limit rather than a vulnerability (see the README's "Security
boundary").
