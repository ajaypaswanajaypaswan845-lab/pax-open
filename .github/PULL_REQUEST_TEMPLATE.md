## Summary

- **Stage**: `S1` / `S2` / `S3` / `S4` / `S5` / `Rework`
- **Related Ticket / Issue**: `Closes #` or `Refs tickets/BUG-xxx.md`
- **Summary of Changes**:
  - 

## Ownership & Contract Checklist

- [ ] Changes stay strictly within my assigned stage write paths (`AGENTS.md` §3).
- [ ] Does **NOT** modify `crates/pax-contracts/` (or has approved `RFC-xxx` + `type:rfc-contract` label).
- [ ] `packages/contracts-ts/src/generated/` was NOT manually edited (regenerated via `cargo test -p pax-contracts` if contracts changed).
- [ ] No secrets, API keys, `.env` files, or copyrighted third-party text introduced.

## Rust & ADR Compliance Checklist

- [ ] (Rust) Zero `unsafe`, zero production `unwrap()`, no `sqlx::query!` compile-time macros, owned types in business logic.
- [ ] (AI Harness) Deterministic validator enforces exhaustive `match` + adjacency/ownership checks before state commit.
- [ ] (Backend) State mutations are transactional, event-sourced, and idempotent (`Idempotency-Key`).
- [ ] (Frontend) No GeoJSON geometry in React/Zustand state; map diffs use `setFeatureState`.

## Verification Gate Evidence

```text
Command: pnpm gate:sN
Result: PASS
```
