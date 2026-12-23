# ADR-003: Tree-Branching Event Sourcing (DAG) + Snapshots on SQLite WAL

- **Status**: Accepted (Updated in S1)
- **Decision**: Persist game history as an append-only **Tree/DAG of `TimelineNode`s** (`node_id`, `parent_node_id`, `branch_id`, `turn_number`) + periodic `state_snapshots` (every 5 turns) in SQLite WAL via `sqlx` runtime queries (never compile-time `query!` macros).
- **Rationale**: Inspired by `tel-0s/pax-futura` (MIT), modeling turns as a tree rather than a destructive linear stack allows players to rewind to any historical node and fork a parallel timeline branch while keeping old branches intact for comparison. Memory summaries (`EraSummary`) are scoped per branch/node to prevent future-memory leakage.
