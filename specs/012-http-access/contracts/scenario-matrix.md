# Contract: scenario matrix

**Feature**: `specs/012-http-access` | **Spec**: FR-056 to FR-062, SC-002 to SC-011, SC-015, SC-016

Every row uses the synthetic store and loopback. "Count 0" means the provider's own call count.

## 1. Root workspace (through the remote endpoint, no HTTP)

RE01 to RE09 (remote-endpoint.md), CT01 to CT12 (clients-and-tokens.md), PR01 to PR12
(policy-remote-profile.md), and:

| Row | Scenario |
| --- | --- |
| RL01 | 61 calls in a minute: the 61st is `limit calls`; a local search still succeeds |
| RL02 | three requests waiting for one client: the third is `limit waiting`; another client is unaffected |
| RL03 | ask and leave, repeated: at most 6 reach the owner in a minute (SC-008) |
| RL04 | counted records: one at the first, one at the minute's end with the count; never one per refusal |
| RD01 | approval raced with departure, 200 times: no read in any repetition where the departure was noticed first (SC-005) |
| RD02 | the waiting time ends a remote request as it ends a local one (FR-038) |
| RA01 | the audit record cannot be written: the remote call is denied (FR-033) |
| RA02 | every remote record says `remote-<name>`; no local record does (FR-030) |

## 2. `http/` workspace (real `sammy serve`, real `sammy-http`, port 0)

| Row | Scenario | File |
| --- | --- | --- |
| HP01 | 23 search cases over both paths, equal as values (SC-002) | `parity.rs` |
| HP02 | 15 read cases, approved at the console, over both paths | `parity.rs` |
| HP03 | each of the 21 refused kinds over both paths: same code, same words, same id rule, count 0, or a listed difference by number (SC-015) | `refusals.rs` |
| HP04 | a repeated argument key: the stdio answer, from the service (SC-016) | `refusals.rs` |
| HP05 | `initialize`, `ping`, an older revision, a session header: refused, count 0 | `refusals.rs` |
| HP06 | the list of differences is exactly D1 to D6 | `parity.rs` |
| HC01 | no token, unknown, malformed, revoked, in the query, in the body, two headers: each 401 or 404, count 0 (SC-003) | `credentials.rs` |
| HB01 | `Origin` of a site, `null`, the server's own address; `OPTIONS` probe; no `Access-Control-*` header on any answer | `browser.rs` |
| HB02 | foreign `Host`, missing `Host`, two `Host` headers, a listed name accepted | `browser.rs` |
| HH01 | the hostile client: each G-row; headers against body; forged `X-Forwarded-For`, `X-Sammy-Client`, `Mcp-Session-Id`; `approve`, `revoke`, `client add` as methods, tools and arguments; nothing changes and the net count is 0 | `hostile.rs` |
| HL01 | each limit of the table held by a hostile client while a search through `sammy bridge` succeeds (SC-007) | `limits.rs` |
| HL02 | slow headers, slow body, never-ending body, 16 KiB of headers, 1 MiB + 1 | `limits.rs` |
| HD01 | the client closes during a wait: the request leaves the owner's list within 1 s; `caller_gone`, `abandoned`; a later `approve` is `not_pending`; count 0 | `departure.rs` |
| HD02 | a half-close is a departure | `departure.rs` |
| HD03 | bytes behind the request do not hide the departure (*changed by the review of the second pull request: they did, and it was to be documented*); more than 64 KiB of them ends the request; a caller that stays is answered | `departure.rs` |
| HR01 | `client revoke` during a wait: closed within 1 s; the next request 401 (SC-006) | `revocation.rs` |
| HR02 | `revoke` (the policy) stops both paths | `revocation.rs` |
| HO01 | default deny: no `remote` member, every call denied, `tools/list` empty, count 0 (SC-004) | `policy.rs` |
| HO02 | a remote allow rule serves a read with nothing in the owner's list; an `ask` rule asks | `policy.rs` |
| HS01 | the SDK's own client lists and searches | `sdk_client.rs` |
| HV01 | a canary in every caller-chosen position appears in no answer, record or diagnostic (FR-070) | `privacy.rs` |
| HV02 | no token or piece of one anywhere (SC-011) | `privacy.rs` |
| HU01 | Windows: `sammy-http` exits 69 and creates nothing | `unsupported.rs` |
| HK01 | VH04, VH05 | `sockets.rs` |
| HT01 | CL03, CL04, CL05; `remote_endpoint` and `local_endpoint` do not occur in `http/src` | `structure.rs` |
| HF01 | the stdio path is unchanged while `sammy-http` runs, after it is killed, and when it cannot start (FR-002) | `policy.rs` |

