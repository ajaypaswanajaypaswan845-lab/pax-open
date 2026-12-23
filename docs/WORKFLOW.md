# Multi-Agent Relay & Closed-Loop Engineering Workflow (Rust + TS)

## 1. Collaboration Modes

1. **GitHub PR Mode (Recommended)**: Each Agent branches off `main`, implements its assigned stage, runs `pnpm gate:sN`, opens a PR with `.github/PULL_REQUEST_TEMPLATE.md`, passes `CI Quality Gate (Rust + TS)`, and merges after review.
2. **Offline Zip Relay Mode**: Always include `.git/` inside handoff zips (exclude `target/`, `node_modules/`, `dist/`) so every session preserves commit history and green tags (`s1-pass` ~ `v1.0.0`).

## 2. Five-Stage Pipeline

| Stage | Ownership | Gate Command | Tag |
| :--- | :--- | :--- | :--- |
| **S1** | `crates/pax-contracts/` -> `packages/contracts-ts/` | `pnpm gate:s1` | `s1-pass` |
| **S2** | `crates/pax-map-pipeline/` + `data/scenarios/` | `pnpm gate:s2` | `s2-pass` |
| **S3** | `crates/pax-server/` | `pnpm gate:s3` | `s3-pass` |
| **S4** | `apps/web/` | `pnpm gate:s4` | `s4-pass` |
| **S5** | `e2e/`, `Dockerfile`, `docker-compose.yml` | `pnpm gate:s5` | `v1.0.0` |

## 3. Closed-Loop Rework Routing

- **UI Bug**: `S5 -> S4 -> S5`
- **Rust Backend / AI Harness Bug**: `S5 -> S3 -> S5`
- **Rust Map Pipeline / Scenario Bug**: `S5 -> S2 -> S5`
- **Contract Change (RFC)**: `Reporter -> S1 (edit Rust structs + re-export ts-rs) -> Affected Stages -> S5`

## 4. Circuit Breaker

Any `BUG-xxx` ticket is capped at **2 automated rework attempts (`Attempt 2/2`)**. If still failing, S5 marks it `ESCALATED` and halts for human architectural decision.
