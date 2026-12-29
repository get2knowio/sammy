# Contract: follow-on work (issues #111 to #119)

**Feature**: `specs/012-http-access` | **Plan**: [../plan.md](../plan.md), "Follow-on work"

The maintainer asked (2026-12-28) that the deferred issues be started, not filed and forgotten.
This file orders them, says what the first version shapes now so none is painted into a corner,
and separates what can be built from what waits on a decision. **None of it is in the first two
pull requests.** Each is its own later pull request. Nothing here decides a product question the
maintainer deferred; those are listed as questions.

## 1. Order

| # | Issue | Value | Cost | Waits on | Tasks |
| --- | --- | --- | --- | --- | --- |
| 1 | **#116** token expiry and "last used" | high: it shortens the life of a copied token, the main risk FR-027a states | low: the service and the console only; no new package; no HTTP change | nothing, if expiry is opt-in per client. One question on the default (Q1) | Phase 12 |
| 2 | **#119** try one real agent | high: it turns "unverified" into "observed" and decides #118 and #117 | a person's hour; no code | the first version existing; the maintainer's hands | quickstart.md §6 |
| 3 | **#114** a profile per client | medium to high: different agents, different grants | medium: the core's profile becomes a name; the policy document and clients file gain a member | nothing on the shape proposed in §3; it touches the core, so it gets a careful review | Phase 13 |
| 4 | **#117** an allow-list of browser origins | medium: needed only for a browser-based client | low to medium: the gate's G3 and answers to the permission probe | nothing for the mechanism; Q2 asks whether a browser client is wanted at all, since a token then lives in a browser | Phase 14 |
| 5 | **#113** bind a named non-loopback address | medium: no forwarder needed | low in code, high in claims: the token then crosses a network | **Q3** | design task only |
| 6 | **#112** TLS with the owner's certificate | medium; it is what makes #113 safe | high: a TLS library and its cryptography enter the tree | **Q4** | design task only |
| 7 | **#115** private-network identity as a second condition | medium: a stolen token alone stops working | unknown: nothing is observed about what a forwarder presents | **Q5**, and #119-style hands-on with a real private network | design task only |
| 8 | **#118** older MCP revisions | unknown until #119 says what real agents speak | high: the handshake, sessions, and a second parity table; the stdio path refuses these too | **Q6**, after #119 | design task only |
| — | **#111** hosted agents, public address, OAuth | — | — | researched separately | hooks only, §4 |

Why this order: #116 is cheap and reduces the largest stated risk, so it lands right after the
first version. #119 costs no code and decides two later items. #114 and #117 need no decision
but are larger. #113 and #112 belong together: binding beyond loopback without encryption is a
question, not a task. #115 and #118 cannot be designed honestly before something is observed.

## 2. What the first version shapes now

| For | Shaped now | Where |
| --- | --- | --- |
| #116, #114 | the clients file has a `schema` number and refuses unknown members, so schema 2 can add `expires_at` and `profile` and an older program cannot misread it | data-model.md §3 |
| #116 | "last used" is kept out of the file by decision (no write per request); the per-client counters in memory are where it will live | data-model.md §2 |
| #116 | one answer word, `credential`, for every refused token: an expired token will not be told apart from an unknown one to the caller, only in the audit reason | remote-endpoint.md §3 |
| #116, #114 | `client add <name>` takes exactly one word; a second word is refused today, so options can be added after the name later | clients-and-tokens.md §1 |
| #114 | `remote` in the policy document is an object, not a bare list, so it can gain named profiles beside `rules` | data-model.md §5 |
| #114 | the client's identity already travels beside the caller in the service (`CallerTag`); the engine is asked with a profile value, not a constant | plan.md, design note 2 |
| #114, #111 | the audit caller is `remote-<name>`: the name, not a number, so a per-client grant is already attributable | data-model.md §7 |
| #113 | `--listen` takes a full address and port, and the loopback rule is one function with one test | http-surface.md §1 |
| #117 | G3 is one function that takes a list of allowed origins, empty in this version | http-surface.md §2 |
| #115 | the frame has a version number; version 2 can carry more beside the token. The gate's order leaves room for a check between G5 and G6 | remote-endpoint.md §2 |
| #112 | the accept loop is in `listen.rs` and hands the gate a byte stream; nothing above it knows it is TCP | plan.md, structure |
| #118 | `preflight` returns the revision asked for; "supported" is a list of one | http-surface.md §3 |
| #111 | the 401 answer carries `WWW-Authenticate: Bearer`, where a pointer to authorization metadata can be added; token checking in the service is one function from a token to a client; the `sammy1-` prefix tells Sammy's own tokens from any other bearer token | http-surface.md §2, clients-and-tokens.md §3 |

