# ADR-004: Two-Phase AI Simulation & Exhaustive Rust Validator

- **Status**: Accepted
- **Decision**: Split `Jump Forward` into Phase 1 (Narrative generation) and Phase 2 (Structured Output extracting `Vec<AtomicOperation>`), followed by an exhaustive `match` deterministic validator checking `region_id` existence, ownership, and graph adjacency / coastal reach. Retry invalid ops up to 2 times with error feedback; drop remaining invalid ops with `validation_warnings`.
- **Rationale**: Combines creative LLM storytelling with compile-time-verified topological integrity.
