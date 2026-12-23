---
prompt: "SP-005"
title: "Deliver the first local MCP search"
target: "005-local-mcp-search"
depends_on: ["002-mail-contract", "003-mcp-interoperability", "004-policy-engine"]
source: "Notion: Sammy · Validation and implementation prompts, prompt 05"
---

# 05 — Deliver the first local MCP search

Sammy is a Rust MCP broker that lets the computer owner grant specific actions to AI agents. The device makes the final access decision. Keep the core independent of any model or agent runtime.

## Prerequisites

Requires 04 and the contract, fixtures and client probe from 02–03.

## Deliverable

Runnable local Sammy server, fake mail provider and repeatable quickstart

## Work

Implement MailProvider and a deterministic in-memory provider. Connect the Rust policy core to an MCP stdio server using the identity boundary selected in 01. Use a thin stdio bridge if the policy runs in an owner-managed process. Keep the provider independent of MCP. Publish a strict schema for mail.search and reject unknown keys. Expose no shell, generic script, send, delete or attachment tool.

Run the independent client against the compiled executable. List tools and request the latest five personal receipts. Return only opaque ID, sender, subject and received timestamp. Filter before sorting and limiting. Keep policy enforcement on direct calls even if a tool is hidden. Treat returned text as untrusted data.

Test an out-of-scope mailbox, limit six, unknown tool, a direct mail.send request and an injected subject. Verify the expected five fixture records in order, zero unauthorized provider calls, no work data or message bodies in any output and unchanged fixture state.

Pass when a fresh checkout can reproduce the allowed and denied calls with documented commands, no API key, no model and no native mail account.

Read repository instructions and existing work first. Use synthetic data only. If a prerequisite fails, record the gap and continue only independent checks. Report changed files, commands run, actual results, skipped checks and the next decision. Never claim an unobserved pass.
