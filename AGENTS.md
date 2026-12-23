# AGENTS.md — AI Coding Agent Operating Manual (Rust + TS Edition)

This repository is engineered for **multi-agent collaborative development** (Gemini / Claude / Codex / Cursor agents). Every agent touching this repository MUST follow these rules verbatim.

---

## 1. Non-Negotiable Architecture Red Lines (ADRs)

Read `docs/ADR/` for complete rationale. Summary:

1. **Single-Direction Rust -> TS Contracts (`ADR-001`)**: `crates/pax-contracts` is the sole schema source of truth. Run `cargo test -p pax-contracts` to auto-export TypeScript types into `packages/contracts-ts/src/generated/` via `ts-rs` and JSON Schemas via `schemars`. **NEVER hand-edit generated `.ts` files.**
2. **GPU-Only Map Updates (`ADR-002`)**: Never store GeoJSON geometry or coordinates in React State or Zustand. Load static geometry into MapLibre GL JS once, and apply turn ownership/color/mode diffs via `map.setFeatureState(...)`.
3. **Event Sourcing + Snapshot (`ADR-003`)**: Never overwrite historical turns in place. World state is a pure Rust fold `reduce(snapshot, turn_events)` persisted in SQLite WAL via `sqlx`. Rewind MUST atomically truncate or branch future events and memories.
4. **Exhaustive Deterministic AI Guardrails (`ADR-004`)**: LLM output never mutates world state directly. Enforce Two-Phase Simulation (Narrative -> Structured `AtomicOperation` enum -> Deterministic Validator with exhaustive `match`). Invalid transitions retry up to 2 times with structured error feedback, then drop with `validation_warnings`.
5. **Context Budget & Prefix Caching (`ADR-005`)**: Never send GeoJSON coordinates to an LLM. Keep `world_before + simulation_rules` byte-identical at the prompt prefix to maximize Prompt Caching.
6. **REST + SSE + Idempotency (`ADR-006`)**: Use REST + `axum::response::Sse` (no WebSocket). `Jump Forward` MUST require `Idempotency-Key` and optimistic turn locking.
7. **Copyright & IP Safety (`ADR-007`)**: Public scenarios are strictly limited to public-domain history, CC-licensed worlds, or original fiction. User-uploaded copyrighted books/novels may ONLY be parsed into private, non-shareable personal saves.

---

## 2. Rust Anti-Footgun Rules for AI Agents (Mandatory)

To prevent multi-agent borrow-checker loops and flaky builds, every Rust agent MUST obey these 5 rules:

1. **Owned Types Over Lifetimes**: Domain structs, DTOs, and async service boundaries MUST use owned types (`String`, `Vec<T>`, `Arc<T>`). Do **not** introduce custom lifetime parameters (`<'a>`) in business logic.
2. **No `sqlx::query!` Compile-Time Macros**: Always use runtime `sqlx::query()` / `sqlx::query_as()` with explicit migrations in `crates/pax-server/migrations/`. Agents and CI must never block on a live `DATABASE_URL` during `cargo check`.
3. **Zero `unwrap()` / `dbg!()` in Production Code**: `unwrap_used = "deny"` and `unsafe_code = "forbid"` are enforced at workspace level. Propagate errors with `thiserror` / `anyhow` and `?` (tests may use `#[allow(clippy::unwrap_used)]`).
4. **Defensive External LLM Parsing**: Third-party OpenAI-compatible endpoints vary in optional fields. Parse outer HTTP responses defensively (`serde_json::Value` or `#[serde(default)]`), then strictly deserialize inner `AtomicOperation` payloads against `pax-contracts`.
5. **Axum Handler Clarity**: Keep handlers thin (`State<AppState>`, `Json<Req>`, `Result<Json<Res>, AppError>`); put business logic in pure testable service modules so `Send + Sync` errors stay isolated and trivial to fix.

---

## 3. Directory Ownership & Write Boundaries

