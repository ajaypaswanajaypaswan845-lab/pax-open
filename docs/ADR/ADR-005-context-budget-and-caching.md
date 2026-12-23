# ADR-005: Context Budgeting, Prefix Caching & Tiered Memory

- **Status**: Accepted
- **Decision**: Never transmit GeoJSON coordinates to LLMs. Partition prompt context into: Static Cached Prefix (~25%: system + `world_before` + `simulation_rules`), Compact Topology Snapshot (~35%), Tiered Memory (~25%: last 3 turns verbatim + `Event Consolidator` era summaries), and Action/Output buffer (~15%).
- **Rationale**: Controls long-campaign token costs via Prompt Caching and prevents context degradation.
