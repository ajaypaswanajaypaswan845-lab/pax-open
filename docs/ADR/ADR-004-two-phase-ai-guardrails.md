# ADR-004: Two-Phase AI Simulation (Narrative + Cartographer Pass) & Exhaustive Rust Validator

- **Status**: Accepted (Updated in S1)
- **Decision**: Split `Jump Forward` into:
  1. **Phase 1 (Narrative Pass)**: High-creativity model generates historical events and diplomatic reactions.
  2. **Phase 2 (Cartographer Pass)**: Dedicated structured-output pass reconciles narrative outcomes into `Vec<AtomicOperation>` (`TransferRegion`, `SpawnBattalion`, `MoveBattalion`, `UpdateRelation`, `CreatePolity`, `DissolvePolity`) validated against `schemars` JSON Schema.
  3. **Phase 3 (Deterministic Rust Validator)**: Exhaustive `match` checks `region_id` existence, ownership, graph adjacency / `coastal` naval reach. Invalid ops retry up to 2 times with structured error feedback; remaining invalid ops are dropped with `ValidationWarning`.
- **Rationale**: Decouples prose quality from strict graph-topological consistency so LLM hallucinations can never corrupt the map state.
