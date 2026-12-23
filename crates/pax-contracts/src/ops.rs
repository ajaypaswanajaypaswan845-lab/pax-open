//! Finite atomic state-mutation operations emitted by the AI Cartographer pass (`ADR-004`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::scenario::{DiplomaticStatus, FlagSource};

/// Finite set of allowed world mutations.
/// Every variant MUST be handled exhaustively by both the Deterministic Validator and Reducer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(tag = "op", rename_all = "snake_case")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub enum AtomicOperation {
    /// Transfer control of a region from its current owner to `to_polity_id`.
    TransferRegion {
        region_id: String,
        to_polity_id: String,
        reason: String,
    },
    /// Spawn a new battalion in a friendly region.
    SpawnBattalion {
        battalion_id: String,
        name: String,
        owner_id: String,
        region_id: String,
        strength: u32,
    },
    /// Move an existing battalion to an adjacent (or reachable coastal) region.
    MoveBattalion {
        battalion_id: String,
        to_region_id: String,
    },
    /// Adjust diplomatic relation score and status between two polities.
    UpdateRelation {
        polity_a: String,
        polity_b: String,
        score_delta: i32,
        new_status: Option<DiplomaticStatus>,
    },
    /// Establish a newly independent or rebel polity with procedural/icon flag support.
    CreatePolity {
        polity_id: String,
        name: String,
        color: String,
        flag: FlagSource,
        capital_region_id: String,
        summary: String,
    },
    /// Dissolve a polity that has ceased to exist.
    DissolvePolity { polity_id: String, reason: String },
}
