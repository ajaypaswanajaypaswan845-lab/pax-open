# Pax Open (`pax-open`)

> An open-source, self-hostable AI grand strategy & worldbuilding sandbox inspired by Pax Historia — built on a **hardcore Rust backend + TypeScript WebGL frontend** architecture and engineered from day one for **multi-agent collaborative development**.

## Architecture Highlights

- **Single Source of Truth in Rust (`crates/pax-contracts`)**: Domain models, tagged `AtomicOperation` enums, and API DTOs are defined once in Rust (`serde` + `ts-rs` + `schemars`), automatically generating TypeScript definitions (`packages/contracts-ts`) and JSON Schemas for LLM Structured Outputs.
- **Pure Rust GIS Pipeline (`crates/pax-map-pipeline`)**: Zero Python dependency. Uses `geo`, `geojson`, and `polylabel` for topology repair, vertex simplification, symmetric `neighbors` graph generation, and label anchor placement (WASM-ready).
- **High-Efficiency Rust Server (`crates/pax-server`)**: `Axum` + `Tokio` + `SQLx` (SQLite WAL, runtime queries) with Event Sourcing + periodic snapshots, Two-Phase AI Simulation + deterministic exhaustive `match` guardrails, REST + SSE streaming, and `Idempotency-Key` turn locking.
- **GPU-Accelerated Map Frontend (`apps/web`)**: `Vite` + `React` + `TypeScript` + `MapLibre GL JS` using static GeoJSON sources and `setFeatureState` $O(\Delta)$ GPU styling updates (never storing GeoJSON geometry in React state).
- **Copyright-Safe Content Pipeline (`ADR-007`)**: Public hub strictly restricted to public-domain history, CC-licensed worlds, and original scenarios; private book/novel import strictly isolated to user-private saves.

## Repository Layout

```text
pax-open/
├── AGENTS.md                     # Master AI Agent operating manual (PR / Review / Commit / Rust rules)
├── CONTRIBUTING.md               # Human & Agent contribution guide
├── SECURITY.md                   # Security & DMCA / IP takedown policy
├── Cargo.toml                    # Rust workspace + strict Clippy/Rustc lints
├── rust-toolchain.toml           # Pinned stable Rust toolchain
├── rustfmt.toml                  # Unified Rust formatting rules
├── biome.json                    # Unified TypeScript formatter & linter
├── tsconfig.base.json            # Strict TypeScript compiler baseline
├── docs/
│   ├── WORKFLOW.md               # 5-stage relay & closed-loop rework protocol
│   ├── ADR/                      # Architecture Decision Records (ADR-001 ~ ADR-007)
│   └── PROMPTS/                  # Ready-to-use stage prompts (S1~S5 + Rework)
├── crates/
│   ├── pax-contracts/            # [S1] Frozen Rust domain models -> auto-exports TS + JSON Schema
│   ├── pax-map-pipeline/         # [S2] Pure Rust GIS builder & topology validator CLI
│   └── pax-server/               # [S3] Axum API + SQLite Event Sourcing + Two-Phase AI Harness
├── packages/
│   └── contracts-ts/             # [AUTO-GENERATED] Read-only TS types exported by pax-contracts
├── data/
│   └── scenarios/                # [S2] Verified playable scenario bundles
├── apps/
│   └── web/                      # [S4] Vite + React + MapLibre GL JS frontend
├── e2e/                          # [S5] Full-stack integration & smoke tests
├── tickets/                      # Closed-loop BUG & RFC rework tickets
└── reports/                      # Machine-readable stage gate reports (gate-sN.json)
```

## Quick Start for Agents & Contributors

1. Read [`AGENTS.md`](./AGENTS.md) and [`docs/WORKFLOW.md`](./docs/WORKFLOW.md) before modifying any file.
2. Enable local Conventional Commit hook:
   ```bash
   git config core.hooksPath .githooks
   ```
3. Check your stage write boundaries in `.github/CODEOWNERS`.
4. Never bypass checks (`git commit --no-verify` is strictly prohibited).

## License

[MIT](./LICENSE)
