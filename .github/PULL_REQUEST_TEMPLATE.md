## Summary

<!-- What changes and why. Link the spec (specs/NNN-slug/) or issue it implements. -->

## Verification

<!-- Commands you ran and what you observed. Say which platforms were actually tested. -->

## Checklist

- [ ] PR title follows Conventional Commits (`feat:`, `fix:`, `docs:`, ...)
- [ ] `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings` and `cargo test` pass
- [ ] Tests use synthetic data only; no real mailbox, account or credential was touched
- [ ] Anything not observed is reported as untested, not as a pass
