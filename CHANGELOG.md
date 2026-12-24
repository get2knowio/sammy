# Changelog

All notable changes to Sammy are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project
uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Rust project scaffold, multi-platform CI, and the Spec Kit workflow with the
  queued validation and implementation prompts.
- Governance baseline: security policy, contributing guide, code owners, issue
  and pull request templates, Dependabot, PR-title lint, CodeQL and dependency
  review.
- Trust boundary decision (`docs/decisions/01-trust.md`): which identities
  Sammy can enforce, and a verdict for each local and federated deployment.
- Mail contract decision (`docs/decisions/02-mail.md`): the `mail.search` contract,
  what Apple Mail, classic Outlook and new Outlook document about meeting it,
  synthetic fixtures (`fixtures/mail/`) and a contract test. No mail
  functionality is shipped.
- MCP interoperability decision (`docs/decisions/03-mcp.md`): the SDK and protocol revision
  exercised, how `mail.search` maps onto MCP, and separate local and remote recommendations.
  With it, a prototype under `experiments/mcp/` (a mock server, an independent client probe and
  a repeatable transcript over synthetic fixtures), checked in CI. The shipped program is
  unchanged and no MCP server is shipped.
- The policy core (`crates/sammy-core`, a library with no dependency): deny by default; allow,
  deny and ask per operation and mailbox; a changed policy voids earlier decisions; a provider
  can be reached only with a request the engine authorized. With it, a loader for the owner
  policy document that rejects unknown and repeated keys, an example policy
  (`fixtures/policy/`), and the evidence in `docs/verification/`. Nothing is served and the
  shipped program behaves as before.
