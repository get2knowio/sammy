---
prompt: "SP-006"
title: "Add local approvals, revocation and audit"
target: "006-approvals-revocation-audit"
depends_on: ["005-local-mcp-search"]
source: "Notion: Sammy · Validation and implementation prompts, prompt 06"
---

# 06 — Add local approvals, revocation and audit

Sammy is a Rust MCP broker that lets the computer owner grant specific actions to AI agents. The device makes the final access decision. Keep the core independent of any model or agent runtime.

## Prerequisites

Requires 05. Keep all message bodies synthetic.

## Deliverable

Owner approval interface, local audit log and concurrency tests

## Work

Implement mail.read for the fake provider. Require a one-time decision through a trusted owner-only interface separate from MCP. Use a minimal CLI over protected IPC where appropriate. Display verified caller, source device, account, sender and subject as inert text. Never accept approval through model arguments.

Bind each grant to the caller, device, operation, normalized arguments, mailbox, message, policy revision and expiry. Resolve opaque IDs only within their original scope. Consume a grant atomically and recheck policy immediately before dispatch. Deny on timeout, unavailable UI or revocation. Define how revocation affects already-running work and suppress results no longer permitted.

Record time, pseudonymous caller, tool, decision, reason code and outcome. Exclude raw arguments, message data, search text and credentials from logs and errors. Document file access and retention.

Pass when approval permits exactly one read, concurrent reuse succeeds at most once, denial and timeout perform no reads, and revocation invalidates pending approvals and later searches. Scan logs for seeded private strings. Use a fake clock for expiry tests.

Read repository instructions and existing work first. Use synthetic data only. If a prerequisite fails, record the gap and continue only independent checks. Report changed files, commands run, actual results, skipped checks and the next decision. Never claim an unobserved pass.
