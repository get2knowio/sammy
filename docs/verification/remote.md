# Paired remote device: verification record

**Feature**: `specs/009-paired-remote-device` (prompt SP-009) | **Date**: 2026-12-26 (UTC) |
**Branch**: `009-paired-remote-device`, over commit `ef43d21`

## 1. What this is

A **prototype outside the product**, in `experiments/remote/`. **Federation is not built in the
product and is not supported.** The `sammy` program gained no code, option, command or
dependency. The release record's federation verdict stays **`revise`**.

Written by AI coding agents in a Linux container. No person ran anything. macOS and Windows were
reached only through the hosted CI runners (section 12). All data is synthetic; every address was loopback.

Labels: **observed** (a test or a command here), **design** (stated by the design, not checked),
**documented** (taken from a source), **not observed** (with the reason).

## 2. The prerequisite

The prompt requires "viable federation findings in 01 and 03 and a passing 06".

| Prerequisite | What the record says | Met? |
| --- | --- | --- |
| Decision 01, F1 | `revise`: the approach stays with seven named changes; a prototype on synthetic data is the evidence that would move it | partly |
| Decision 03, remote | `revise`: a synthetic-data prototype against a small broker we own is allowed; no production path | partly |
| Spec 006 | built and merged; local checks pass on Linux and macOS in CI; unsupported on Windows (#48) | yes, on Linux and macOS |

**Finding: partly met.** So only an opt-in prototype was built, no verdict was changed, and
decisions 01 and 03 were not edited. The ContextForge recheck decision 03 asks for (#35) was not
done: it needs running a third-party gateway.

## 3. Outcome

**The prompt's pass criterion is partly met** ("the two paths return identical permitted fields
and the gateway cannot override a local denial"). The fields were identical for every fixture
case. No denial by policy or by the owner was overridden. But one refusal made locally is not
made remotely (item 2), so the two paths do not answer every input alike; and a request whose
caller has gone can still be approved and read (item 1).

**Observed on Linux x86_64 only.** For the committed fixture cases (23 search cases, 15 read
cases, the refusals of RQ03) the remote path returned what the local path returned (RQ01 to RQ06).
A hand-written gateway did not get past a local denial in RG01 to RG04, and a gateway rule naming
extra tools added none (RN02).

Two things were found that the design did not expect:

1. **A waiting read is not closed when its caller goes away** (#89). A cancel, a deadline, a lost
   link or a retirement stops the reply from reaching anyone, but the request stays in front of
   the owner, and an approval given afterwards makes the service read the message once and record
   it as `served`. This is product behaviour: closing `sammy bridge` does it.
2. **One input is decided differently remotely** (#27). An argument key given twice is
   `invalid_request` locally. The gateway's JSON parser keeps the last value, so remotely the
   call is decided as if the key had been given once. Policy still applies.

What this does **not** establish: that any real MCP client or cloud service can use it; that it
is safe on a real network or against a hostile machine; that the device can tell which remote
caller sent a request (it cannot); that a remote profile is a product feature; anything about
Windows; anything about Apple Mail or Outlook; or that a gateway is trustworthy.

## 4. Hosts and versions

Linux x86_64 container, kernel 6.18; `rustc` and `cargo` 1.101.0; MSRV check with 1.85.
Direct dependencies as resolved in `experiments/remote/Cargo.lock` (203 packages): `rmcp` 3.17.0,
`axum` 0.8.9, `tokio` 1.55.0, `rustls` 0.23.49 (`aws-lc-rs` 1.20.0, `aws-lc-sys` 0.48.0),
`tokio-rustls` 0.26.6, `rcgen` 0.14.12, `sha2` 0.10.9, `serde_json` 1.0.157, and for the tests
`reqwest` 0.13.5.

## 5. The parts and the protocol

The diagrams of `specs/009-paired-remote-device/contracts/protocol-diagram.md`. Arrows marked
CORRECTED differ from the design. The other branches were exercised by the rows of section 8
that name them; not every arrow has its own assertion.

### The parts and the hops

```mermaid
flowchart LR
    C[Remote MCP client]
    subgraph gw[Gateway process: loopback only]
        H[MCP over Streamable HTTP<br/>credential check, narrowing]
        L[Link acceptor<br/>TLS 1.3, both certificates]
        R[(pairings.json<br/>gateway key)]
    end
    subgraph dev[Device: listens on no network address]
        K[Connector process<br/>device key, pairing record]
        B[sammy bridge<br/>one per request]
        S[sammy serve for this pairing<br/>policy, approvals, audit]
        O[Owner console<br/>sammy owner]
        P[Mail provider<br/>synthetic store]
        S2[sammy serve, local use<br/>unaffected]
    end
    C -->|"hop 1: MCP 2026-07-28, HTTP POST, Authorization: Bearer"| H
    H --- R
    L --- R
    K ==>|"hop 2: the device connects outward; TLS 1.3; JSON lines"| L
    H -.->|"typed request, inside hop 2"| K
    K -->|"starts, writes one MCP line"| B
    B -->|"local socket, owner only"| S
    O -->|"owner's endpoint and key: never the connector"| S
    S -->|"authorized typed request only"| P
```

### Pairing

```mermaid
sequenceDiagram
    autonumber
    participant GO as Gateway operator
    participant G as Gateway
    participant OW as Owner
    participant K as Connector (pair)
    participant S as Device service
    GO->>G: offer
    G-->>GO: link address, gateway certificate, one-time code (120 s)
    GO-->>OW: the offer file, and the fingerprint by another channel
    OW->>K: pair --offer … --endpoint … --device …
    K->>S: tools/list through sammy bridge
    S-->>K: the tools the policy lists now
    K-->>OW: display: gateway address and fingerprint, device id, endpoint,<br/>tools, OS permission "not reported",<br/>"the gateway will read arguments and results"
    alt confirmation absent or wrong
        OW-->>K: anything else
        Note over K: nothing created, nothing sent, status 77
    else confirmed
        OW->>K: pair <last 8 of the fingerprint>
        Note over K: make key pair and certificate; store 0600
        K->>G: TLS 1.3, trusting only the offered certificate, no client certificate
        alt the gateway's certificate is not the offered one
            Note over K: handshake fails; code not sent; files removed
        else
            K->>G: enrol {code, device id, device certificate}
            alt code unknown, used or expired
                G-->>K: refused {bad_code}
                Note over K: files removed
            else
                Note over G: record pairing; mint credential; store its SHA-256
                G-->>K: enrolled {pairing}
                G-->>GO: paired {pairing, device id, credential} (shown once)
                Note over K: write pairing.json
            end
        end
    end
```

### One request

```mermaid
sequenceDiagram
    autonumber
    participant C as Remote client
    participant G as Gateway
    participant K as Connector (run)
    participant B as sammy bridge
    participant S as Device service
    participant O as Owner console
    Note over K,G: earlier: K connects with its certificate; G finds the pairing by it
    K->>G: hello {device id, description}
    G-->>K: welcome {connection value}
    C->>G: POST tools/call, Authorization: Bearer <credential>
    alt credential unknown or retired
        G-->>C: 401
    else tool hidden by the gateway's allow-list
        G-->>C: -32602 Unknown tool (device not contacted)
    else no arguments object (corrected)
        G-->>C: -32602 Invalid params (device not contacted)
    else no live link for that pairing
        G-->>C: -32001 device unavailable (nothing queued)
    else
        G->>K: call {id, connection, device, ttl_ms, tool, arguments}
        alt wrong connection, wrong device, seen id, bad ttl, too many in flight, pairing record gone
            K-->>G: refused {why}
            G-->>C: -32003 device refused
        else
            K->>B: start; one MCP line (fixed client metadata)
            B->>S: bytes
            Note over S: policy now; deny by default
            opt the rule asks
                S->>O: pending
                O-->>S: approve or deny (or revoke, or nobody)
            end
            Note over S: revocation rechecked; provider asked only if authorized; audit written
            S-->>B: one reply line
            B-->>K: one reply line
            Note over K: still wanted? not cancelled, time left, same link, pairing present
            K-->>G: result {id, connection, reply}
            G-->>C: the reply's result or error, unchanged
        end
    end
```

### Interruptions

```mermaid
sequenceDiagram
    participant C as Remote client
    participant G as Gateway
    participant K as Connector
    participant B as sammy bridge
    participant S as Device service
    rect rgb(245,245,245)
        Note over C,S: the client goes away
        C--xG: HTTP request ends
        G->>K: cancel {id}
        K-xB: kill
        Note over S: CORRECTED: the request still waits; an approval reads once and nothing is delivered (#89)
    end
    rect rgb(245,245,245)
        Note over C,S: the time runs out
        Note over G: deadline
        G-->>C: -32002 deadline exceeded
        G->>K: cancel {id}
        Note over K: its own timer also fires
        K-xB: kill
        Note over S: CORRECTED: the request still waits (#89)
    end
    rect rgb(245,245,245)
        Note over C,S: the link is lost
        K--xG: connection ends
        G-->>C: -32001 device unavailable
        K-xB: kill every bridge of that link
        Note over K: reconnect with back-off: new handshake, new connection value
        Note over K,G: nothing of the old link is resumed or resent
    end
    rect rgb(245,245,245)
        Note over C,S: the pairing is retired at the gateway
        Note over G: credential unresolvable; certificate out of the trust store
        G->>K: retired
        G--xK: close
        Note over G: a result arriving for a call in flight is dropped
    end
```

### A link's states

```mermaid
stateDiagram-v2
    [*] --> Connecting
    Connecting --> Refused: handshake fails (certificate not paired, or gateway not the paired one)
    Connecting --> Greeting: TLS up
    Greeting --> Up: hello sent, welcome read
    Greeting --> Down: anything else, or the end
    Up --> Up: list, call, cancel, result, refused
    Up --> Down: end of stream, bad frame, replaced by a newer link
    Up --> Retired: retired read, or pairing record gone
    Down --> Connecting: back-off (0.1 s doubling to 5 s)
    Refused --> [*]: the connector stops, status 77
    Retired --> [*]: the connector stops, status 0
```

## 6. Who can see what

"Sees" means the plaintext is available to that party's process.

| Item | Remote client | Model provider | Gateway | Connector | Device service | Owner console | Audit log | Basis |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Caller credential | yes | if the client leaks it | yes | no | no | no | no | design: the link's frames have no member for it and reject extra members (RS08, unit) |
| Tool name | yes | if the model chose it | yes | yes | yes | for a waiting request | as `tool` | observed: owner and audit (RQ07, RQ08); the rest design |
| Arguments | yes | if the model wrote them | **yes** | **yes** | yes | for a waiting request | **no** | observed: audit holds none of the cases' search text, aliases or ids (RQ07); the rest design |
| Tool list | yes, after narrowing | if passed on | **yes**, before narrowing | yes | yes | n/a | no | observed: gateway's `list` shows it (RP16); narrowing (RN01) |
| Result fields, or an approved body | yes | very likely | **yes** | **yes** | yes | the preview of a read to approve | no | observed: they pass through both programs (RQ02, RQ04); the rest design |
| A denial and its code | yes | likely | yes | yes | yes | n/a | decision and reason | observed (RQ05 to RQ07) |
| Which device answered | the one its credential is bound to | no | yes | its own | its own | its own | n/a | observed (RD01, RD02) |
| Device description | no | no | **yes** | makes it | n/a | at pairing | no | observed (RP01, RP16) |
| Device key | no | no | no (certificate only) | yes, file `0600` | no | no | no | observed (RP01, RP13) |
| Gateway key | no | no | yes | no (certificate only) | no | no | no | design |
| Policy, owner's key, audit log, mail store | no | no | no | no (given no path to them) | yes | key only | n/a | observed for the sources (RS05); the rest design |
| That a call happened, when, how long | yes | n/a | **yes** | yes | yes | waiting requests | yes | design |

Other processes of the owner's account can read everything on the device (decision 01).

| Hop | Protected against a third party on the path | Not protected |
| --- | --- | --- |
| 1, client to gateway | **nothing**: plain HTTP on loopback | everything, on any network wider than one machine |
| 2, device to gateway | reading and altering (TLS 1.3, documented, not tested); impersonation without the key (observed: RP05 to RP07) | the gateway, which is an endpoint of the hop |
| On the device, connector to service | other accounts (the product's owner-only socket) | other processes of the owner's account |

There is **no end-to-end protection** between the remote client and the device.

## 7. Trust that remains in the gateway

| The gateway asserts | The device can check | So the device relies on |
| --- | --- | --- |
| a caller holding this pairing's credential sent this request | **nothing** | the gateway's authentication of callers (#8) |
| this is one request, sent once | that the identifier is new on this link | the gateway not making requests of its own. It can, at will |
| this request is still wanted | its own timer; a `cancel` if one comes | the gateway sending `cancel` |
| this request is for you | that the device identifier is its own | nothing more |
| this link is the pairing you made | yes: the gateway's key, by TLS | nothing more |
| I return your reply unaltered, to that caller only | nothing | the gateway |
| I apply my narrowing | nothing | the gateway |
| I retired the pairing when asked | nothing | the gateway; the owner's remedy is `unpair` and `revoke` on the device |
| I keep and disclose nothing | nothing | the gateway |

**A paired gateway can do, at any time and without any caller, everything the remote instance's
policy allows without approval, read all of it, and show it to anyone.** It can also put approval
requests in front of the owner at will, and because of #89 an approved one is read even if the
gateway has cancelled it.

What the device did not rely on the gateway for, in these tests:

| Property | Rows |
| --- | --- |
| it could not obtain what the policy denies | RG01, RG02, RQ03 (see #27 for one input) |
| no frame approved, revoked, reloaded or paired | RP09, RG03, RG04, RS05 |
| its own rules only removed | RN01, RN02, RS04 |
| it did not reach the local profile | RL04 |
| no use after the owner unpaired or revoked | RD04, RV01, RV02 |
| the device opened the connection and listens on nothing | RS01 |
| one device did not answer for another | RD01 to RD03, RG05 |

## 8. Results by row

**Here** is this container (Linux x86_64). The CI columns are from [run 52029029456](https://github.com/get2knowio/sammy/actions/runs/52029029456) on `a2433b5`, the first
run of this branch; every job passed on its first attempt. Tests are in `experiments/remote/`. "Differs" means the test passed and
asserts the observed behaviour, which is not the design's (section 16).

| Row | Test | Here | CI Linux x86_64, aarch64 | CI macOS x86_64, aarch64 | CI Windows x86_64, aarch64 |
| --- | --- | --- | --- | --- | --- |
| RP01 | `pairing.rs` `rp01_…` | pass | pass | pass | not selected |
| RP02 | `pairing.rs` `rp02_…` | pass | pass | pass | not selected |
| RP03 | `pairing.rs` `rp03_…` | pass | pass | pass | not selected |
| RP04 | gateway `registry.rs` `rp04_a_code_is_redeemed_once_and_expires` | pass | pass | pass | not selected |
| RP05 | `pairing.rs` `rp05_…` | pass | pass | pass | not selected |
| RP06, RP07 | `pairing.rs` `rp06_and_rp07_…` | pass | pass | pass | not selected |
| RP08 | `pairing.rs` `rp08_…` | pass | pass | pass | not selected |
| RP09 | `pairing.rs` `rp09_…` | differs (#89) | differs (#89) | differs (#89) | not selected |
| RP10, RP12 | `pairing.rs` `rp10_and_rp12_…` | pass | pass | pass | not selected |
| RP11 | `pairing.rs` `rp11_…` | pass | pass | pass | not selected |
| RP13 | `pairing.rs` `rp13_…` | pass | pass | pass | not selected |
| RP14 | `pairing.rs` `rp14_…` and both programs' unit tests | pass | pass | pass | not selected |
| RP15 | `pairing.rs` `rp15_…` | pass | pass | pass | not selected |
| RP16 | `pairing.rs` `rp16_…` | pass | pass | pass | not selected |
| RQ01, RQ02 | `parity.rs` `rq01_…`, `rq02_every_search_case`, `rq01_and_rq02_through_the_sdks_client` | pass | pass | pass | not selected |
| RQ03 | `parity.rs` `rq03_every_refusal`, `rq03_a_call_without_arguments` | pass | pass | pass | not selected |
| RQ03 (repeated key) | `parity.rs` `rq03_a_repeated_argument_key_is_not_seen_by_the_device` | differs (#27) | differs (#27) | differs (#27) | not selected |
| RQ04 | `parity.rs` `rq04_…` | pass | pass | pass | not selected |
| RQ05, RQ06 | `parity.rs` `rq05_and_rq06_…` | pass | pass | pass | not selected |
| RQ07 | `parity.rs` `rq07_…` | pass | pass | pass | not selected |
| RQ08 | `parity.rs` `rq08_…` | pass | pass | pass | not selected |
| RN01 | `narrowing.rs` `rn01_…` | pass | pass | pass | not selected |
| RN02, RS04 | `narrowing.rs` `rn02_and_rs04_…` | pass | pass | pass | not selected |
| RN03 | `narrowing.rs` `rn03_…` | pass | pass | pass | not selected |
| RN04 | `narrowing.rs` `rn04_…` | pass | pass | pass | not selected |
| RG01 | `hostile_gateway.rs` `rg01_…` | pass | pass | pass | not selected |
| RG02 | `hostile_gateway.rs` `rg02_…` | pass | pass | pass | not selected |
| RG03 | `hostile_gateway.rs` `rg03_…` | pass | pass | pass | not selected |
| RG04 | `hostile_gateway.rs` `rg04_…` | pass | pass | pass | not selected |
| RG05, RG06 | `hostile_gateway.rs` `rg05_and_rg06_…` | pass | pass | pass | not selected |
| RG07 | `hostile_gateway.rs` `rg07_…` | pass | pass | pass | not selected |
| RG08, RG11 | `hostile_gateway.rs` `rg08_and_rg11_…` | pass | pass | pass | not selected |
| RG09 | `hostile_gateway.rs` `rg09_…` | differs (#89) | differs (#89) | differs (#89) | not selected |
| RG10 | `hostile_gateway.rs` `rg10_…` | pass | pass | pass | not selected |
| RG12 | `hostile_gateway.rs` `rg12_…` | pass | pass | pass | not selected |
| RG13 | `hostile_gateway.rs` `rg13_a_cancelled_request_gets_no_answer` | differs (#89) | differs (#89) | differs (#89) | not selected |
| RG13 (pairing gone) | `hostile_gateway.rs` `rg13_a_reply_is_not_sent_once_the_pairing_is_gone` | pass | pass | pass | not selected |
| (paired again in the same directory) | `hostile_gateway.rs` `a_new_pairing_does_not_revive_…` | pass | pass | pass | not selected |
| (answers not read are bounded) | `hostile_gateway.rs` `answers_that_the_gateway_does_not_read_…`, `link` unit test | pass | pass | pass | not selected |
| (a change that is not stored) | `devices.rs` `a_change_that_is_not_stored_is_reported` | pass | pass | pass | not selected |
| RG14 | `hostile_gateway.rs` `rg14_…` | pass | pass | pass | not selected |
| RD01 | `devices.rs` `rd01_…` | pass | pass | pass | not selected |
| RD02 | `devices.rs` `rd02_…` | pass | pass | pass | not selected |
| RD03 | `devices.rs` `rd03_…` | pass | pass | pass | not selected |
| RD04 | `devices.rs` `rd04_…` | pass | pass | pass | not selected |
| RD05 | `devices.rs` `rd05_…` | differs (#89) | differs (#89) | differs (#89) | not selected |
| RD06 | `devices.rs` `rd06_…` | pass | pass | pass | not selected |
| RD07 | `devices.rs` `rd07_…` | differs (#89) | differs (#89) | differs (#89) | not selected |
| RD08 | `devices.rs` `rd08_…` | pass | pass | pass | not selected |
| RD09 | `devices.rs` `rd09_…` | pass | pass | pass | not selected |
| RD10 | `devices.rs` `rd10_…` | pass | pass | pass | not selected |
| RD11 | `devices.rs` `rd11_…` | pass | pass | pass | not selected |
| RC01 | `cancel.rs` `rc01_…` | pass | pass | pass | not selected |
| RC02 | `cancel.rs` `rc02_…` | differs (#89) | differs (#89) | differs (#89) | not selected |
| RC03 | `cancel.rs` `rc03_…` | differs (#89) | differs (#89) | differs (#89) | not selected |
| RC04 | `cancel.rs` `rc04_…` | pass | pass | pass | not selected |
| (401 for no or a wrong credential) | `cancel.rs` `a_request_without_an_active_credential_is_401` | pass | pass | pass | not selected |
| RV01 | `revocation.rs` `rv01_…` | pass | pass | pass | not selected |
| RV02 | `revocation.rs` `rv02_…` | pass | pass | pass | not selected |
| RV03 | `revocation.rs` `rv03_…` | pass | pass | pass | not selected |
| RV04 | none | **not observed**: the in-memory provider gives no outside lever | not observed | not observed | not observed |
| RL01 | `local_mode.rs` `rl01_…` | pass | pass | pass | not selected |
| RL02 | `local_mode.rs` `rl02_…` | pass | pass | pass | not selected |
| RL03 | `local_mode.rs` `rl03_…` | pass | pass | pass | not selected |
| RL04 | `local_mode.rs` `rl04_…` | pass | pass | pass | not selected |
| RL05 | the commands of section 13 | pass | not run there (CI runs clippy and the tests only) | not run there | not run there |
| RS01 | `privacy.rs` `rs01_…` | pass | pass | pass | not selected |
| RS02 | `privacy.rs` `rs02_…` | pass | pass | pass | not selected |
| RS03 | `structure.rs` `rs03_…` | pass | pass | pass | not selected |
| RS05 | `structure.rs` `rs05_…` | pass | pass | pass | not selected |
| RS10 | `structure.rs` `rs10_…` | pass | pass | pass | not selected |
| RS11 | `structure.rs` `rs11_…` | pass | pass | pass | not selected |
| RS06 | root `tests/workspace_layout.rs` | pass | pass | pass | pass |
| RS07 | `unsupported.rs` `rs07_both_programs_do_nothing` | not selected (Unix) | not selected | not selected | pass on both legs |
| RS08 | `link` unit tests | pass | pass | pass | pass |
| RS09 | root `tests/release_claims.rs`, VK13 | pass | pass | pass | pass |

## 9. Parity in detail

| Row | Compared | Differences found |
| --- | --- | --- |
| RQ01 | 2 tools: `name`, `description`, `inputSchema`, `outputSchema`, and the whole `tools` value | none |
| RQ02 | 23 cases of `fixtures/mail/cases.json`: the reply's `result` or `error` member | none |
| RQ03 | 9 refusals, and a call without `arguments` | none. The gateway answers a tool name longer than the link carries, and the call without `arguments`, itself, with the service's words |
| RQ04 | 15 cases of `fixtures/mail/read-cases.json`, the owner approving each it was asked about; provider-call totals | none |
| RQ03, repeated key | one search | **differs**: local `invalid_request`, remote served (#27) |

The envelope (`id`, member order) is not compared: each side has its own request identifier. The
SDK's client was used in one test (`rq01_and_rq02_through_the_sdks_client`); no member it dropped
or changed was observed. The other rows use a plain HTTP client and compare parsed JSON.

By hand, a `tools/call` needs the headers `MCP-Protocol-Version`, `Mcp-Method` and `Mcp-Name`;
without them the SDK's server answers HTTP 400, `-32020`.

## 10. Checks shown able to fail

Each change was made on a scratch copy, the named test was run and failed, and the change was
discarded.

| ID | Change | Failed |
| --- | --- | --- |
| BR01 | the connector skips the connection-value check | RG06 |
| BR02 | the connector does not remember identifiers | RG07 |
| BR03 | the connector skips the device check | RG05 |
| BR04 | the last check before `result` is removed (pairing present and deadline) | RG13 (pairing gone) |
| BR05 | the gateway forwards a narrowed tool | RN01 |
| BR06 | the gateway keeps a request for an absent device | RD06 |
| BR07 | the gateway routes by a header | RD02 |
| BR08 | `pair` proceeds without the confirmation | RP02 |
| BR09 | the gateway delivers a late result | RD11 (the test was first reordered: as first written it could not show this) |
| BR10 | a diagnostic prints a tool's arguments | RS02 |
| BR11 | the gateway accepts an unspecified address | RS01 |
| BR12 | the gateway sends a request again after a reconnection | RD10 |
| BR13 | the connector's timer is an hour longer | RG09 |
| BR14 | a retired pairing's credential still resolves | RD05 |

## 11. Commands run

With `RUSTFLAGS=-D warnings`, `CARGO_INCREMENTAL=0` and debug information off (disk space).

| Command | Result |
| --- | --- |
| root: `cargo fmt --all -- --check` | pass |
| root: `cargo clippy --all-targets --all-features --locked -- -D warnings` | pass |
| root: `cargo test --all-features --locked` | 708 passed, 0 failed, 1 ignored (`write_the_message_files`, which writes fixtures and was ignored before this feature) |
| root: `cargo test --release --locked --test release_claims` | 91 passed |
| `experiments/mcp`: fmt, clippy, test | pass; 29 tests passed |
| `experiments/remote`: fmt, clippy | pass |
| `experiments/remote`: `cargo test --all-features --locked`, 5 times in a row after the review | 98 passed each time |
| the same with `-- --test-threads=1`, after the review | 98 passed |
| `cargo +1.85 check --workspace --all-targets --locked` (root) | pass |
| clippy, root, `x86_64-pc-windows-msvc` and `aarch64-apple-darwin` | pass |
| clippy, `experiments/remote`, `x86_64-pc-windows-msvc` | pass (lint only; nothing run) |
| clippy, `experiments/remote`, `aarch64-apple-darwin` | **not possible here**: `aws-lc-sys` builds C code and this container has no macOS toolchain |

Tests per binary (98): `link` 11; `gateway` 7; `device` 8; `cancel` 5; `devices` 12;
`hostile_gateway` 15; `local_mode` 4; `narrowing` 4; `pairing` 13; `parity` 10; `privacy` 2;
`revocation` 3; `structure` 4.

**One failure was seen and fixed.** An earlier run of the suite failed once in `local_mode`: the
harness took the service's last line to be `sammy: stopped …`, and a finishing call's diagnostic
can follow it (#97). It happened once in 60 runs of that binary; the harness was corrected.

**Four defects were found by an adversarial review and fixed.** Each was first shown by a test
that failed:

- after `unpair` and a new `pair` in the same state directory, a connector still running went on
  serving the **old** gateway, because it checked that a record existed and not whose it was;
- a gateway that sent frames and did not read made the connector hold its refusals without bound,
  and a link on which nothing could be written any more was kept up;
- the operator was told `ok` for a `retire` or `allow` that could not be stored and would have been
  undone by a restart;
- a tool name of more than 64 characters was answered `Device unavailable`, not `Unknown tool`.

Section 10 was not repeated after these changes.

**By hand** (quickstart section 3, `curl` as the client): the two programs' lines, pairing,
a remote search equal to the local one, `allow`, `retire`, the connector stopping with status 0,
`unpair`, `--http 0.0.0.0:8080` refused with status 64.

## 12. Per platform

| Platform | Clippy | Tests | Notes |
| --- | --- | --- | --- |
| Linux x86_64, this container | pass | 98 run, 98 passed; RS07 not selected | everything above |
| CI Linux x86_64, aarch64 | pass | 98 run, 98 passed on each (root 708, `experiments/mcp` 29) | [run 52029029456](https://github.com/get2knowio/sammy/actions/runs/52029029456) on `a2433b5` |
| CI macOS x86_64, aarch64 | pass | 98 run, 98 passed on each (root 704, `experiments/mcp` 29) | same run; the first time the prototype and its TLS library were compiled for macOS |
| CI Windows x86_64, aarch64 | pass | 16 run, 16 passed on each: the frame code's unit tests and RS07; no end-to-end row (root 591, `experiments/mcp` 29) | same run; the served path is unsupported (#48); both programs report unsupported (RS07), now seen natively |

## 13. The product is unchanged

```
cargo test --locked --test release_claims --test workspace_layout                 pass
git diff --exit-code main -- src crates Cargo.lock fixtures tests/release_claims.rs \
    tests/readiness docs/decisions CHANGELOG.md experiments/mcp                    no difference
sha256sum Cargo.lock                                                              unchanged
f226e960d6030c2919b33a8c459739f37e76d7cb2618952b41244e482721cd2b
```

`release_claims`: 91 passed, the check file unchanged.

## 14. Skipped checks

- RV04, revocation while the provider is reading (above; #5).
- The ContextForge recheck (#35).
- Any run on macOS, Windows or Linux aarch64 outside the hosted CI runners (section 12).
- A real MCP client (#51, #34), a second machine, a real network.
- **Tests were not written first.** The end-to-end tests were written after the code and were not
  seen failing before it existed; only the workspace-layout test was. Section 10 shows that the
  checks can fail.

## 15. Blockers to production

| # | Blocker | Issue |
| --- | --- | --- |
| 1 | no verdict to build it: F1 and the remote path are `revise` | #96 |
| 2 | the device cannot verify the remote caller | #8 |
| 3 | no remote profile or paired origin in the core | #90 |
| 4 | consent is a typed line, not the owner's interface; no pairing or link status there | #93, #56 |
| 5 | the caller's hop has no TLS and no authorization server; static bearer secrets | #92 |
| 6 | the gateway reads everything | #95, #8 |
| 7 | Windows has no served path | #48 |
| 8 | the device identifier is the owner's word | #43 |
| 9 | keys are plain files; no rotation, expiry or key store | #94 |
| 10 | no rate limit at the gateway; idle connections | #36, #53 |
| 11 | ContextForge not rechecked | #35 |
| 12 | the audit log does not say a call was remote | #90 |
| 13 | never run with a real MCP client or on a real network | #51, #34 |
| 14 | a request whose caller has gone can still be approved and read | #89 |

## 16. Deviations from the design

| Deviation | Why |
| --- | --- |
| RP09, RG09, RG13, RC02, RC03, RD05, RD07 expect the waiting request to close. It does not; `approve` is accepted and, where given, one read is made and discarded. FR-024 and FR-026 hold on the link and not in the service | product behaviour (#89); not worked around |
| a repeated argument key is not refused remotely (FR-010 for that input) | the gateway parses JSON and sends a typed request (#27) |
| a `tools/call` without an arguments object, or with a tool name the link does not carry, is answered by the gateway, `-32602` | the link's `call` always carries an object and a name of 1 to 64 characters |
| a side holds at most 8 MiB of frames the other has not read; the connector then closes the link | the design had no bound |
| `{"error":"not_stored"}` answers a `retire` or `allow` that is in force and could not be written | the design did not say |
| the timers of RG04, RG09 and RC03 are 8 s and RD11's 5 s, longer than the matrix's | a slow CI host must reach the waiting state before the time ends |
| after `revoke`, a remote call gets `-32602` (unknown tool), not a `denied` tool result (RV01) | it is what a local caller gets |
| an unknown request identifier or a wrong connection value from the device closes the link; a late or second answer for a finished one is dropped | the data model and RD11 disagreed |
| the connector stops with status 77 on a TLS certificate alert, or after three closes in a row before `welcome` | a TLS 1.3 refusal can arrive after the client's handshake has finished |
| the bridge used to describe the device is not counted in `bridges` | it serves no request |
| after `unpair`, `run` notices at the next request, reply or reconnection | it watches no files |
| extra diagnostic lines: `state cannot be used` (both programs), `offer cannot be used` (device) | the closed set had no line for these failures |
| one test uses the SDK's client; the others a plain HTTP client (`reqwest`, added to the test crate) | to set headers and abandon a request |
| the harness builds the programs with a nested `cargo build`, not as Cargo's binary artifacts | artifacts of another package are not available on stable Cargo |
| RS02 checks the diagnostics of its own run (and RG11 its frames), not of every RQ, RG and RD run | one run holds all the sensitive values |
| RD08 does not itself compare the two links' connection values | RG06 does |

## 17. Issues

Filed: #89 (waiting request not closed), #90 (remote profile and audit), #91 (operations and OS
permission readable), #92 (caller's hop), #93 (consent and status), #94 (keys), #95 (owner: a
gateway that reads everything), #96 (owner: move from `revise`, built in or beside), #97 (the
`stopped` line's order).

Commented: #5, #8, #9, #27, #35, #36, #43, #48, #53.

No inline deferral marker is left in `experiments/remote/`
(`grep -rnE "TODO|FIXME|XXX|HACK|todo!\(|unimplemented!\(" experiments/remote --include=*.rs --include=*.toml --include=*.md --exclude-dir=target`
finds nothing).

## 18. Changed files

| Files | Change |
| --- | --- |
| `experiments/remote/` | new: the prototype, its fixtures, tests, lock file, README |
| `specs/009-paired-remote-device/` | the design, with tasks marked and the quickstart corrected |
| `Cargo.toml`, `tests/workspace_layout.rs` | the workspace excludes the prototype, and a test says so |
| `.github/workflows/ci.yml`, `.github/dependabot.yml` | the prototype is linted, tested and updated |
| `docs/verification/remote.md` | this record |
| `README.md`, `AGENTS.md`, `SECURITY.md`, `docs/verification/readiness.md`, two contracts of spec 010 | wording only |

## 19. Prompt checklist (SP-009)

| The prompt asks | Answer |
| --- | --- |
| a cloud MCP client calling a gateway over Streamable HTTP | modelled on loopback (RQ01 to RQ08) |
| the device initiates an authenticated outbound connection | RP01, RP06, RP07, RS01 |
| established transport and identity libraries | section 4 |
| gateway and device as separate processes | RS11; the harness |
| document who sees arguments and results | section 6 |
| no public listener, no live credentials | RS01; synthetic data |
| pair with explicit owner consent | RP01, RP02. Consent is a typed line, not shown to be the owner's alone (#93) |
| show supported commands and current OS permissions | commands: RP01, RP15. **OS permission: "not reported"**, the service offers no way to read it (#91) |
| route a typed request to that device | RD01, RD02 |
| a gateway may narrow | RN01 to RN04 |
| every request passes the device's policy and approval | RQ01 to RQ08, RV01 to RV03 |
| bind identity and target device to the connection | RP06, RP07, RG05, RG06, RD01, RD02 |
| request IDs, deadlines, cancellation, disconnection | RG06 to RG09, RC01 to RC04, RD03, RD06 to RD11; **with #89** |
| the same fixture query locally and remotely | section 9 |
| second device, retired pairing, repeated request, revoked grant, offline device, reconnection | RD01; RD04, RD05; RG07, RD10; RV01, RV02; RD06; RD08 |
| no cross-device results, stale execution or duplicate reads | no cross-device result (RD01, RD02) or duplicate read (RG07, RD10) was observed. **Stale execution was observed**: an approval after the caller has gone reads (#89), though nothing is delivered |
| local mode usable while the gateway is down | RL01 to RL04 |
| pass if both paths return identical permitted fields and the gateway cannot override a local denial | **partly met** (section 3): identical for the fixture cases and no policy or owner denial overridden, on Linux x86_64; a repeated key is refused locally and served remotely (#27) |
| document remaining trust and blockers | sections 7 and 15 |
| use synthetic data; record a failed prerequisite | sections 1 and 2 |

### Requirements

| Requirement | Rows | State here |
| --- | --- | --- |
| FR-001 | RL05, RS06, RS09 | met |
| FR-002, FR-003 | RS11, RS05 | met |
| FR-004, FR-005 | RS01, RS03, RS04 | met |
| FR-006, FR-007, FR-008, FR-009 | RQ, RV01 to RV03; RP09, RG03, RG04, RS05; RN, RS04; RL04 | met |
| FR-010 | RQ01 to RQ06, RD03, RD06, RC03 | met for the fixtures; **not** for a repeated key (#27) |
| FR-011 to FR-014 | RP01 to RP05, RP13 to RP15 | met; OS permission "not reported" |
| FR-015, FR-016 | RD04, RD05, RP07, RP12, RP15, RP16 | met |
| FR-017 to FR-023 | RS01, RP05 to RP07, RD01 to RD03, RQ08, RP13, RG03, RG05 to RG08 | met |
| FR-024 | RG09, RG13, RD05, RD07 | **partly**: no result is sent; the service's waiting call is not stopped (#89). *Amended by spec 011 (2026-12-27): met on Linux here; see section 21* |
| FR-025 | RD06, RD10, RD11, RC03, RC04 | met |
| FR-026 | RC01, RC02 | met on the link; no effect on the waiting request (#89). *Amended by spec 011 (2026-12-27): the waiting request is closed, on Linux here; see section 21* |
| FR-027 to FR-031 | RG07, RD07, RD10, RG10 to RG12, RS08, RL01 to RL04, RS02 | met |
| FR-032, FR-038 to FR-041 | this record and the documents | met |
| FR-033 to FR-035 | section 8 | met, with RV04 not observed |
| FR-036, FR-037 | RS07; CI edits | pass on both Windows CI legs; the CI edits ran on every leg (section 12) |

## 20. The next decision

For the maintainer (#95, #96):

1. Does this evidence move F1 and the remote path from `revise` to `proceed`, and if so is
   federation built into the program or kept beside it?
2. Is a gateway that reads every argument and result acceptable, or is end-to-end protection
   required first (#8)?
3. Should the core gain a paired origin and a remote profile, or is a service instance per
   pairing the model (#90)?
4. Who operates a gateway: the owner or a third party?

And before any remote path: whether #89 is fixed in the service.

## 21. Amended by spec 011 (2026-12-27)

The results above are those of 2026-12-26 and stay as they were observed. [Spec
011](../../specs/011-no-orphaned-work/) then made the service close a waiting request whose
caller's input has ended (#89), and the seven rows that differed now assert that.

**Observed here (Linux x86_64), 2026-12-27**, on the uncommitted tree of spec 011:
`cargo test --manifest-path experiments/remote/Cargo.toml --all-features --locked` passed 98 of
98 in each of three runs. **CI**: [run 52186037300](https://github.com/get2knowio/sammy/actions/runs/52186037300) on `9ab706b` passed 98 on each Linux and macOS leg and 16
on each Windows leg, where no end-to-end row is selected.

| Row | What the test asserts now | Here |
| --- | --- | --- |
| RP09 | after each hostile frame the request closes with `caller_gone`; `approve` is `not_pending`; `provider_calls=0` | pass |
| RG09 | the same, after the request's time runs out | pass |
| RG13 (`rg13_a_cancelled_request_gets_no_answer`) | the same, after a cancel | pass |
| RD05 | the same, after retirement at the gateway | pass |
| RD07 | the same, after the connector is killed; only the new search is served | pass |
| RC02 | the same, after the caller leaves; only the later search is served | pass |
| RC03 | the same, after the gateway's deadline | pass |

`rg13_a_reply_is_not_sent_once_the_pairing_is_gone` is unchanged: no cancel arrives, the
connector's connection to the service stays open, so the approved read is made and the reply is
discarded. Blocker 14 of section 15 and the first deviation of section 16 are settled for the
rows above; the repeated argument key (#27) is not.
