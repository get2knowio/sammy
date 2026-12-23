---
prompt: "SP-009"
title: "Prototype a paired remote device"
target: "009-paired-remote-device"
depends_on: ["001-trust-boundary", "003-mcp-interoperability", "006-approvals-revocation-audit"]
source: "Notion: Sammy · Validation and implementation prompts, prompt 09"
---

# 09 — Prototype a paired remote device

Sammy is a Rust MCP broker that lets the computer owner grant specific actions to AI agents. The device makes the final access decision. Keep the core independent of any model or agent runtime.

## Prerequisites

Requires viable federation findings in 01 and 03 and a passing 06. Use only fake mail and a private test network.

## Deliverable

Opt-in gateway and device prototype, protocol diagram and integration tests

## Work

Model a cloud MCP client calling a gateway over Streamable HTTP. Have the Sammy device initiate an outbound authenticated connection to the gateway. Use established transport and identity libraries. Keep the gateway and device as separate processes. Document which parties can see arguments and results. Do not expose a public listener or use live credentials.

Pair a device with explicit owner consent, show the supported commands and current OS permissions, and route a typed request to that device. A trusted gateway may narrow access. Every request still passes the device’s current policy and local approval flow. Bind identity and target device to the authenticated connection. Define request IDs, deadlines, cancellation and disconnection behavior.

Test the same fixture query locally and remotely. Simulate a second device, retired pairing, repeated request, revoked local grant, offline device and reconnection. Verify no cross-device results, stale execution or duplicate reads. Keep local mode usable while the gateway is down.

Pass if the two paths return identical permitted fields and the gateway cannot override a local denial. Document any remaining trust in gateway identity assertions and the blockers to production deployment.

Read repository instructions and existing work first. Use synthetic data only. If a prerequisite fails, record the gap and continue only independent checks. Report changed files, commands run, actual results, skipped checks and the next decision. Never claim an unobserved pass.
