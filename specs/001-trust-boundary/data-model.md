# Data Model: Validate the Trust Boundary

**Feature**: `specs/001-trust-boundary` | **Date**: 2026-12-23

This is the information model of the decision document, not a set of program types. Nothing
here is implemented in code. It exists so the document uses one vocabulary and so a reviewer can
check that every field with a closed set of values holds one of them.

## Entities

### Party

One of the four identities the prompt asks about.

| Field | Values | Notes |
| --- | --- | --- |
| `name` | `owner`, `client`, `device`, `agent` | Closed set. The document uses exactly these four words. |
| `definition` | text | As in the spec's Key Entities. |

### Deployment

| Field | Values | Notes |
| --- | --- | --- |
| `id` | `L1`, `L2`, `F1` | Closed set. L1: local server launched by the client over stdio. L2: local owner-managed service reached through restricted local IPC. F1: remote client through a gateway, over a connection the device initiates. |
| `flow` | `local`, `federated` | L1 and L2 are `local`; F1 is `federated`. |

### Component

A box in a message flow.

| Field | Values | Notes |
| --- | --- | --- |
| `name` | text | For example MCP client, stdio server, owner-managed service, policy store, approval interface, adapter, gateway, device link. |
| `deployment` | Deployment `id` | A component may appear in more than one. |
| `runs_as` | text | Which OS user or remote party runs it, where known. |
| `started_by` | text | Who starts it. Needed for the comparison in FR-007. |

### ComponentKnowledge

One cell of the per-flow table required by FR-005: one Component, one Party.

| Field | Values | Notes |
| --- | --- | --- |
| `component` | Component | |
| `party` | Party `name` | |
| `knows` | `yes`, `no`, `asserted-only` | **Constrained.** `asserted-only` means the component is told a value it cannot verify. Never blank. |
| `proof_accepted` | text, or `none` | What the component accepts as evidence. `none` is written out. |

### PolicyControl

| Field | Values | Notes |
| --- | --- | --- |
| `deployment` | Deployment `id` | |
| `location` | text | Where the policy files are. |
| `readable_by` | list of parties or processes | |
| `writable_by` | list of parties or processes | The decisive field for "owner-controlled". |

### DataEgress

A point at which data leaves the device (FR-006).

| Field | Values | Notes |
| --- | --- | --- |
| `deployment` | Deployment `id` | |
| `step` | reference to a step in the flow diagram | |
| `data` | text | What leaves, in terms of field kinds, never real content. |
| `recipient` | text | |

### Adversary

| Field | Values | Notes |
| --- | --- | --- |
| `id` | `untrusted-model`, `same-user-process`, `independent-access` | Closed set. The first two must be kept separate (FR-009). The third is the agent with its own shell or desktop access (FR-010). |
| `capabilities` | text | What it can do. |

### ThreatScope

One Adversary, one Deployment.

| Field | Values | Notes |
| --- | --- | --- |
| `adversary` | Adversary `id` | |
| `deployment` | Deployment `id` | |
| `scope` | `in`, `out` | **Constrained.** Whether the adversary is inside that deployment's stated threat model. Never implicit. `untrusted-model` is `in` for every deployment. |
| `consequence` | text | What follows, especially for `out`. |

### Scenario

| Field | Values | Notes |
| --- | --- | --- |
| `id` | `launch-args`, `shared-connector`, `offline-device`, `revoked-grant`, `subject-instructions` | Closed set; FR-008 (a)–(e) in order. |
| `applies_to` | list of Deployment `id` | |

### ScenarioOutcome

One Scenario, one Deployment it applies to.

| Field | Values | Notes |
| --- | --- | --- |
| `scenario` | Scenario `id` | |
| `deployment` | Deployment `id` | |
| `outcome` | text | What happens. |
| `control` | text | Which control produces that outcome, or that none does. |

### Source

| Field | Values | Notes |
| --- | --- | --- |
| `id` | short label | For example S1, N1, as in research.md. |
| `title` | text | |
| `url` | URL | The address actually fetched, commit-pinned where it is a repository. |
| `published_url` | URL | The address the prompt or README names, where different. |
| `status` | `retrieved`, `retrieved-from-mirror`, `not-retrieved` | **Constrained.** `retrieved-from-mirror` covers a source repository or other copy that is not the published page. |
| `pin` | revision, commit or retrieval date | Required unless `not-retrieved`. |
| `reason` | text | Required when `not-retrieved`. |
| `role` | `primary`, `secondary` | The three sources the prompt names are `primary`. |

### Claim

| Field | Values | Notes |
| --- | --- | --- |
| `text` | text | A factual statement about external behaviour. |
| `label` | `observed`, `documented`, `inferred`, `untested` | **Constrained.** `observed` is available only for facts about this repository or about the retrieval itself. |
| `source` | Source `id` | Required when `documented`. |

Validation rules:

- A Claim labelled `documented` cites a Source whose `status` is not `not-retrieved`.
- A Claim that describes a vendor product is never `observed`.

### Verdict

One per Deployment (FR-015, FR-016).

| Field | Values | Notes |
| --- | --- | --- |
| `deployment` | Deployment `id` | |
| `value` | `proceed`, `revise`, `stop` | **Constrained.** Exactly one. |
| `basis` | text with Claim references | |
| `evidence_to_change` | list of text | At least one entry. |
| `required_change` | text | Required when `value` is `revise`. |

Validation rules:

- `value` is not `proceed` when every supporting Claim is `untested` or cites a
  `not-retrieved` Source (FR-019).
- The F1 Verdict's `basis` does not refer to the L1 or L2 Verdict (FR-018).

### OverallResult

| Field | Values | Notes |
| --- | --- | --- |
| `value` | `pass`, `does-not-pass` | **Constrained.** `pass` only if a local deployment has an enforceable owner-controlled policy for its stated threat model (FR-017). Independent of the F1 Verdict. |
| `threat_model` | text | The local threat model the result is judged against. |
| `missing` | text | Required when `does-not-pass`. |

### OpenQuestion

| Field | Values | Notes |
| --- | --- | --- |
| `question` | text | |
| `issue` | issue reference | Required. An open question without a tracked issue is not allowed (FR-024). |

## Relationships

- A Deployment has many Components, one PolicyControl, zero or more DataEgress points, one
  ThreatScope per Adversary, one ScenarioOutcome per applicable Scenario, and exactly one
  Verdict.
- A Component has exactly four ComponentKnowledge cells per Deployment it appears in, one per
  Party.
- A Verdict's basis is made of Claims. Each `documented` Claim cites one Source.
- The OverallResult depends on the L1 and L2 Verdicts and ThreatScopes only.

## Constrained fields, for traceability into tasks

| Field | Allowed values |
| --- | --- |
| `ComponentKnowledge.knows` | `yes`, `no`, `asserted-only` |
| `ThreatScope.scope` | `in`, `out` |
| `Source.status` | `retrieved`, `retrieved-from-mirror`, `not-retrieved` |
| `Claim.label` | `observed`, `documented`, `inferred`, `untested` |
| `Verdict.value` | `proceed`, `revise`, `stop` |
| `OverallResult.value` | `pass`, `does-not-pass` |

## State transitions

None in the document itself. The lifecycle of a grant (given, revoked, revoked during a call) is
subject matter analysed under the `revoked-grant` Scenario, not a state machine defined here.
