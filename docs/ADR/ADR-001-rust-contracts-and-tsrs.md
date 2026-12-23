# ADR-001: Hardcore Rust Backend + Single-Direction `ts-rs` TypeScript Contracts

- **Status**: Accepted
- **Decision**: Build all backend, domain contract, and offline GIS tooling in a single Rust Cargo Workspace (`pax-contracts`, `pax-map-pipeline`, `pax-server`). Export TypeScript bindings automatically from `pax-contracts` into `packages/contracts-ts/src/generated/` using `ts-rs`, and JSON Schemas using `schemars`.
- **Rationale**: Eliminates Python as a third language, leverages Rust's exhaustive `enum` / `match` checking for state transitions, produces a tiny single-binary server, and prevents cross-language contract drift via CI diff enforcement.