## 3. The checks can fail (FR-060, SC-010)

Each is a task: make the change, see the named row fail, undo it, record both.

| | Breakage | Row that must fail |
| --- | --- | --- |
| B1 | the service accepts any token | RE02, HC01 |
| B2 | the gate skips G3 (`Origin`) | HB01 |
| B3 | a remote caller is given the local rule list | PR06, HO01 |
| B4 | a local caller is given the remote rule list | PR08 |
| B5 | the handler forwards the SDK's parsed arguments, not the bytes | HP04 |
| B6 | the gate lets `initialize` through to the SDK | HP05 |
| B7 | the gate lets `ping` through | HP05, HH01 (net count) |
| B8 | the service ignores the end of input on the remote endpoint | RE05, HD01 |
| B9 | `client revoke` leaves the table untouched | CT04, HR01 |
| B10 | the per-client call bound is removed | RL01 |
| B11 | remote connections are counted in the local 16 | RE04 |
| B12 | a gate answer echoes the method name | HV01 |
| B13 | `sammy-http` accepts `0.0.0.0` | the start row of http-surface.md §1 |
| B14 | a second place declares a caller verified | the independence test |
| B15 | a package is added to the root manifest | VH01 |
| B16 | `http/src` gains `TcpStream::connect` | VH02 |

## 4. Platforms

| | Linux x86_64 | Linux aarch64, macOS (two) | Windows (two) |
| --- | --- | --- | --- |
| §1 and §2 | observed locally and in CI | CI only | builds; unsupported rows only |
| VH04, VH05, VH08 | observed | not observed (macOS); CI (aarch64) | not applicable |
| a real agent, a private network, a second device | not observed | not observed | not observed |

## 5. Requirements to rows

| Requirement | Rows and tasks |
| --- | --- |
| FR-001 no tool added | HP01, HS01 (the list over HTTP is the stdio list); HH01 (`mail.send`, a shell name and `approve` as tools are "Unknown tool"); T1 of HP03 |
| FR-002 stdio unchanged | PR08, HF01 |
| FR-003 off unless turned on | RE07, VH08, the start rows of http-surface.md §1 |
| FR-004 the service decides; provider count | every row marked "count 0"; PR01 to PR07; HO01 |
| FR-005 core independent; no `unsafe` | T011; the independence tests; VH02; CL01, CL02 |
| FR-006 nothing over HTTP changes a setting | RE06, CT11, HH01 |
| FR-007 no outward connection, no relay | VH02, VH05, VH08 |
| FR-008 platforms | RE08, HU01, CL05, CL06; cross clippy in the gates |
| FR-009, FR-054 who is served | document-corrections.md §1 (read, not tested) |
| FR-010 to FR-013 | http-surface.md §1 start rows; T050 |
| FR-014 to FR-021 | CT01 to CT12, RE02, HC01 |
| FR-022 to FR-024 | HB01, HB02 |
| FR-025 to FR-029 | PR01 to PR12, HO01, HO02, HR02 |
| FR-027a | read: T010, T040, T080; SC-012 by T082 |
| FR-030 to FR-033 | RA01, RA02, CT10, RL04, HV01, HV02 |
| FR-034 to FR-040 | RE05, RD01, RD02, HD01 to HD03; FR-039 read in T080; FR-040: no answer word invites a later collection (remote-endpoint.md §3), HH01 |
| FR-041 to FR-044 | RE04, RL01 to RL04, HL01, HL02; FR-042 read in T080 |
| FR-045 to FR-048 | HP01 to HP06, HH01, http-surface.md §7 |
| FR-049, FR-050 | CL01 to CL08, HT01 |
| FR-051, FR-072 to FR-076 | RE01 to RE09, the independence test (T017), B14 |
| FR-052, FR-053, FR-055 | VH01 to VH08, T080 to T083, T092 |
| FR-056 to FR-062 | this matrix; §3; §4; T085 to T087 |
| FR-063 | T089 |
| FR-064 to FR-071 | HP01 to HP06, HH01 (net count), HV01, B5 to B7, B12 |
