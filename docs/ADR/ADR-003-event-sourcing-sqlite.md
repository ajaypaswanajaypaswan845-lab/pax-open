# ADR-003: Event Sourcing + Periodic Snapshots on SQLite WAL (`sqlx` Runtime)

- **Status**: Accepted
- **Decision**: Persist game state as append-only `turn_events` + periodic `state_snapshots` (every 5 turns) in SQLite WAL via `sqlx` runtime queries (`sqlx::query` / `sqlx::query_as`, never compile-time `query!` macros).
- **Rationale**: Guarantees deterministic Rewind and timeline branching with atomic memory truncation, zero-ops single-file deployment, and frictionless offline/CI builds for AI agents.
