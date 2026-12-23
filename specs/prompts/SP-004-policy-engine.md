---
prompt: "SP-004"
title: "Build the Rust policy engine"
target: "004-policy-engine"
depends_on: ["001-trust-boundary", "002-mail-contract", "003-mcp-interoperability"]
source: "Notion: Sammy · Validation and implementation prompts, prompt 04"
---

# 04 — Build the Rust policy engine

Sammy is a Rust MCP broker that lets the computer owner grant specific actions to AI agents. The device makes the final access decision. Keep the core independent of any model or agent runtime.

## Prerequisites

Requires a viable local design from 01, the fixture contract from 02 and a passing local probe from 03.

## Deliverable

Rust core, example owner policy and automated policy tests

## Work

Implement the local policy core in Rust, separate from MCP and OS libraries. Adopt existing repository conventions. If the repository is empty, create a minimal Cargo workspace. Model verified caller, device, OS permission, provider support, operation and validated arguments as distinct types. Give each policy a revision. Make explicit denial take precedence, reject invalid policy and deny unknown operations.

Implement allow, deny and ask. Only an authorized typed request can enter a provider. Keep an ask pending without execution until the approval step exists. Neither a tool description nor client metadata grants access. Use one owner-controlled, least-privilege profile where 01 cannot distinguish callers.

Add table-driven tests for disabled OS access, unsupported operations, unknown identity, conflicting rules, malformed limits, work mailbox access, changed policy revision and attempted mail.send. Assert no provider calls for every disallowed case using a spy. Include a positive personal search and show the exact policy that allowed it.

Pass when the tests demonstrate the decision matrix and unauthorized input cannot reach the adapter through a public dispatch path.

Read repository instructions and existing work first. Use synthetic data only. If a prerequisite fails, record the gap and continue only independent checks. Report changed files, commands run, actual results, skipped checks and the next decision. Never claim an unobserved pass.
