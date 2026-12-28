# Decisions for the maintainer: serving a hosted agent

**Feature**: `specs/014-hosted-agents` | **Spec**: [spec.md](./spec.md) | **Evidence**: [research.md](./research.md) | **Issue**: #111 | **Date**: 2026-12-28

**Status: open. None of these is answered.** Nothing was built or run for this document. Each
decision ends with a line you can answer in a few characters.

## The short version

You want to point an agent that runs in a vendor's cloud at Sammy. Spec 012 cannot serve it,
because that agent is not on your private network. Serving it means three new things: an
address the public internet can reach, a sign-in the agent can perform, and a clear answer to
"who can read my mail on the way".

My candid summary, before the detail:

- **One fact decides most of this and nobody here has it: what your agent product actually
  needs.** Can it send a fixed token, or must it sign in with OAuth? Which MCP revision does it
  speak? If it accepts a fixed token, most of the hard work below is not needed for a first
  try. If it insists on OAuth, somebody must run a sign-in service, and that is a real project.
  **Finding this out is step zero. It costs you an hour with the product's own documentation or
  settings page. I could not look it up from here and I will not guess.**
- **Sammy should not provide the public address.** You said so for the relay ("just use
  tailscale or similar"), and the same reasoning holds. Sammy stays on loopback. You publish it
  with a tool you already run. Sammy's job is to say plainly which kinds of tool let someone
  else read your mail, and to refuse everyone who has not signed in.
- **On a public address, I recommend a read is always "ask", at least at first.** This differs
  from what you chose for the private network (spec 012, D8). The reason is below (D4).
- **Honest timing: not yet for code.** Spec 012 is not built, and this stands on it. What can
  start now is step zero and these decisions.

## Words used here

| Word | Meaning here |
| --- | --- |
| **HTTP access point** | Spec 012's opt-in program on your computer that listens for MCP requests over HTTP, on loopback. It is never called a "gateway". "Gateway" in this repository means only the parked relay of spec 009. |
| **Hosted agent** | An agent that runs on a vendor's machines, not on yours. It calls out from the vendor's data centre. |
| **Public address** | An `https://` address that any machine on the internet can connect to. |
| **NAT** | What a home router does: your devices share one outside address, and nothing outside can start a connection to your laptop. It is why a laptop has no public address of its own. |
| **TLS** | The encryption behind `https://`. Whoever **ends** it (holds the key at their end) sees your requests and results in plain text. |
| **Route** | How a connection gets from the internet to the loopback port on your laptop: a tunnel, a forwarder, a relay or your router. |
| **OAuth** | A standard sign-in flow. The agent's program sends you to a sign-in page, you agree, and the program gets a short-lived token. |
| **Authorization server** | The service that runs that sign-in page and hands out the tokens. Somebody has to run it. |
| **Resource server** | The service that accepts those tokens and checks them. Here: Sammy's HTTP access point. |
| **Access token** | The short-lived secret an OAuth client sends with each request. |
| **Fixed token** | Spec 012's credential: a long random secret that Sammy makes once per client and that does not expire. |
| **Identity provider** | A company's or product's sign-in service that can act as an authorization server for other services. |
| **Stand-in authorization server** | A small test helper that makes test tokens. It lets tests check Sammy's side without a real sign-in service. |
| **Profile** | A named set of rules in your policy. Spec 012 adds `remote` beside `local`. |

## Four facts that shape every answer

All from [research.md](./research.md), with sources there.

1. **What your agent product needs is unknown.** No real MCP client has ever been run against
   Sammy (#51). Nothing was retrieved from any product. This document makes no claim about any
   named product.
2. **The MCP SDK you chose does not check sign-ins for a server.** Its OAuth code is for
   clients (read in its source, version 3.17.0, which is also the newest). Checking tokens would
   be Sammy's own new code, or one more outside package, and it would face strangers.
3. **The MCP specification splits sign-in into two jobs.** The MCP server only has to *check*
   tokens and say where to get one. A separate authorization server *issues* them, and the
   specification does not care who runs it. Checking is small and testable. Issuing is a
   product in itself.
4. **Whoever ends TLS reads everything.** That is the same question as #95 (the relay that
   reads every argument and result). For one private network product, its source says the
   encryption for its public mode ends **on your device**, so the vendor carries scrambled
   bytes (read in source; not observed). For third-party tunnels in general, the usual
   arrangement is that the service ends it and can read everything (from familiarity; not
   verified). And always: **the hosted agent product and its model provider read every result
   Sammy gives that agent.** That is what using a hosted agent means.

## Summary of recommendations

| # | Question | Recommendation |
| --- | --- | --- |
| **0** | What does your agent product need? | **Find out first.** Nothing else here can be finished without it. |
| D1 | How does the laptop get a public address, and who may read the traffic? | A: Sammy provides none and stays on loopback. Documents only routes where encryption ends on your device. |
| D2 | Who issues sign-in? | B: a sign-in service you already have or rent; Sammy only checks tokens. Not Sammy's own. A fixed token (C) only for a first try with synthetic mail. |
| D3 | May the HTTP program connect out to check a sign-in? | A: no. You give it the key in a file. |
| D4 | May a public caller ever read without asking? | B: no, for now. Own rules for public callers; a read is "ask" or "deny". |
| D5 | How do you approve when away? | A: you do not; it is denied. Plus a documented, unbuilt way to reach your owner console over your private network. |
| D6 | What limits and lockouts? | B: spec 012's limits, plus the access point stops serving public callers by itself under attack until you resume it. |
| D7 | Must a person review the security first? | A: yes, before any document says Sammy serves hosted agents. |
| D8 | Does the constitution need rewording? | B: yes, one clarifying sentence. |
| D9 | What is the smallest honest first slice? | Step zero, then the "check sign-ins" slice (A), or the fixed-token trial (C) if step zero allows it. |
| D10 | Do this now, or later? | B: decisions and step zero now; code after spec 012 is built and has been used. |

---

## Step zero. What does your agent product need?

This is not a design decision. It is a fact to collect, and only you can collect it (I cannot
reach the product's documentation from here, and a trial needs your account).

Please find out, from the product's own documentation or its "add an MCP server" screen:

1. Can you give it a **fixed token or header** for a server, or does it only do the OAuth
   sign-in?
2. If OAuth: does it let you **type in a client ID** for the server (pre-registration), or does
   it expect to register itself?
3. Which **MCP revision** does it speak? Sammy answers only the newest, 2026-07-28 (spec 012,
   D15).
4. How long does it **wait for an answer** to one tool call? An "ask" read waits for you for up
   to 45 seconds by default.
5. Does it need the server at an address with a **certificate from a public authority**, on
   port 443?

**Why it matters.** If the answer to 1 is "fixed token is fine", a first try needs no sign-in
work at all (D2 option C). If it is "OAuth only", someone must run an authorization server (D2
A or B). If the answer to 3 is "an older revision", the agent cannot talk to Sammy at all until
spec 012's D15 is revisited, and nothing below helps.

**Answer:** paste what you find into issue #111.

---

## D1. How does the laptop get a public address, and who may read the traffic?

**The question.** Your laptop is behind NAT. Something has to give it an address the vendor's
machines can reach. Each way of doing that puts a different party on the path.

| Route | Who ends TLS and can read your requests and results | What it costs and risks | When the laptop sleeps |
| --- | --- | --- | --- |
| **1. Your private network's public mode** (Tailscale calls it Funnel: "open to the entire internet") | A program on **your device**, per that product's source. The vendor carries encrypted bytes. The vendor owns the name, so you trust it not to pose as your device. (Read in source; not observed.) | You probably run it already. Cost and plan limits: not looked up. The hop says nothing about who is calling. | Nothing answers. |
| **2. A third party's tunnel service** | Usually **the service** (from familiarity; not verified). If so, it reads everything, like the parked relay of #95, but run by someone else. | Easy to set up. A company you may not otherwise trust sees your mail fields. | The service answers with an error of its own. |
| **3. A small server of your own as a relay** | **Your server**, if it ends TLS. **Your device**, if the server only passes the encrypted connection through. | A rented server to patch and watch, for as long as you use this. Nobody else on the path. | The connection fails. |
| **4. Your router** (port forwarding, a certificate, a name that follows your home address) | A program **on your laptop**. Nobody else. | No middle party. But the laptop gets a port on the open internet, your home address is exposed, and Sammy could no longer be loopback-only. Fails if your internet provider gives you no public address. (All from familiarity.) | The connection times out. |

Against the constitution's sentence "the device MUST NOT need a public listening port": in
routes 1 to 3 nothing on the laptop listens on a public address; the laptop connects outward and
Sammy stays on loopback. Route 4 is a public listening port on the laptop. See D8.

**What Sammy does about it** is the actual decision:

| Option | What it means | Cost and risk |
| --- | --- | --- |
| **A. Sammy provides no route and stays on loopback. It documents the requirement and describes only routes where encryption ends on your device** (route 1 as read; route 3 with pass-through). Tunnels that end TLS themselves are named as "this party reads your mail; not for a real mailbox". | No new network code in Sammy. You pick and run the route. A manual checklist has a step: "check from outside where TLS ends". | Sammy cannot detect which kind of route you chose. The protection is a document and your own check. |
| **B. As A, but every route is described neutrally** and the choice is left to the owner. | The same code. | Owners will pick the easiest route, which is usually one that reads everything. |
| **C. Sammy ends TLS itself** (issue #112), so that any route that just passes bytes gives encryption all the way into Sammy. | A TLS library and certificate handling inside the HTTP program. Getting a certificate automatically needs outward connections, which spec 012 forbids; so you would supply the certificate by hand and renew it. | More code facing strangers. Closes the "forwarder on the device reads it" gap, which is small (it is your own machine). |
| **D. Route 4, with Sammy listening beyond loopback.** | Undoes spec 012's D4 (loopback only) and needs C as well. | The most exposed option, and the one that plainly contradicts the constitution. |

**Recommendation: A.** It matches what you said about the relay: use the network tool you
already have. It keeps spec 012's loopback rule and adds no network code. It is honest about
its limit: Sammy cannot stop you choosing a route that reads your mail, so it must tell you
which do. C is a reasonable later step if you want certainty that does not depend on the route.
I would not do D.

**In practice (A):** you run one command of your private network tool to publish the loopback
port, then tell Sammy "you are published at `https://…`". Sammy needs that name to check that a
sign-in was made for it and to accept requests that name it.

**Answer in one line:** `D1: A` / `B` / `C` / `D`.

---

## D2. Who issues sign-in, and what must you set up?

**The question.** A hosted agent has to prove who it is on every request. Spec 012 uses a fixed
token per client. The MCP specification says HTTP servers *should* use OAuth instead (it is
optional). With OAuth, an authorization server issues short-lived tokens. Somebody runs it.

| Option | What it means | What you must set up | Cost and risk |
| --- | --- | --- | --- |
| **A. Sammy runs its own authorization server, on your laptop** | Sammy grows a sign-in page, token issuing, key storage, and a way for agent products to register themselves. | Least for you, in theory: nothing outside Sammy. | **Large.** A second security product inside Sammy, all of it open to strangers before any sign-in. The registration method the specification prefers makes the server fetch a web address that the *caller* names: an outward connection chosen by a stranger, on your laptop. It needs its own public HTTPS address. Almost none of it can be shown working without a real agent product. |
| **B. A sign-in service you already have or rent** (an identity provider) | Sammy only checks tokens: was this issued by the service I was told about, for my address, and is it still valid? Then it looks up which client you registered for it. | You create an entry for Sammy at that service, arrange how the agent product is known to it, and give Sammy the service's name and its public key. | **Medium for Sammy, real work for you.** Sammy's part is bounded and testable with a stand-in. The service decides who gets a token, so you trust it for *who gets in*; your policy on the laptop still decides *what they may do*. Whether a given service supports what the specification needs (tokens tied to one address) is unknown until you pick one. |
| **C. No OAuth: spec 012's fixed token, over the public address** | The agent product stores the fixed token and sends it each time. No authorization server exists. | Nothing new. | **Smallest, and weakest.** Works only if your product accepts a fixed token (step zero). The token never expires (spec 012, D2), lives on the vendor's servers, and now works from anywhere on the internet. Not what the specification recommends. |
| **D. Both B and C** | Each hosted client is registered as one kind or the other. | As B, or as C. | Two sign-in paths to test and to keep correct. |

**Recommendation: B as the design to aim for; C only as a first try with synthetic mail, if
step zero says your product accepts a fixed token. Not A.**

Why not A: it is the option where Sammy stops being a small program that guards mail and
becomes an identity product too. It also breaks "connects nowhere" in the worst way. If it ever
becomes necessary it deserves a specification of its own (spec FR-031).

Why C is tempting and why I hedge it: it could let you see a hosted agent search synthetic mail
through Sammy soon after spec 012 exists, with almost no new code. That would teach more than
any document. But a never-expiring secret on a public address is the weakest thing in this
whole design. If C is used for anything real, token expiry (deferred in spec 012) and D4's
"ask only" should come with it.

**Fixed points whatever you choose:** a valid sign-in alone grants nothing; it must match a
client you registered at the owner console. Revoking that client on the laptop works at once,
whatever the token says. Nothing in a token can widen what your policy allows.

**Answer in one line:** `D2: A` / `B` / `C` / `D`, or `D2: wait for step zero`.

---

## D3. May the HTTP program connect outward to check a sign-in?

**The question** (only if D2 is B or D). To check a token, Sammy needs the authorization
server's public key. Spec 012 says no program of Sammy connects to another machine, and
SECURITY.md will say so (spec 012, D13).

| Option | What it means | Cost and risk |
| --- | --- | --- |
| **A. No. You copy the key into a file.** | "Connects nowhere" stays true and stays checkable. | When the sign-in service changes its key, sign-ins are refused until you replace the file. Some services change keys on a schedule; how often is unknown per service. |
| **B. Yes, to the one sign-in service you named, to fetch its keys.** | Keys refresh themselves. | An HTTP client, a TLS stack and their packages enter the HTTP program. The claim becomes "connects only to this one host". The release check that proves "no outward connection" must be rebuilt around an exception. |
| **C. Yes, and ask the service about every token.** | Works with services that issue tokens Sammy cannot check by itself. | Every call to Sammy causes a call to the service. The service learns when your agent uses your mail. If the service is down, nothing is served. |

**Recommendation: A** for a first version. It keeps the strongest claim Sammy has, and the cost
is an occasional manual step that fails closed (nobody gets in) rather than open. Move to B only
if a real service's key changes make A unworkable. I would avoid C.

**Answer in one line:** `D3: A` / `B` / `C`.

---

## D4. May a caller on the public address ever read a message without asking you?

**The question.** In spec 012 you decided (D8): "we should allow a user to define access rules
that would permit it, but not by default". That was for agents on your own machines and private
network. Spec 012 also has **one** `remote` profile for all HTTP clients (D7). Put together
with a public address, an "allow" you wrote for your home server's agent would also apply to a
hosted agent, and to anyone who steals its sign-in from anywhere on the internet.

Two parts.

**Part 1: own rules for public callers.** I have written this into the draft as a requirement
(spec FR-032), because without it, publishing the access point silently widens rules you wrote
for something else. It does depart from spec 012's single `remote` profile. **If you disagree,
say so.**

**Part 2: what those rules may say about reading.**

| Option | What it means | Cost and risk | For you in practice |
| --- | --- | --- | --- |
| **A. Same as spec 012: you may write "allow"; nothing is allowed by default.** | Consistent with your earlier words. | Whoever holds a valid sign-in for that client reads every message the rule covers, with nothing shown on the laptop. On a public address "whoever" includes anyone who steals the token, and a sign-in service that issues one to the wrong party. A hostile message your agent reads could steer it to read more, unseen. | The hosted agent can read mail while you are away, if the laptop is awake. |
| **B. A read on the public path is "ask" or "deny". Never "allow".** The engine enforces it for public callers only. | A stolen sign-in yields search results (subjects, senders, dates) and prompts on your screen. It does not yield message bodies. | Differs from your D8 answer, on purpose, for this one kind of caller. Search can still be "allow". | The hosted agent can read a message only while you are at the laptop to approve it (see D5). |
| **C. "Allow" is possible, but only with a second, explicit switch when you start public access, and never with a fixed token.** | A middle path: your D8 words hold, with a deliberate extra step. | More to explain and to test. The risk of A remains once the switch is on. | As A, after one extra step. |

**Recommendation: B, for the first version on a public address.** I know you chose the other
way for the private network, and I am not asking you to revisit that. The difference here is
who can try: on your private network, an attacker must first be on your network. On a public
address, an attacker needs only the token, and the token sits on a vendor's servers. A message
body once sent cannot be recalled. "Ask" also happens to fit how a laptop behaves: if it is
awake, you are usually near it. If B proves too tight in real use, moving to C later is easy;
moving from A back to B after bodies have leaked is not.

If you choose A, I would ask for two things with it: OAuth only (no fixed token) for any client
whose rules allow a read, and the plain warning of spec 012's FR-027a repeated for the public
case.

**Answer in one line:** `D4: A` / `B` / `C`, and `own rules: yes` / `no`.

---

## D5. How do you approve when you are away from the laptop?

**The question.** The constitution says approvals come only through the owner's own interface,
separate from MCP. A hosted agent is the kind you use from your phone, away from the laptop.

| Option | What it means | Cost and risk |
| --- | --- | --- |
| **A. You cannot. An "ask" read is denied when the wait ends** (45 seconds by default, 600 at most). | Nothing new. The rule stays simple and true. | Away from the laptop, the hosted agent can search (if you allowed that) and cannot read. |
| **B. A, plus a documented way to reach your existing owner console from another of your devices over your private network** (for example a remote login to the laptop, then `sammy owner`). | No new code. Sammy documents it and says it is unverified. | You would be approving on a small screen, in a hurry. The approval still happens on the laptop, by you. Whether it is comfortable is unknown. |
| **C. Build a way to approve from your phone** (an app, or a push message). | A new product: a second interface, a way to reach your phone, usually a third-party push service that learns when you get requests. | Large. New parties on the path. Out of proportion to two mail tools. |
| **D. Approve in the agent's chat.** | **Not available.** Approval through MCP or through the agent is exactly what the constitution forbids: anything the model can write, the model can forge. | Listed only so that nobody proposes it later. |

**Recommendation: A, with B documented as an unbuilt, unverified path.** It costs nothing and
keeps the one rule that makes approvals worth anything. If you find in real use that you want
C, that is a feature of its own with its own issue.

**What this means with D4:** if D4 is B ("ask" only) and D5 is A, then a hosted agent reads
messages only when you are at the laptop. That is a real limit. It is also the honest shape of
"the device decides" for a device that sleeps in a bag.

**Answer in one line:** `D5: A` / `B` / `C`.

---

## D6. What limits and lockouts apply to public callers?

**The question.** Spec 012 gives each HTTP client fixed limits and slows down "that source"
after repeated wrong credentials. On a public address there is a catch: every request reaches
Sammy from a forwarder on your own machine, so **there is no trustworthy "source"**. The
forwarder may add a header with the caller's internet address, but any local program could
forge that header, and Sammy must not act on it. So a limit on bad sign-ins can only be global.

| Option | What it means | Cost and risk |
| --- | --- | --- |
| **A. Spec 012's limits, counted separately for public callers. Each bad sign-in is simply refused.** | Simple. | A stranger can hammer the access point for as long as they like. Each attempt runs the code that parses requests and tokens. The audit log grows (by counts, not lines). |
| **B. A, plus a trip switch: after a stated number of refused sign-ins in a period, the access point stops serving all public callers until you resume it at the laptop.** Local and private-network clients are unaffected. Also one cap on how many requests all public callers together may put on your screen per hour. | Fails closed, like the rest of Sammy. You see at the owner console that it tripped. | **Anyone can trip it on purpose** and shut your hosted agent out until you are back at the laptop. That is the price of having no source to blame. |
| **C. Rely on the route's own protection** (some tunnels and forwarders can limit or require a sign-in of their own). | No code in Sammy. | Depends on a product Sammy cannot see or test. Not a property Sammy could claim. |

**Recommendation: B**, with the limits fixed and compiled in as in spec 012 (D14). Given the
choice between "a stranger can lock my hosted agent out for an evening" and "a stranger can try
tokens against my mail all night", the first is the smaller harm, and it is the one you notice.
The numbers belong in the plan, each stated in the documentation and each with a test.

**Answer in one line:** `D6: A` / `B` / `C`.

---

## D7. Must a person review the security before any release claims this?

**The question.** Sammy's records say its code and tests were written by AI coding agents and
that no person ran them. For a loopback listener among your own devices, you accepted that with
labels like "unverified". A public address is different in kind: strangers will send bytes to
code nobody has read with a hostile eye.

| Option | What it means | Cost and risk |
| --- | --- | --- |
| **A. Yes. A named person reviews the part that strangers can reach** (request parsing in front of the sign-in check, the token check, the package used for tokens, the limits) **before any document says Sammy serves hosted agents.** Until then public access is labelled experimental and "not reviewed by a person". | An honest label, and a real second look where it matters most. | It needs a person with the skill and the time: you, or someone you ask. It delays any claim. |
| **B. No. The tests and the release checks are the evidence.** | Fastest. | The tests show the refusals the authors thought of. They do not show the ones they did not. |
| **C. A paid outside review.** | Strongest. | Money, and probably too early for a pre-release project with two tools. |

**Recommendation: A.** Not as ceremony: it is the cheapest thing on this page that addresses
the risk no test here can cover. It can be narrow (a few hundred lines in front of the sign-in
check). It fits principle VI: do not claim what was not observed.

**Answer in one line:** `D7: A` / `B` / `C`, and who.

---

## D8. Does the constitution need rewording?

**The question.** The constitution says: "Federation is opt-in. Local mode MUST keep working
when a gateway is down, and the device MUST NOT need a public listening port." Under D1 option
A, nothing on the laptop listens on a public address, the feature is opt-in, and local use does
not depend on it. So the sentence holds **in the letter**. But it was written when nothing
could reach the laptop from the internet, and after this feature something can, through
someone else's port.

| Option | What it means |
| --- | --- |
| **A. Leave it. The pull request explains why the sentence still holds.** | No amendment. A future reader may think the sentence promised more than it now delivers. |
| **B. Add one clarifying sentence** (a PATCH amendment), along the lines of: "No program of Sammy listens on a public address. An owner may publish the opt-in HTTP access point through a route they run; local use never depends on it." | The constitution says what is true. Amendments are yours to approve, by pull request. |
| **C. Read the sentence as forbidding any reachability from the internet, and do not build this.** | #111 is closed as "won't do". Your hosted agent is not served. |

**Recommendation: B.** A is defensible, but it leaves the constitution technically true and
practically misleading, which is the kind of gap this project exists to avoid. If D1 were
answered D (router, non-loopback), B would not be enough: that needs a real change to the
sentence.

**Answer in one line:** `D8: A` / `B` / `C`.

---

## D9. What is the smallest honest first slice?

"Honest" means: everything in it can be shown with synthetic mail on loopback, and everything
that cannot is written as a manual step marked "not observed".

| Slice | What is in it | What it lets you do | What stays unproven |
| --- | --- | --- | --- |
| **Step zero** (no code) | You find out what your product needs. | Choose between the slices below with a fact in hand. | Everything else. |
| **A. "Check sign-ins"** | The HTTP access point can, when you turn public access on: say where to sign in; check an OAuth token's issuer, address, validity and signature against a key file; map it to a client you registered; apply separate rules for public callers; apply D6's limits. Tested against a stand-in authorization server on loopback. The public address and the real sign-in service are yours to set up, from a written checklist. | With a real sign-in service and a route, connect a hosted agent that signs in with OAuth. | That any real product or service works with it. Every real-world step is "not observed" until you run it. |
| **B. A, plus one route written up end to end and tried by you**, with synthetic mail. | The documents and one filled-in checklist. | The first actual observation of a hosted agent using Sammy. | Other routes, other products. |
| **C. "Fixed token, published"** | No sign-in work. Only: the public address setting, separate rules for public callers, D6's trip switch, the documents. The agent uses spec 012's fixed token. | Try a hosted agent against synthetic mail soon after spec 012 exists, **if** the product accepts a fixed token. | OAuth entirely. And it is the weak option of D2. |
| **D. Everything, including Sammy's own authorization server.** | All of the above and D2 option A. | In theory, no outside sign-in service. | Most of it. Not recommended. |

**Recommendation: step zero now. Then C if your product accepts a fixed token, as a trial with
synthetic mail only; otherwise A. In both cases B's manual trial is what turns "specified" into
"seen once", and it is yours to run.**

**Answer in one line:** `D9: A` / `B` / `C` / `D`, or `D9: after step zero`.

---

## D10. Do this now, or after real use of the private-network version?

| Option | What it means | Cost and risk |
| --- | --- | --- |
| **A. Build the first slice now, alongside spec 012.** | Both arrive together. | Spec 012 is not built. This feature changes the same program. Designing the public path before the private one has run once risks building on guesses: the SDK's real behaviour over HTTP is still a list of things "to verify at plan time" (spec 012, research R-S7). |
| **B. Decide now; do step zero now; build after spec 012 exists and you have used it with one agent on your private network.** | This document and your answers are the work that starts now. Code follows when there is something to change. | Your hosted agent waits. In the meantime, the agent you want is not served. |
| **C. Do not do it.** Use hosted agents only with things that are not your mail, or run the agent yourself on a machine inside your private network. | No public exposure at all. | The use case in #111 is dropped. |

**Recommendation: B.** You said you do not want this filed and forgotten, and it should not be:
the decisions above and step zero are real work and can be done today. But code now would be
premature for three plain reasons. First, there is no HTTP program yet to add this to. Second,
the one fact that picks the design (step zero) is missing. Third, the private-network version
will teach things that change this one: how the SDK behaves, how a forwarder treats a dropped
connection, whether "ask" is livable. One middle idea worth considering under C: **an agent you
run yourself on a small machine inside your private network is already served by spec 012**,
with no public address at all. If the hosted product has a self-run form, that may be the
better answer to the original wish.

**Answer in one line:** `D10: A` / `B` / `C`.

---

## Where this conflicts with what is already decided

| What | Conflict | Where it is handled |
| --- | --- | --- |
| **Spec 012 D7** (one `remote` profile for all HTTP clients) | Public callers need rules of their own, or a private "allow" applies to them. | D4 part 1; spec FR-032. |
| **Spec 012 D8** ("allow" permitted for remote reads) | Recommended not to carry over to public callers, for now. Your call. | D4 part 2; spec FR-033. |
| **Spec 012 FR-007 and D13** (no program of Sammy connects to another machine) | Fetching a sign-in service's keys, or asking it about tokens, is an outward connection. Sammy's own authorization server would add more. | D3; D2 option A; spec FR-027, FR-052. |
| **Spec 012 D2** (fixed token, no expiry) | On a public address a never-expiring token is the weakest option. | D2 option C; follow-up on token expiry. |
| **Spec 012 FR-014** (every request without a credential is refused alike, revealing nothing) | OAuth discovery requires answering strangers with a pointer to the sign-in service. | Spec FR-021 limits what that answer may contain. |
| **Spec 012 D14 / FR-041** (slow "that source" after bad credentials) | Behind a forwarder there is no trustworthy source. | D6. |
| **Spec 012 D15** (newest MCP revision only) | A hosted product on an older revision cannot connect at all. | Step zero, question 3. |
| **Spec 012 D12** (the official MCP SDK) | No conflict, but no help: it has no server-side sign-in checking. | Research R-K. |
| **Constitution, "MUST NOT need a public listening port"** | Holds in the letter under D1 A to C; contradicted by D1 D. | D8; research R-N6. |
| **Constitution, principle I** (approval only at the owner's interface) | No conflict if D5 is A or B. D5 D is forbidden. | D5. |
| **Constitution, principle II** (identity only from a verified connection) | A tunnel's or forwarder's headers must never count. | Spec FR-009. |
| **Constitution, principle VI** (evidence over claims) | Most of the public path cannot be observed here. | D7; spec FR-064; research R-V. |
| **The parked relay (#95, #96)** | Not reopened. But "a middle party that reads everything" returns with any route that ends TLS itself. | D1. |

## Issues this would need

None was filed. Titles only.

1. Find out what the hosted agent product requires of an MCP server: sign-in, registration, revision, timeouts (step zero; relates to #51).
2. Check OAuth access tokens in the HTTP access point, tested against a stand-in authorization server (D2 B, D9 A).
3. Rules for public callers, separate from the `remote` profile (D4).
4. Stop serving public callers after repeated refused sign-ins, until the owner resumes (D6 B).
5. Document the routes to a public address and who can read the traffic on each, with a manual checklist (D1).
6. Observe on one real route where TLS ends, what a caller sees when the device sleeps, and whether the forwarder passes on a dropped connection (manual; D1, D9 B).
7. Review by a person of everything a stranger can reach in the HTTP access point, before any claim of serving hosted agents (D7).
8. Constitution: clarify "public listening port" for an owner-published access point (D8).
9. Decide whether the HTTP program may fetch a sign-in service's keys (D3 B).
10. Document reaching the owner console from another of the owner's devices over a private network (D5 B).
11. Expiry for fixed client tokens, required before a fixed token is used on a public address (D2 C; already listed as deferred in spec 012).
12. An authorization server inside Sammy (D2 A): only if chosen; needs its own specification.

Issues this touches and that should be told so when it is decided: #111 (this), #92 (same
missing piece, seen from the relay), #95 and #96 (stay parked; D1 restates their question for
routes), #102 (spec 012 is the base), #107 (answered for public callers by D6), #112 (D1 option
C), #115 (unchanged; a private network's identity says nothing about a public caller), #51 (no
real client has been run).