| Stage | Role | Allowed Write Paths | Forbidden / Read-Only |
| :--- | :--- | :--- | :--- |
| **S1** | Architect & Contracts | `crates/pax-contracts/`, `packages/contracts-ts/` (auto-exported), `docs/ADR/`, root configs | `crates/pax-map-pipeline/`, `crates/pax-server/`, `apps/` |
| **S2** | Rust Map & Data Pipeline | `crates/pax-map-pipeline/`, `data/scenarios/`, `reports/gate-s2.json` | `crates/pax-contracts/`, `crates/pax-server/`, `apps/` |
| **S3** | Rust Backend & AI Harness | `crates/pax-server/`, `reports/gate-s3.json` | `crates/pax-contracts/`, `apps/web/`, `data/` |
| **S4** | TS Frontend & Map UI | `apps/web/`, `reports/gate-s4.json` | `crates/`, `packages/contracts-ts/`, `data/` |
| **S5** | QA / E2E / Release | `e2e/`, `Dockerfile`, `docker-compose.yml`, `tickets/`, `reports/gate-s5.json` | Do NOT hack upstream code; file a `BUG` or `RFC` ticket |

If your stage requires a contract change in `crates/pax-contracts/`, **STOP** and open `tickets/RFC-xxx.md` (and a GitHub Issue labeled `type:rfc-contract`) routed to **S1**.

---

## 4. Git Branch & Commit Standard

### Branch Naming
- Feature: `feat/s<stage>-<short-kebab-topic>` (e.g. `feat/s3-axum-sse-engine`)
- Bug rework: `fix/bug-<id>-<short-topic>` (e.g. `fix/bug-003-coastal-validator`)
- Contract RFC: `rfc/contracts-v<semver>` (e.g. `rfc/contracts-v1.1.0`)

### Commit Message Format (Conventional Commits 1.0 — Enforced by `.githooks/commit-msg`)
```text
<type>(<scope>): <imperative summary, 3-72 chars>

[optional body: explain WHY, not just WHAT]

[optional footer: Refs #12 / Closes BUG-003 / BREAKING CHANGE: ...]
```
- **Allowed `<type>`**: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`
- **Allowed `<scope>`**: `contracts`, `map`, `server`, `web`, `e2e`, `ci`, `docs`, `qa`, `release`
- **Strictly Forbidden**: `git commit --no-verify`, committing secrets/API keys/tokens, or mixing unrelated refactors into bug-fix PRs.

---

## 5. Pull Request Standard (For Agents Opening PRs)

1. **Cohesive & Reviewable**: One ticket or milestone per PR; target `<= 600` changed hand-written lines.
2. **Complete PR Template**: Fill `.github/PULL_REQUEST_TEMPLATE.md` including ticket link, stage label (`stage:s1`–`stage:s5`), ADR checklist, and exact gate output.
3. **Green Local Gate**: Run `pnpm gate:sN` (and if touching `pax-contracts`, commit the regenerated `packages/contracts-ts/src/generated/` files) and update `reports/gate-sN.json`.
4. **TDD for Bug Fixes**: Every `fix/` PR MUST include a failing-before / passing-after regression test. Never weaken or delete test assertions to turn CI green.

---

## 6. Code Review Standard (For Agents Reviewing PRs)

Review every PR in this exact order and output `APPROVE` or `REQUEST_CHANGES`:

1. **Ownership & Contract Drift (Blocker)**: Files stay within stage boundaries; `packages/contracts-ts/src/generated/` matches `cargo test -p pax-contracts` with zero manual edits.
2. **Rust Safety & ADR Compliance (Blocker)**: Zero `unsafe`, zero production `unwrap()`, no `sqlx::query!` macros, exhaustive `match` on `AtomicOperation`, no GeoJSON in React state, `Idempotency-Key` enforced on `Jump Forward`.
3. **Security & Copyright (Blocker)**: Zero hardcoded tokens/keys, zero SQL injection or path traversal, zero copyrighted third-party text bundled into public scenarios.
4. **Test Coverage (Blocker)**: Edge cases covered (illegal non-adjacent territory grab, duplicate idempotency key, rewind memory truncation).
5. **Maintainability (Non-blocking)**: Prefix optional suggestions with `[nit]`.

---

## 7. Closed-Loop Rework & Circuit Breaker

- On verification failure, S5 or the reviewer files `tickets/BUG-xxx.md` (with a reproducible Red Test) or `tickets/RFC-xxx.md`.
- **Circuit Breaker**: Maximum **2 automated rework attempts (`Attempt 2/2`)** per `BUG-xxx`. If still red, mark `ESCALATED` and halt for human architectural arbitration.
