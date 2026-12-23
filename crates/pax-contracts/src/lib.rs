//! `@pax/contracts` — Frozen v1.0.0 Single Source of Truth for Rust & TypeScript.

pub mod api;
pub mod ops;
pub mod scenario;
pub mod state;

pub use api::*;
pub use ops::*;
pub use scenario::*;
pub use state::*;

pub const CONTRACT_VERSION: &str = "1.0.0";

/// Generate JSON Schema for `Vec<AtomicOperation>` to constrain LLM Cartographer Structured Outputs.
pub fn atomic_operations_json_schema() -> schemars::schema::RootSchema {
    schemars::schema_for!(Vec<AtomicOperation>)
}