## 3. Designs that need no further decision

### #116 token expiry and last used

- Clients file schema 2: optional `expires_at` per client. `client add <name> expires=<days>`
  (1 to 3650). Without it the token does not expire, as today.
- An expired token is refused like an unknown one; the audit reason is `credential_expired`,
  counted per minute like the others. Waiting requests of a client that expires are closed at
  the next step of the wait.
- `client list` shows `expires_at` or "never", and `last_used`: the time of the last accepted
  request since the service started, or "not since start". Kept in memory.
- A schema-1 file is read; the file is rewritten as schema 2 only by a command that needs it.

As built (Phase 12), where this section was silent:

- The file is written as schema 2 while some client has `expires_at`, and as schema 1 otherwise.
- `expires_at` has the form of `registered_at`, must be a real time from 1970 to 9999, and
  otherwise makes the file invalid. A token is expired at that instant and after it.
- Expiry goes by the system clock and, within a run, by a clock that never goes back as well:
  whichever says so first ends the token. A token found expired stays so for the rest of the run; a
  clock that reports no time ends every expiring token. `client add` answers `store_failed` if the
  clock reports no time or the end cannot be written in that form.
- A number of days outside the bounds answers `bad_expiry`.
- The record of refused tokens names the client (`remote-<name>`), since the token told it.

### #114 a profile per client

- Policy document: `remote` gains an optional member `profiles`, a map from a profile name
  (`[a-z][a-z0-9-]{0,31}`) to `{ "rules": [...] }`. `remote.rules` stays the shared profile.
- Clients file schema 2: optional `profile` per client. `client add <name> profile=<name>`.
  A client without one uses the shared `remote` rules, as today. A client whose profile the
  policy does not define is **denied everything** (never falls back to the shared rules).
- Core: `Profile::Remote` gains a named form; the engine picks the rule list by name. The core
  still knows nothing of clients or tokens: the service passes a profile name it took from the
  client record.
- `tools/list` per client follows its profile. The pending line shows the profile.

### #117 an allow-list of browser origins

- `sammy-http --allow-origin <origin>` (repeatable; scheme, host and port, compared exactly; no
  wildcard, never `null`).
- A request with a listed `Origin` passes G3. A permission probe (`OPTIONS`) from a listed origin
  is answered with that origin, `POST`, the needed header names and nothing wider. Every other
  origin stays 403 with no `Access-Control-*` header.
- SECURITY.md says: a browser client keeps its token where scripts of that origin can read it.

## 4. Questions for the maintainer

| | Question | Options | Recommendation |
| --- | --- | --- | --- |
| Q1 (#116) | Should a new token expire by default? | (a) never unless the owner asks, as today; (b) a default such as 90 days, with `expires=never` to opt out | (a) for the pull request, because it changes nothing for existing clients; revisit after #119 |
| Q2 (#117) | Is a browser-based client something Sammy should serve at all? | (a) yes, by allow-list; (b) no, close #117 | (a) only if a real client asks for it; build after #119 |
| Q3 (#113) | May the access point bind a non-loopback address while it speaks plain HTTP? | (a) no: only together with TLS (#112); (b) yes, behind a second switch, with the risk stated; (c) only addresses in private ranges | (a): the token would cross the network in the clear |
| Q4 (#112) | Is a TLS library, with compiled cryptography that contains `unsafe` and often C or assembly, acceptable in `http/`'s tree? | (a) yes, `rustls` with one named provider; (b) no, keep TLS in the private network or a reverse proxy the owner runs | (b) until a caller exists that cannot use a forwarder |
| Q5 (#115) | Which private network's identity, and by which mechanism (a header the forwarder adds, or a question to the network's local daemon)? | per product | none until one is tried by hand; a header from a forwarder is only as good as the guarantee that nothing else can reach the port |
| Q6 (#118) | Which older revisions, if any, and may the HTTP path accept what the stdio path refuses? | (a) none; (b) one named older revision on both paths; (c) HTTP only | wait for #119; (b) if a real agent needs it, so the two paths stay equal |

## 5. #111, researched elsewhere

The first version leaves these hooks and builds nothing for it: the `WWW-Authenticate` answer;
one function from a presented credential to a client in the service; a versioned frame; the
`remote-<name>` caller; `--listen` as an address; the claim made per program, so a later
public-facing program would get its own line rather than change these.
