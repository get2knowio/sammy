# Spec prompts

The queue `/speckit-next` reads when it is run without an argument. Each file is
one prompt, migrated from the Notion page "Sammy · Validation and implementation
prompts"; the prompt text is unchanged apart from the added headings and one
dated correction in SP-003.

The next prompt is the lowest-numbered one whose target spec directory has no
`plan.md` yet. Prompt numbers and spec directory numbers are the same on
purpose, so a bare number is unambiguous.

| Prompt | Establishes | Target spec | Depends on |
| --- | --- | --- | --- |
| [SP-001](SP-001-trust-boundary.md) | Validate the trust boundary | `specs/001-trust-boundary/` | — |
| [SP-002](SP-002-mail-contract.md) | Prove the mail contract works across platforms | `specs/002-mail-contract/` | 001 |
| [SP-003](SP-003-mcp-interoperability.md) | Test MCP interoperability before choosing the transport | `specs/003-mcp-interoperability/` | 001, 002 |
| [SP-004](SP-004-policy-engine.md) | Build the Rust policy engine | `specs/004-policy-engine/` | 001, 002, 003 |
| [SP-005](SP-005-local-mcp-search.md) | Deliver the first local MCP search | `specs/005-local-mcp-search/` | 002, 003, 004 |
| [SP-006](SP-006-approvals-revocation-audit.md) | Add local approvals, revocation and audit | `specs/006-approvals-revocation-audit/` | 005 |
| [SP-007](SP-007-macos-mail-search.md) | Implement macOS mail search | `specs/007-macos-mail-search/` | 002, 005 |
| [SP-008](SP-008-windows-mail-search.md) | Implement Windows mail search | `specs/008-windows-mail-search/` | 002, 005 |
| [SP-009](SP-009-paired-remote-device.md) | Prototype a paired remote device | `specs/009-paired-remote-device/` | 001, 003, 006 |
| [SP-010](SP-010-release-verification.md) | Verify the release claims | `specs/010-release-verification/` | 006 |

07 and 08 need a prepared macOS and Windows host respectively, and 09 only
proceeds if 01 and 03 find federation viable. To run one out of order, name it:
`/speckit-next SP-007`.
