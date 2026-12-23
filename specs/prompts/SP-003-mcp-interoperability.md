---
prompt: "SP-003"
title: "Test MCP interoperability before choosing the transport"
target: "003-mcp-interoperability"
depends_on: ["001-trust-boundary", "002-mail-contract"]
source: "Notion: Sammy · Validation and implementation prompts, prompt 03"
---

# 03 — Test MCP interoperability before choosing the transport

Sammy is a Rust MCP broker that lets the computer owner grant specific actions to AI agents. The device makes the final access decision. Keep the core independent of any model or agent runtime.

## Prerequisites

Read decisions 01 and 02. Use the fixture contract only.

## Deliverable

docs/decisions/03-mcp.md and a reproducible prototype under experiments/mcp/

## Work

(Edited 2026-12-23: this said "negotiate a session". MCP revision 2026-07-28, the authority named in decision 01, removed protocol sessions and the `initialize` handshake.)

Build the smallest Rust MCP server and independent client probe that can discover the server with `server/discover`, send its protocol version and client capabilities with every request, list mail.search and call it over stdio using synthetic data. Try the official Rust SDK first. Record actual SDK and protocol versions and cite the matching specification. Keep protocol output separate from diagnostics.

Capture sanitized requests and replies for a valid search, an unknown tool, a malformed limit and a forbidden mailbox. Verify structured result schemas, predictable errors and no work data. Show that tool discovery and invocation are separately enforced. Do not turn the mock into a production provider.

For federation, diagram how a remote MCP client using Streamable HTTP would reach the same operation on a device behind NAT. Identify the additional pairing, routing, authentication, timeout and revocation responsibilities. State which parts MCP supplies and which remain Sammy’s responsibility.

Pass local interoperability only with a repeatable client transcript. Compare the cost and security of extending an existing gateway versus owning a small broker. Give separate local and remote recommendations. If the SDK cannot express the contract, show the smallest failing example and revise the contract before dependent work.

Read repository instructions and existing work first. Use synthetic data only. If a prerequisite fails, record the gap and continue only independent checks. Report changed files, commands run, actual results, skipped checks and the next decision. Never claim an unobserved pass.
