---
prompt: "SP-002"
title: "Prove the mail contract works across platforms"
target: "002-mail-contract"
depends_on: ["001-trust-boundary"]
source: "Notion: Sammy · Validation and implementation prompts, prompt 02"
---

# 02 — Prove the mail contract works across platforms

Sammy is a Rust MCP broker that lets the computer owner grant specific actions to AI agents. The device makes the final access decision. Keep the core independent of any model or agent runtime.

## Prerequisites

Read docs/decisions/01-trust.md. Use only isolated test profiles.

## Deliverable

docs/decisions/02-mail.md and fixtures/mail/

## Work

Test whether one Rust MailProvider contract can cover Apple Mail on macOS and classic Outlook on Windows. Check official app documentation, versions and consent requirements. Assess new Outlook separately. Use a disposable read-only probe where a suitable host and authorized test profile exist. Never query a personal inbox.

Define mail.search with an account-bound mailbox alias, literal subject substring and limit 1–5. Specify matching, timestamp format, tie-breaking, errors, result fields and opaque ID lifetime. Seed fixtures with six personal receipts, a newer matching work receipt, a nonmatch and a subject that looks like an instruction. Include a tie. Write the exact expected ordered IDs for a five-result search using stable fixture labels.

Record the smallest native permission needed, what the app can access beyond the grant, whether a query can stay inside one mailbox and whether unread flags change. Compare JMAP RFC 8621 for vocabulary only. Document unsupported cases without introducing cloud fallback.

Pass the contract if fixtures are deterministic and scoped. Report observed, documented and untested results separately for each platform. A missing host leaves that native adapter unverified and does not block synthetic development.

Read repository instructions and existing work first. Use synthetic data only. If a prerequisite fails, record the gap and continue only independent checks. Report changed files, commands run, actual results, skipped checks and the next decision. Never claim an unobserved pass.
