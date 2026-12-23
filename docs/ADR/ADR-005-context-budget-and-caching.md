# ADR-005: Context Budgeting, Per-Role Model Binding & 10-Turn Chronicle Compression

- **Status**: Accepted (Updated in S1)
- **Decision**:
  1. Never transmit GeoJSON coordinates to LLMs.
  2. Support **Per-Role Model Binding** (`RoleModelRouting`: `narrative`, `cartographer`, `diplomacy`, `consolidator`, `advisor`) so cheap/fast models handle diplomacy & compression while frontier models handle turn resolution.
  3. Partition context into Static Cached Prefix (~25%: `world_before` + `simulation_rules`), Compact Topology Snapshot (~35%), Tiered Memory (~25%: recent turns verbatim + `Event Consolidator` 10-turn `EraSummary` chronicles), and Output buffer (~15%).
- **Rationale**: Cuts long-campaign inference costs dramatically via Prompt Caching and role-appropriate model routing without sacrificing strategic reasoning quality.
