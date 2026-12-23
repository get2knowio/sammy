---
prompt: "SP-008"
title: "Implement Windows mail search"
target: "008-windows-mail-search"
depends_on: ["002-mail-contract", "005-local-mcp-search"]
source: "Notion: Sammy · Validation and implementation prompts, prompt 08"
---

# 08 — Implement Windows mail search

Sammy is a Rust MCP broker that lets the computer owner grant specific actions to AI agents. The device makes the final access decision. Keep the core independent of any model or agent runtime.

## Prerequisites

Requires 02 and 05. Can run independently of the other native adapter on a suitable Windows host.

## Deliverable

Windows provider, shared contract tests and docs/verification/windows.md

## Work

Implement read-only mail.search for classic Outlook through the Outlook COM object model. Use the platform findings in 02. If the API cannot enforce the approved scope, document the limitation and return unsupported. Keep platform dependencies behind Rust target configuration. Resolve one owner-configured account and folder by stable identifiers before searching. Avoid app-wide enumeration of messages, arbitrary script execution and unescaped query construction.

Reuse the fixture suite and expected order from 02. Check the policy before querying. Return normalized headers only. Disable body retrieval, attachments, sending, cloud fallback and UI automation. Handle COM apartment lifetime, security prompts and profile selection explicitly. Test missing Outlook, new Outlook only, ambiguous stores and a profile switch. Never dismiss a security prompt automatically.

On a prepared test profile, record the OS and app versions, compare returned headers with the fixture expectations and verify unchanged unread flags, counts and folder membership. Confirm unavailable integrations produce a clear error without broadening access.

Pass only with observed native test evidence. If a host or prepared profile is missing, run available build and mock tests, provide exact remaining verification steps and mark native support unverified.

Read repository instructions and existing work first. Use synthetic data only. If a prerequisite fails, record the gap and continue only independent checks. Report changed files, commands run, actual results, skipped checks and the next decision. Never claim an unobserved pass.
