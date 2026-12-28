# Decisions for the maintainer: HTTP access to Sammy

**Feature**: `specs/012-http-access` | **Spec**: [spec.md](./spec.md) | **Evidence**: [research.md](./research.md) | **Date**: 2026-12-28

**Status: answered by the maintainer on 2026-12-28.** Nothing was built or run for this document.
The questions, options, costs and recommendations below are kept as they were written, so that
the reasoning behind each answer can still be read. Each section now ends with an **Outcome**
line. The answers are folded into [spec.md](./spec.md) (its "Clarifications" section).

## Answered 2026-12-28

"Package" means the maintainer accepted the recommended first version as a whole for that
question, without separate words. Quoted text is the maintainer's own.

| # | Decision | Answer | Whose words | Same as recommended? |
| --- | --- | --- | --- | --- |
| D1 | Which agents | **A.** Agents on your own machines and private network. Hosted agent products are out of this version; a cloud-hosted agent is not served directly. | Maintainer, by letter | Yes |
| D2 | Proof of identity | **A.** A token per client, issued, listed and revoked through `sammy owner`. No expiry in the first version. The private network's identity alone is refused. | Package | Yes |
| D3 | Where tokens are kept | **B.** A file only you can read, holding a hash of each token. | Package | Yes |
| D4 | Where it listens | **A.** Loopback only. A private network's own forwarder (for example `tailscale serve`) brings other devices in. | Package | Yes |
| D5 | Encryption | **A.** Plain HTTP; the private network encrypts. | Package | Yes |
| D6 | Browser requests | **A.** Refuse any request with `Origin`; check `Host`. | Package | Yes |
| D7 | Rules for HTTP clients | **A.** One shared `remote` profile, empty by default. | Package | Yes |
| D8 | Remote read without approval | **No ceiling (option B), with the default unchanged.** "we should allow a user to define access rules that would permit it, but not by default" | Maintainer's words | **No.** Recommended was A, a ceiling |
| D9 | Audit log | **A.** The caller field names remote calls and their client; format version stays 1. | Package | Yes |
| D10 | Caller gone; waiting time | **A.** A waiting request closes when its HTTP connection closes; the existing approval wait. | Package | Yes |
| D11 | Process model | **C.** A separate program with its own dependencies. | Follows from the maintainer's answer to D12 | **No.** Recommended was B (C was named as the choice if D12 were not A) |
| D12 | HTTP stack | **C.** "library": the official MCP SDK (`rmcp`, with `axum` and `tokio`), chosen over an HTTP library with Sammy's own MCP code, after being told the costs. | Maintainer's words, then a choice between two named options | **No.** Recommended was A, no new dependency |
| D13 | Claims and release checks | **A.** A claim per program. | Package | Yes |
| D14 | Limits | **A.** Fixed, compiled in, separate from local clients. | Package | Yes |
| D15 | MCP revision | **A.** "latest for now": 2026-07-28 only. | Maintainer's words | Yes |
| D16 | First version | The recommended slice with the changes of D8, D11 and D12. Unix only; off unless started; stdio untouched. | Maintainer | Yes, as changed |

### Where the answers differ from the recommendations, and what they now require

**D8: no ceiling.** The recommendation was that a remote read could only be "ask" or "deny". The
answer is that you may write a rule that allows it. That is now the specification. What it
requires:

- The `remote` profile is still empty by default, and that default has its own test (spec FR-025, FR-056).
- Nothing but a rule you wrote in the `remote` profile can produce an unapproved remote read: not a local rule, not an option, not a request (FR-026, FR-027).
- No new confirmation step is added. The documentation says what such a rule means, in three places, and example policies use "ask" or "deny" (FR-027a).
- It must be said plainly, and is: a token does not expire (D2), so with such a rule anyone who holds a copy of that client's token can read every message the rule covers, with nobody asked and nothing shown at the device, until you revoke the client. The recommendation's reason ("a body once sent cannot be recalled") still describes the risk; the answer accepts it as the owner's choice.
- For calls allowed outright, the only rate bound is calls per client per period; the limit on requests put before you does not apply to them (FR-041).

**D12 and D11: the official MCP SDK, in a separate program.** The recommendation was a small
hand-written server and no new dependency. The answer is the SDK. What it requires:

- **Parity requirements** (spec FR-064 to FR-071). Two MCP implementations now exist, and spec 009's prototype showed they can disagree (#27). Every kind of request the stdio path refuses (21 kinds are listed in the spec) must be refused over HTTP before a mail provider is asked; a repeated argument key must get the same answer on both paths; differences in how a refusal is worded are allowed only if listed one by one with an issue; and the service still makes the final decision whatever the SDK accepted.
- **The request as sent must reach Sammy's strict check.** In the prototype the SDK had already parsed the arguments, and dropped the repeat, before Sammy's code saw the call (research R-S3). How to get around that is for the plan; that it must be got around is a requirement (FR-066).
- **"Latest only" has to be enforced.** The SDK knows four older revisions. What it answers to the older handshake over HTTP was not observed in spec 009 (research R-S2). It must be refused, with a test (FR-047).
- **The Rust version.** The prototype needed Rust 1.89; the product declares 1.85. The product's programs stay on 1.85. The HTTP program declares its own minimum and CI checks it at that version (FR-049). How that is packaged is a plan question, with the constraints written in FR-049.
- **A dependency audit, recorded as measured.** The prototype's workspace locks 203 packages, which includes parts this feature does not need; a server-only count has not been made. Today CI has a vulnerability review on pull requests and nothing else: no `cargo-deny`, no `cargo-audit`, no licence check (research R-S6). The spec requires the count, the licences, an advisory check and what is known about `unsafe` and logging to be recorded, with "not audited" where that is the truth (FR-050). Whether to add a standing check to CI is yours to decide when the plan proposes it.
- **The service keeps its claims.** `sammy serve`, `sammy bridge`, `sammy owner` and `crates/sammy-core` gain no dependency, and a check fails if they do (FR-049, SC-017). `sammy serve` still makes no network connection (D13).
- **The SDK's defaults are not evidence.** Its `Host` check, whatever it does with `Origin`, its size limits and its handling of a closed connection must each be shown by a test of Sammy's own (FR-071).
- **The core changes anyway.** Whatever the HTTP stack, a `remote` origin and profile have to be added to the policy core, and the service has to learn which client is calling (FR-072 to FR-076).
- **Known SDK behaviour to contain:** it repeats caller input in some errors (#26), logs through a logging library (#32), and on stdio departed from the revision in ways recorded in #33. Over HTTP each is unverified.

**Still worth doing before the plan is final** (unchanged advice, not a decision): try the one
agent you most want to connect against a stand-in. Whether it speaks 2026-07-28 and accepts a
fixed token is unverified for every product.

## Words used here

| Word | Meaning here |
| --- | --- |
| **HTTP access point** | The new, opt-in way in: a program on your computer that listens for MCP requests over HTTP. It is not called a "gateway". "Gateway" in this repository means only the relay of spec 009, which is parked. |
| **Client** | One agent, or one program on an agent's behalf, that you allow to use the HTTP access point. |
| **Token** | A long random secret. Whoever sends it is treated as the client it was made for. Sent in the `Authorization: Bearer` header of every request. |
| **OAuth** | A standard sign-in flow. The agent's program sends you to a sign-in page, you agree, and the program receives a short-lived token from an "authorization server". The MCP specification describes it for HTTP servers. |
| **Loopback** | The address `127.0.0.1` (or `::1`). Only programs on the same computer can connect to it. |
| **Private network** | A network product such as Tailscale that joins your own devices over an encrypted tunnel, so they can reach each other from anywhere. |
| **Forwarder** | A feature of a private network product that accepts a connection from your other devices and passes it to a loopback port on this computer (for Tailscale: `tailscale serve`). |
| **TLS** | The encryption behind `https://`. It needs a certificate that the calling program trusts. |
| **Origin** | A header a web browser adds to say which web page made a request. |
| **Profile** | A named set of rules in your policy. Today there is one, `local`. |

## Three facts that shape every answer

These come from the evidence in [research.md](./research.md). They are stated first because the
direction in issue #102 does not mention them, and they make part of it harder than it looks.

1. **A hosted agent cannot reach a private-network address.** An agent that runs in a vendor's
   data centre calls out from the vendor's machines. Those machines are not on your private
   network. A listener that is reachable only on loopback or only inside your private network
   therefore serves: an agent on the same computer, and an agent on another device of yours that
   is on your private network. It does **not** serve a hosted agent product. To serve one, the
   access point must be reachable from the public internet. Private network products can do that
   too (Tailscale calls it Funnel: "open to the entire internet", from its source, R-T2), but it
   is then a public address, the vendor's relay carries the traffic, and the credential is the
   only thing between the internet and your computer. This is a different risk from "inside my
   private network" and needs its own decision (D1).
2. **What a specific agent product requires is not known.** No real MCP client has ever been
   run against Sammy (#51). Which products accept a fixed token, which insist on OAuth, which
   speak the newest MCP revision (the only one Sammy answers) and which still open with the
   older `initialize` handshake (which Sammy refuses) is **unverified** for every product. This
   document names no product's requirements. Before a plan is final, the one agent you most
   want to connect should be tried against a stand-in, by you or with you.
3. **"It came from loopback" proves nothing once a forwarder is in use.** A forwarder connects
   to Sammy from this computer. So do other programs on this computer, including a web page in
   your browser. The access point therefore cannot treat a loopback connection as trusted. A
   credential is needed on every request, whatever the address.

## Summary of recommendations (as written before the answers)

For the answers, see the table above. D8, D11 and D12 were answered differently.

| # | Question | Recommendation |
| --- | --- | --- |
| D1 | Which agents is the first version for? | A: agents on this computer or on your own devices over your private network. Hosted products later, separately. |
| D2 | How does a caller prove who it is? | A: a token per client, issued at the owner console. |
| D3 | Where are client tokens kept? | B: a file only you can read, holding a hash of each token, never the token. |
| D4 | Where does it listen? | A: loopback only in the first version; a forwarder reaches it from your other devices. |
| D5 | Who encrypts the connection? | A: Sammy speaks plain HTTP on loopback; the private network encrypts between devices. |
| D6 | What about requests from a web browser? | A: refuse every request that carries an `Origin` header, and check the `Host` header. |
| D7 | What rules apply to HTTP clients? | A: one `remote` profile shared by all HTTP clients, separate from `local`, empty until you write rules. |
| D8 | May a remote agent ever read a message body without you approving it? | A: no. Remotely, a read is "ask" or "deny", never "allow". |
| D9 | How does the audit log mark these calls? | A: the caller field says `remote` and names the client; the record's shape does not change. |
| D10 | When has a remote caller "gone", and how long may a request wait? | A: when the connection that carried the request closes; same waiting time as today. |
| D11 | One process or two? | B: a separate `sammy http` command that connects to the service's local socket, as the bridge does. |
| D12 | How much new code from outside? | A: none; a small, strict, hand-written HTTP/1.1 server. Fall back to B if a real client cannot talk to it. |
| D13 | What does SECURITY.md say afterwards, and what do the release checks assert? | A: a claim per program: the service opens no network socket; the access point listens on loopback and connects nowhere. |
| D14 | What limits stop abuse? | A: fixed limits compiled in, separate from the local clients' limits. |
| D15 | Which MCP revisions? | A: only 2026-07-28, as today. |
| D16 | What is in the first version? | The slice at the end of this document. |

---

## D1. Which agents is the first version for?

**The question.** Issue #102 gives two examples of an agent that cannot start a local program: a
chat-bot style agent, and a hosted agent product. They are not the same case (fact 1).

| Option | What it means | Cost and risk | For a real user |
| --- | --- | --- | --- |
| **A. Your own machines** | The agent runs on this computer, or on another device of yours on your private network. | Smallest. Everything can be tested on loopback. No public address exists. | "I run an agent on my home server; it can search the mail on my laptop." Works. A hosted product: does not work. |
| **B. Also hosted products** | The access point is also reachable from the public internet, through a tunnel you set up (for example Tailscale Funnel). | A public address for a program that guards your mail. Sign-in almost certainly has to be OAuth (D2). The tunnel's operator carries the traffic and, depending on where TLS ends, may be able to read it: the question of #95 returns in another form. Nothing here can be tested without a real product. | "I paste a URL into a hosted agent's settings." May work, after a real product has been tried. |
| **C. This computer only** | No forwarder is documented; loopback is the whole feature. | Smaller than A only on paper: the program is the same. | A local chat-bot that takes a URL works. Nothing remote does. |

**Recommendation: A.** It is the largest case that the facts support and that can be shown to
work with synthetic data. B should be a later specification, started by trying one named product
by hand. Answering B now would mean designing for requirements nobody has verified.

**Answer in one line:** `D1: A` / `B` / `C`.

**Outcome (2026-12-28): A.** Hosted agent products are out of this version; a cloud-hosted agent is not served directly. Same as recommended.

## D2. How does a caller prove who it is?

**The question.** Today any program of your account may connect to the service's socket, and all
of them share one profile. Over HTTP that is not acceptable (fact 3). Each client needs a
credential.

| Option | What it means | Cost and risk | For a real user |
| --- | --- | --- | --- |
| **A. A token per client, from the owner console** | In `sammy owner` you type something like `client add homeserver`. Sammy prints a token once. You paste it into the agent's settings. `client list` shows the names; `client revoke homeserver` ends it. | Small. Fully testable. A token is a password: whoever copies it is that client until you revoke it. It does not expire by itself unless D2 is answered with an expiry. The MCP specification says HTTP servers "SHOULD" follow its OAuth-based authorization; a fixed token does not (research R-M4). A client that can only do the OAuth flow cannot connect. | Works with any agent that lets you set a URL and a header or token. Whether a given product does: unverified. |
| **B. OAuth, as the MCP specification describes** | Sammy answers an unauthenticated request with a pointer to an authorization server. The agent's program runs the sign-in flow and returns with a short-lived token made for this one server. | Large. Somebody must run the authorization server: either Sammy grows one (sign-in page, token signing, client registration: a product in itself), or you run or rent one. The specification requires authorization-server endpoints to be served over HTTPS (R-M5), so D5 can no longer be "plain HTTP". Most of it cannot be tested without a real client. | What a hosted product is most likely to expect (unverified). On your own machines it adds steps and nothing you need. |
| **C. Trust the private network's word** | The forwarder tells Sammy which of your network's users connected (Tailscale adds a `Tailscale-User-Login` header, from its source, R-T3). No token. | Sammy would trust a header. Any other program on this computer can connect to the loopback port and write that header itself. Works with one vendor's product only. Says which person, not which agent. Tagged (unattended) devices get no such header (R-T3). | Convenient on one vendor's network. Unsafe on a shared or compromised computer. |
| **D. A token, and the network's word as an extra lock** | A, and you may also say "this client's token is accepted only when the forwarder names this user". | A plus vendor-specific code and tests. The extra lock stops a stolen token from being used by another person on your network, not by another program on this computer. | A second lock for careful owners. |

**Recommendation: A**, with these fixed points whatever else is chosen: the token is shown once;
it is sent only in the `Authorization` header, never in the URL; an unknown, missing or revoked
token gets the same refusal and nothing reaches the mail provider; revoking closes that client's
waiting requests. C alone should be refused: it breaks the constitution's rule that identity
comes only from a verified connection. D can be added later without undoing A. B belongs with D1
option B.

A side question you can answer with a word: **should tokens expire by themselves?** Recommended:
no expiry in the first version; the owner console shows when each client was added and when it
was last used, so a stale one is easy to see and revoke.

**Answer in one line:** `D2: A` / `B` / `C` / `D`, and `expiry: none` or a number of days.

**Outcome (2026-12-28): A, `expiry: none`** (package). The private network's identity alone (C) is refused. Same as recommended.

## D3. Where are client tokens kept?

**The question.** SECURITY.md says "Sammy stores no credentials". Today approvals live in memory
and end with the process. Tokens are the first secret Sammy would hold.

| Option | What it means | Cost and risk | For a real user |
| --- | --- | --- | --- |
| **A. Memory only** | Tokens end when the service stops. | SECURITY.md's sentence stays true. Every restart means issuing new tokens and pasting them into every agent again. | Tiresome enough that people will script around it. |
| **B. A file of hashes** | Sammy keeps, in a file only your account can read, a one-way hash of each token with the client's name. The token itself is never written anywhere by Sammy. | SECURITY.md changes to "stores no mail credential; keeps a hash of each client token". A reader of the file cannot recover a token. A program of your account can still add a line of its own, as it can already rewrite your policy. | Tokens survive a restart. Losing a token means revoking and adding again. |
| **C. You supply the tokens** | You write the tokens into a file yourself and name it on the command line. | No issuing code. Tokens sit readable in a file; weak ones are possible. | Simple for a script, poor for a person. |

**Recommendation: B.** A hash needs a hashing function. The product has none today and no
dependency that provides one; that cost is part of D12 (R-C9).

**Answer in one line:** `D3: A` / `B` / `C`.

**Outcome (2026-12-28): B** (package). Same as recommended. Note for the plan: the service has no hash function and may not gain a dependency for one without your agreement (spec FR-076).

## D4. Where does it listen?

**The question.** Issue #102 says: opt-in only, on addresses the owner names, never all
interfaces by default.

| Option | What it means | Cost and risk | For a real user |
| --- | --- | --- | --- |
| **A. Loopback only** | The access point binds `127.0.0.1` (or `::1`) and a port you give. Any other address is refused at start. Other devices reach it through a forwarder that you run. | Smallest and fully testable. Sammy never holds a socket that another machine can reach. Needs a private network product that has a forwarder. A plain tunnel without one (for example bare WireGuard) needs your own forwarding tool. | With Tailscale: one extra command, and the forwarder also supplies `https://`. Without a forwarder: more work, or wait for B. |
| **B. Loopback unless you name another address, behind a second switch** | As A by default. You may name one specific address (for example this computer's private-network address) and must add a second, explicit option to confirm a non-loopback address. `0.0.0.0` and `::` are always refused. | Sammy cannot check that the address you named belongs to a private network and not to the café's Wi-Fi. If the interface is not up when Sammy starts, it fails to start. The positive case cannot be tested on loopback; only the refusals can. | Works with any private network. One mistyped address exposes the access point to a local network, protected by the token alone and with no encryption (D5). |
| **C. Any address with a switch, including all interfaces** | As B, and `0.0.0.0` is allowed with the switch. | Against the stated direction. | Not recommended. |
| **D. No network address at all: HTTP over a private socket file** | The access point speaks HTTP on a socket file only your account can open. A forwarder passes connections to it. | Sammy opens no network socket at all. Tailscale's forwarder can target a socket file but needs root to do so (from its source, R-T1). A local agent that wants a `http://` URL cannot use it. | Strongest claim, least convenient. |

**Recommendation: A for the first version, B as the next step** if you or a user need a private
network without a forwarder. A keeps the constitution's "the device MUST NOT need a public
listening port" true without any rewording. Note that this is narrower than the wording of #102
("addresses the owner names"); it is a recommendation to start narrower, not a reading of what
you meant.

**Answer in one line:** `D4: A` / `B` / `C` / `D`.

**Outcome (2026-12-28): A** (package). Loopback only in the first version. Same as recommended. B is deferred to an issue.

## D5. Who encrypts the connection?

**The question.** A token sent over plain HTTP can be read by anyone on the path.

| Option | What it means | Cost and risk | Serves |
| --- | --- | --- | --- |
| **A. Sammy speaks plain HTTP; the network encrypts** | On loopback nothing leaves the computer. Between your devices the private network's tunnel encrypts, and a forwarder can add `https://` with a certificate it obtains itself. | No certificate handling in Sammy and no TLS code. Safe only with D4 option A, or with B when the named address really is a private-network one. Other programs and other accounts on this computer can observe loopback traffic only with elevated rights (unverified, from familiarity). | Same computer: yes. Your devices over a private network: yes. Hosted product: no (fact 1). |
| **B. Sammy ends TLS with a certificate you give it** | You name a certificate and key file. | A TLS library and its dependencies enter the product (the prototype's lock file shows the size, R-C8). A certificate for a private name must come from somewhere: your own authority (then every agent must be told to trust it: unverified whether agents allow that), or a public one (then the name is public). Renewal is yours. | Same as A, plus a non-loopback address on a network you do not fully trust. Hosted product: only with a public name and address, which is D1 option B. |
| **C. Sammy makes its own certificate; clients pin it** | Like the prototype's device link. | As B, and most MCP clients cannot pin a certificate (unverified). | In practice nothing more than A. |
| **D. Sammy fetches certificates itself** | Sammy talks to a certificate authority. | Sammy would make outbound network connections. That ends "connects nowhere". | Rejected; listed so the reason is on record. |

**Recommendation: A.** It follows from D4 option A. If D4 is answered B, then A must come with a
plain warning at start and in the README that the named address must be a private-network one.

**Answer in one line:** `D5: A` / `B` / `C`.

**Outcome (2026-12-28): A** (package). Same as recommended.

## D6. What about requests from a web browser?

**The question.** A web page open in your browser can make your browser send requests to
`127.0.0.1`. The MCP specification requires an HTTP server to check the `Origin` header for this
reason, and to answer 403 when it is present and not acceptable (R-M2). A related trick makes a
foreign name point at `127.0.0.1` ("DNS rebinding"); the defence is to check the `Host` header.

| Option | What it means | Cost and risk | For a real user |
| --- | --- | --- | --- |
| **A. Refuse anything with an `Origin` header** | Agents are programs, not web pages; they do not send `Origin` (unverified for any given client). Any request that carries one is answered 403. The `Host` header must be the loopback address and port, or a name you listed for your forwarder. Browser "preflight" requests are refused. | Smallest and safest. A client that runs inside a web page cannot connect. A non-browser client that sends `Origin` anyway (unverified whether any does) cannot connect until you choose B. | No web page can use the access point, even with a stolen token. |
| **B. A list of allowed origins that you write** | Empty by default, so it behaves as A until you add one. | A little more code and one more thing to get wrong. | Lets you allow one web-based client deliberately. |
| **C. Allow loopback origins** | Pages served from `localhost` are accepted. | Any local web server you happen to run becomes a way in. | Not recommended. |

**Recommendation: A**, with B noted as the way to extend it. The token is still required: the
`Origin` check is a second barrier, not the first.

**Answer in one line:** `D6: A` / `B` / `C`.

**Outcome (2026-12-28): A** (package). Same as recommended. B is deferred to an issue.

## D7. What rules apply to HTTP clients?

**The question.** The policy core knows one profile, `local`, and refuses a policy that names any
other (R-C2). Issue #90 asks for a remote profile so that you can grant a remote agent less.

| Option | What it means | Cost and risk | For a real user |
| --- | --- | --- | --- |
| **A. One `remote` profile for all HTTP clients** | Your policy file gains a second set of rules, `remote`. It starts empty, so every HTTP call is denied until you write a rule. Local clients keep `local`. | A change to the core, the policy document format and its tests. It meets #90's "done when". All HTTP clients get the same rules, though the log tells them apart (D9). | "My local assistant may search and ask to read. Anything over HTTP may only search the inbox." |
| **B. A profile per client** | Each client name has its own rules. | A, plus a policy format with any number of profiles, and rules for a client that is revoked and re-added. More ways to write a wrong policy. | "The home server may search; the phone agent may nothing." |
| **C. HTTP clients share `local`** | No policy change. | Against #90 and the direction. A remote agent gets whatever a local one has. | Not recommended. |

**Recommendation: A now, B later.** In both, the tool list an HTTP client sees is the list its
profile allows. The MCP specification permits a tool list to differ "by the authorization
presented on the request" (R-M7), so this is on firmer ground than the per-caller lists that #9
questions for local sockets.

**Answer in one line:** `D7: A` / `B` / `C`.

**Outcome (2026-12-28): A** (package). Same as recommended. B is deferred to an issue.

## D8. May a remote agent ever read a message body without you approving it?

**The question.** Today a policy may say "allow", "ask" or "deny" for each operation. Should the
remote profile be allowed to say "allow" for reading a message?

| Option | What it means | Cost and risk | For a real user |
| --- | --- | --- | --- |
| **A. A ceiling: remotely, search may be allowed; read is ask or deny** | A policy that says "allow" for `mail.read` in the remote profile is refused when loaded. | One more rule in the policy loader, and one more thing to explain. A stolen token can search headers but can never read a body without you. | You are always at the keyboard for a remote read. An unattended remote agent can search, not read. |
| **B. No ceiling** | The remote profile can say whatever `local` can. | Nothing to build. A stolen token plus an "allow" rule reads your mail with nobody watching. | Full freedom, including the freedom to regret it. |
| **C. Search needs approval too** | Remotely everything is "ask" or "deny". | Search asks you every time: #107's flood becomes the normal case. | Too noisy to use. |

**Recommendation: A.** It can be lifted later by a decision; a body once sent cannot be recalled.
No send, delete, attachment, shell or script tool is added in any option.

**Answer in one line:** `D8: A` / `B` / `C`.

**Outcome (2026-12-28): not A.** In your words: "we should allow a user to define access rules that would permit it, but not by default". This is option B with the default unchanged: no ceiling in the engine; the `remote` profile is empty until you write rules; you may write a rule that allows a remote read outright. **This differs from the recommendation.** What it requires is listed at the top of this document. No confirmation step is added; the documentation carries the warning.

## D9. How does the audit log mark these calls?

**The question.** Every record names its caller as `local-<n>`, the number of the connection
(R-C5). Issue #90 asks that the log tell remote calls apart.

| Option | What it means | Cost and risk | For a real user |
| --- | --- | --- | --- |
| **A. Same record shape, new caller form** | The caller field reads `remote-<client name>-<n>`. Client names are yours, limited to lowercase letters, digits and hyphens, so nothing a caller wrote enters the log. New events record a client added, revoked, and a refused credential (counted, not one line each). The format version stays 1, as when spec 011 added words. | Small. Anything that parses the caller field as `local-<n>` must learn the new form. | `grep remote-` shows everything that came over HTTP, and which client. |
| **B. New fields, new format version** | Add `origin` and `client` members; version becomes 2. | Cleaner to parse; every reader and test of the log changes; old and new lines differ in one file. | The same information, tidier. |
| **C. A separate log file for HTTP** | | Two files to keep in order; "if a record cannot be written, calls are denied" needs defining twice. | Not recommended. |

**Recommendation: A.** In every option: no token, no header value, no address a caller chose, no
search text and no message content is ever logged.

**Answer in one line:** `D9: A` / `B` / `C`.

**Outcome (2026-12-28): A** (package). Same as recommended.

## D10. When has a remote caller "gone", and how long may a request wait?

**Not a question:** you still approve at the device, in `sammy owner`, and nowhere else. No
approval can arrive over HTTP. That is an invariant.

**The question.** Spec 011 closes a waiting request when its caller's connection ends. Over HTTP
each request is its own exchange, and the MCP specification says that closing the response is
the cancellation; no cancel message exists on this transport (R-M3).

| Option | What it means | Cost and risk | For a real user |
| --- | --- | --- | --- |
| **A. Gone means the request's connection closed** | While a read waits for you, the access point holds the response open. If the agent closes it, or it fails, the request closes as `caller_gone`/`abandoned`, exactly as locally. The waiting time is the service's existing one (45 seconds unless you set it, at most 10 minutes). | Reuses spec 011's mechanism and words. One gap: if a forwarder sits between the agent and Sammy, Sammy sees the forwarder's connection, and whether a forwarder closes it promptly when the agent leaves is unverified. Where it does not, the waiting time is the only bound. Network equipment may also cut a quiet connection before you answer; the answer may need to trickle "still waiting" marks, which is a plan matter. | An agent that gives up disappears from your list within about a second. You have the usual 45 seconds. |
| **B. A, with a separate, longer wait for remote requests** | A second option sets how long a remote request may wait. | One more knob. Longer waits mean more requests sitting in your list. | Useful if you are often away from the keyboard when a remote agent asks. |
| **C. Answer at once, let the agent ask again later** | The call returns "pending"; a later call collects the result if you approved. | An approval would then outlive the request that asked for it. That is what spec 011 removed. | Not recommended. |

**Recommendation: A.** It also settles, for HTTP only, the first half of #106: over HTTP the
close *is* the cancellation. #106 stays open for stdio. The "last check" window that spec 011
documents (a caller that leaves after your approval still has the message read once) applies
unchanged.

**Answer in one line:** `D10: A` / `B` / `C`.

**Outcome (2026-12-28): A** (package). Same as recommended.

## D11. One process or two?

**The question.** Where does the listening code live?

| Option | What it means | Cost and risk | For a real user |
| --- | --- | --- | --- |
| **A. Inside `sammy serve`** | A new option on the service turns the listener on. | Simplest to run. The program that holds your policy and talks to your mail now also parses bytes from the network. "Makes no network connection" can no longer be said of the service (D13). A fault in the HTTP code is a fault in the service. | One command. |
| **B. A second command, `sammy http`, in the same program** | You start it yourself, as you start `sammy owner`. It listens, checks the shape of each request and passes it to the service over a local socket only your account can open, as `sammy bridge` does. The service still decides everything. | The service keeps no network code and can be shown not to. The service must learn that calls from the access point are `remote` and which client sent each one. That means a second local entry point or a small handshake, and it means deciding which side checks the token (recommended: the service, so the access point holds no list of secrets and decides nothing). A crash of the access point cannot take the service or local clients down. Two things to start. | Two commands. If you never run the second, nothing listens. |
| **C. A separate program with its own dependencies** | As B, but built as its own executable, so that libraries it needs never enter `sammy`. | As B, plus a second executable to build, release and verify. Only worth it if D12 is answered with a library stack. | Two programs to install. |

**Recommendation: B** (C if D12 is answered B or C). It keeps the strongest claim for the part
that matters most, and follows the shape the product already has: the bridge is an edge that
copies and decides nothing. The exact way the access point tells the service "this is client X"
is for the plan; the requirement is that nothing an HTTP caller writes can select the `local`
profile or another client.

**Answer in one line:** `D11: A` / `B` / `C`.

**Outcome (2026-12-28): C**, because D12 was answered with a library stack. **This differs from the first recommendation (B)** and is what the recommendation named for that case. How the separate program is packaged (a member of the product's workspace or a workspace of its own, and how the Rust 1.85 check treats it) is a plan question; the constraints are in spec FR-049.

## D12. How much new code from outside?

**The question.** The product today depends on two outside libraries, `serde` and `serde_json`,
and locks 16 packages in all (R-C8). Its MCP layer is hand-written. The policy core depends on
nothing. An HTTP server is the largest addition the project has considered.

| Option | What it means | Cost and risk | For a real user |
| --- | --- | --- | --- |
| **A. No new library: a small hand-written HTTP/1.1 server** | It accepts only what MCP needs: `POST` to one path, a stated body length, bounded headers, one request per connection, a JSON or event-stream answer. Everything else is refused. | No new dependency; the release checks stay simple. The risk is ours: a parsing mistake is a security bug, and a forwarder in front of it makes disagreements about where a request ends dangerous ("request smuggling"); refusing chunked bodies and reusing no connection removes most of that. Some real client may send something this refuses (unverified). No TLS is possible, so D5 must be A. A hash for D3 must also be hand-written or the one small library allowed in. | Nothing visible, unless their client is one this strict server refuses. |
| **B. One HTTP library, our own MCP layer** | A well-used HTTP library and its async runtime handle the bytes; Sammy's existing MCP code answers. | Tens of new locked packages (not counted; unverified). An async runtime enters a program that has none. Parsing is somebody else's tested code. | More clients likely to work unchanged. |
| **C. The MCP SDK and a web framework, as the prototype used** | `rmcp` with `axum` and `tokio`. | The prototype's lock file holds 203 packages (it also has TLS and a test client). The SDK needs a newer Rust than the product declares (1.89 against 1.85). It is a second MCP implementation beside the hand-written one: the prototype already found one input the two decide differently (#27), and the SDK repeats caller input in some errors (#26). | Closest to what other MCP servers do. |
| **D. A small threaded HTTP library** | A minimal server library without an async runtime. | None was evaluated; unverified whether one fits the rules (no `unsafe` of our own is required of dependencies, but each would need review). | Unknown. |

**Recommendation: A, inside a separate command (D11 B), with a stated fallback to B** if a real
client is shown unable to talk to it. The reason is the project's own rule: the fewer parts, the
more of them can be read and tested. It is the riskier choice for interoperability and the safer
one for supply chain; if you weigh those the other way, choose B with D11 option C.

**Answer in one line:** `D12: A` / `B` / `C` / `D`.

**Outcome (2026-12-28): C.** You answered "library", and then chose the official MCP SDK (`rmcp`, with `axum` and `tokio`) over option B, after being told the costs: about 200 locked packages, Rust 1.89 against the product's 1.85, and two MCP implementations side by side that spec 009 showed can disagree (#27). **This differs from the recommendation (A).** What it requires is listed at the top of this document. The "203 packages" in the table above is the prototype's whole workspace; a server-only count has still not been made.

## D13. What does SECURITY.md say afterwards, and what do the release checks assert?

**The question.** SECURITY.md says Sammy "makes no network connection". The release
verification backs it with a source scan (VC05), samples of a running service's sockets (VC09)
and a planned system-call trace (#101).

| Option | The claim becomes | The checks must then assert |
| --- | --- | --- |
| **A. A claim per program** (needs D11 B or C) | "`sammy serve` and `sammy bridge` open no network socket. `sammy http` runs only if you start it. It listens on the loopback address and port you give, and connects only to the service's local socket. No part of Sammy connects to another machine." | VC05: every source but the access point's is held to today's rule unchanged; the access point's sources may name a listener and nothing that connects outward or resolves names. VC09 and #101: the service and bridge hold only local sockets, as now; the access point holds exactly one listening network socket, bound to the loopback address given, and makes no outward `connect` to a network address. A new row: started with a non-loopback or wildcard address, it refuses to start. A new row: without `sammy http`, nothing listens. |
| **B. One claim for the whole program** (D11 A) | "Sammy listens only where you say, and connects nowhere." | VC05 allows listener names in the service. VC09 and #101 accept one listening network socket in the service when the option is given and none when it is not. The service can no longer be shown free of network code. |
| **C. Keep the sentence; call the access point something else** | Unchanged text, with the access point described as "not part of Sammy". | Honest only for D11 C, and even then it reads as a dodge. Not recommended. |

**Recommendation: A.** Two more sentences change with it: "Sammy stores no credentials" (D3),
and "Telling clients or agents apart" (true for local clients; no longer true over HTTP). The
constitution's line "the device MUST NOT need a public listening port" stays true under D4 A; if
D4 is answered B, a one-line clarification of the constitution should go in the same pull
request, by your approval.

**Answer in one line:** `D13: A` / `B`.

**Outcome (2026-12-28): A** (package). Same as recommended. The program named `sammy http` in the table above is now a separate program whose name the plan chooses.

## D14. What limits stop abuse?

**The question.** The MCP specification says servers MUST rate limit tool calls (#36). Today
nothing limits how fast a caller can put requests in front of you (#107), and 16 idle
connections can lock every local client out (#53). A network listener makes each of these
easier to reach.

| Option | What it means | Cost and risk | For a real user |
| --- | --- | --- | --- |
| **A. Fixed limits, compiled in, separate from local clients** | A cap on connections to the access point that does not use up the 16 local places. A short time limit to send a request. A cap on request size. A cap on calls per client per minute. At most one request per client waiting for you at a time, and a cap on how many a client may put in front of you per minute. Repeated bad tokens slow the answers down. Over a limit: a "too many requests" answer, and one counted line in the log, not one line per request. | The numbers are guesses until a real agent is run; they are proposed in the plan and listed in the README. | A runaway or hostile remote agent cannot bury your console or shut out your local assistant. A very busy legitimate agent may hit a limit. |
| **B. Limits you set per client** | As A, with the numbers in your policy or options. | More to configure and to get wrong. | Tunable. |
| **C. No limits in the first version; document it** | | Leaves #36, #53 and #107 worse than they are today. | Not recommended. |

**Recommendation: A.** It fixes #107 and #53 for HTTP clients only. Whether the same limits then
apply to local clients is for those issues, not this feature.

**Answer in one line:** `D14: A` / `B` / `C`.

**Outcome (2026-12-28): A** (package). Same as recommended. With D8's answer, calls that a remote rule allows outright are bounded only by the calls-per-client limit.

## D15. Which MCP revisions?

**The question.** Sammy answers one revision of MCP, 2026-07-28, and refuses the older
`initialize` handshake (R-C6). That revision removed sessions and made every HTTP request stand
alone, which suits a small server. Agents built before it open with `initialize`.

| Option | What it means | Cost and risk | For a real user |
| --- | --- | --- | --- |
| **A. Only 2026-07-28** | Same as the stdio path. | Nothing extra. An agent that has not moved to this revision is told "unsupported version" and cannot connect. How many agents that is: unverified. | Works or fails clearly, at the first request. |
| **B. Also one older revision** | The access point also speaks the 2025 form: a handshake, session identifiers, a second kind of stream. | Roughly doubles the protocol surface and adds state per client. The local path would then differ from the HTTP path. | More agents connect. |

**Recommendation: A**, and try your intended agent first (fact 2). If it only speaks the older
form, that is the single finding most likely to change this whole plan, and it is better learned
before building.

**Answer in one line:** `D15: A` / `B`.

**Outcome (2026-12-28): A**, in your words "latest for now". Same as recommended. Because of D12, this now has to be enforced against an SDK that knows older revisions. B is deferred to an issue.

## D16. What is in the first version?

**Recommended slice** (it is the "A" of most rows above):

1. macOS and Linux only. Windows is parked (#48).
2. Off unless you start it. The stdio path through `sammy bridge` is untouched and stays the
   default.
3. A separate `sammy http` command, loopback only, plain HTTP, one MCP path.
4. A token per client, added, listed and revoked in `sammy owner`; hashes kept in a file only
   you can read.
5. One `remote` profile, empty by default; search may be allowed; a read always asks you.
6. Every request with an `Origin` header refused; `Host` checked.
7. The audit log names remote calls and their client.
8. A waiting request closes when its HTTP request's connection closes; same waiting time as today.
9. Fixed limits, separate from local clients.
10. MCP 2026-07-28 only; tools `mail.search` and `mail.read` only; nothing new exposed.
11. Tests on loopback with the synthetic mail store, including the same cases answered over
    stdio and over HTTP and compared.
12. SECURITY.md, README and the release checks reworded to the claim of D13, with rows that can
    fail.
13. A written, numbered checklist for reaching the access point from a second device through a
    private network's forwarder, every step marked "not observed" until a person runs it.

**Deferred, each as a tracked issue:** hosted agent products and a public address; OAuth; TLS
inside Sammy; binding a non-loopback address; a profile per client; the private network's
identity as an extra lock; older MCP revisions; change notifications over a long-lived stream;
token expiry; the same limits for local clients; Windows.

**What the slice lets a real person do:** run an agent on the same computer, or on another of
their devices on their private network, give it a URL and a token, and let it search the mail on
their laptop and ask to read a message, with the laptop's owner approving each read at the
laptop. **What it does not:** connect a hosted agent product.

**Answer in one line:** `D16: as recommended`, or the numbers to drop or add.

**Outcome (2026-12-28): the recommended slice with these changes.** Item 3: the HTTP access point is a separate program built on the official MCP SDK, not a `sammy http` command in the same program. Item 5: one `remote` profile, empty by default; what it allows is yours to write, including a read without asking. Added: the parity requirements between the stdio path and the HTTP path (item 11 now includes every request the stdio path refuses). Everything else stands.

## Issues this would need

None was filed in this run, and none after the answers either. With the answers of 2026-12-28 all ten below are still needed. D8's answer adds none (the ceiling is not built). D12's answer adds none here; its verification items are in research R-S7 and belong to the plan.

1. Reach the HTTP access point from a hosted agent product: public address, OAuth, who can read the traffic (D1 B, D2 B; relates to #92, #95).
2. Try one real HTTP-capable agent against the access point and record revision, sign-in and headers it needs (relates to #51).
3. Bind a named non-loopback address behind a second switch (D4 B).
4. Terminate TLS in the access point with an owner-supplied certificate (D5 B).
5. A profile per HTTP client (D7 B).
6. Accept the private network's identity as an extra condition on a token (D2 D).
7. Token expiry and "last used" (D2).
8. An allow-list of browser origins (D6 B).
9. Observe whether a forwarder closes its connection to the access point when the remote caller leaves (D10).
10. Older MCP revisions over HTTP (D15 B).

Issues that this feature would touch and should be told so: #102 (settled in part), #90
(settled: D7 and D9 are A), #27, #26, #32 and #33 (they now apply to the product's HTTP path, not only to prototypes), #9 (answered for HTTP), #36, #53 and #107 (answered for HTTP
clients only), #106 (answered for HTTP only), #101 (its check changes shape), #8, #92, #95 and
#96 (stay parked with the relay).
