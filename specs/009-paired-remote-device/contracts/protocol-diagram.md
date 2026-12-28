# Contract: the protocol, drawn

**Feature**: `specs/009-paired-remote-device` | **Spec**: [../spec.md](../spec.md) FR-038 | **Research**: R2 to R9

Nothing drawn here has been run. The diagrams are the design the tests are written against; the
verification record copies them and marks each arrow observed or not.

**Observed differently** (after implementation): where this design says a waiting request closes
when its caller goes away, it does not ([#89](https://github.com/get2knowio/sammy/issues/89)).
*Amended by spec 011 (2026-12-27): from [spec 011](../../011-no-orphaned-work/) it does; the
design holds for that point.*
The other differences are in [`docs/verification/remote.md`](../../../docs/verification/remote.md),
section 16.

## 1. The parts and the hops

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

Who starts what: the gateway operator starts the gateway. The owner starts both `sammy serve`
instances, the owner console and the connector. Nothing starts anything for anyone.

## 2. Pairing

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

## 3. One request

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

## 4. Interruptions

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
        Note over S: the waiting request closes; nothing is released
    end
    rect rgb(245,245,245)
        Note over C,S: the time runs out
        Note over G: deadline
        G-->>C: -32002 deadline exceeded
        G->>K: cancel {id}
        Note over K: its own timer also fires
        K-xB: kill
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

## 5. A link's states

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
