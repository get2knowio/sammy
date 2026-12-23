---
prompt: "SP-001"
title: "Validate the trust boundary"
target: "001-trust-boundary"
depends_on: []
source: "Notion: Sammy · Validation and implementation prompts, prompt 01"
---

# 01 — Validate the trust boundary

Sammy is a Rust MCP broker that lets the computer owner grant specific actions to AI agents. The device makes the final access decision. Keep the core independent of any model or agent runtime.

## Prerequisites

Start here. No code or live accounts required.

## Deliverable

docs/decisions/01-trust.md

## Work

Decide what identity Sammy can enforce. Draw two message flows, one for a local MCP client over stdio and one for a remote client via a gateway and a device-initiated connection. Mark which component knows the owner, client, device and agent, what proof each accepts, where data leaves the device and who controls policy files.

Compare a client-launched server with an owner-managed service accessed through restricted local IPC. Consider a client that can edit its own launch arguments, two bots sharing one connector, an offline device, a revoked grant and a message subject containing instructions. Separate an untrusted model from a hostile process running as the same OS user. Document what independent shell or desktop access would bypass.

Use the MCP authorization specification, Grok Bot local execution docs and OpenClaw node handshake as primary sources. Cite URLs and distinguish documented behavior from inference. Give a decision table for each deployment with proceed, revise or stop and the evidence needed to change that verdict.

Pass only if the local design has an enforceable owner-controlled policy for its stated threat model. Where identity cannot be verified, specify a shared least-privilege profile or deny. A model-supplied name cannot select privileges. Evaluate federation independently.

Read repository instructions and existing work first. Use synthetic data only. If a prerequisite fails, record the gap and continue only independent checks. Report changed files, commands run, actual results, skipped checks and the next decision. Never claim an unobserved pass.
