//! `@pax/contracts` — Single Source of Truth for Rust & TypeScript schemas.
//!
//! Stage S1 populates all domain structs, `AtomicOperation` tagged enums,
//! and API DTOs here, exporting TS types via `ts-rs` to
//! `packages/contracts-ts/src/generated/`.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const CONTRACT_VERSION: &str = "0.1.0-bootstrap";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub enum Projection {
    Mercator,
    Globe,
    Planar,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct ContractHealth {
    pub version: String,
    pub default_projection: Projection,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bootstrap_contract_serializes() {
        let health = ContractHealth {
            version: CONTRACT_VERSION.to_string(),
            default_projection: Projection::Mercator,
        };
        let json = serde_json::to_string(&health);
        assert!(json.is_ok());
    }
}
