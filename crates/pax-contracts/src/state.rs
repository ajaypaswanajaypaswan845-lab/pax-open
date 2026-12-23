//! Tree-branching event-sourced timeline & snapshot state models (`ADR-003`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ops::AtomicOperation;
use crate::scenario::{Battalion, DiplomaticRelation, Leader, Polity, RegionMeta};

/// A historical narrative event generated during `Jump Forward`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct TurnEvent {
    pub id: String,
    pub headline: String,
    pub narrative: String,
    #[serde(default)]
    pub involved_polities: Vec<String>,
    #[serde(default)]
    pub involved_regions: Vec<String>,
}

/// Non-fatal warning recorded when the Deterministic Validator drops an illegal LLM op.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct ValidationWarning {
    pub code: String,
    pub message: String,
    pub dropped_operation_json: Option<String>,
}

/// Immutable delta committed for a single timeline node (turn).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct TurnDelta {
    pub node_id: String,
    pub parent_node_id: Option<String>,
    pub branch_id: String,
    pub turn_number: u32,
    pub in_game_date: String,
    pub player_actions: Vec<String>,
    pub events: Vec<TurnEvent>,
    pub operations: Vec<AtomicOperation>,
    #[serde(default)]
    pub validation_warnings: Vec<ValidationWarning>,
}

/// Compressed chronicle produced every ~10 turns by `Event Consolidator` (`ADR-005`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct EraSummary {
    pub id: String,
    pub branch_id: String,
    pub from_turn: u32,
    pub to_turn: u32,
    pub summary: String,
}

/// Named branch in the tree-branching timeline DAG (`ADR-003`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct TimelineBranch {
    pub branch_id: String,
    pub name: String,
    pub root_node_id: String,
    pub head_node_id: String,
    pub created_at: String,
}

/// Lightweight node summary for rendering the branching timeline selector in UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct TimelineNodeSummary {
    pub node_id: String,
    pub parent_node_id: Option<String>,
    pub branch_id: String,
    pub turn_number: u32,
    pub in_game_date: String,
    pub headline: String,
}

/// Materialized world state at a given timeline node (never contains GeoJSON vertex arrays).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct GameState {
    pub save_id: String,
    pub scenario_id: String,
    pub player_polity_id: String,
    pub active_branch_id: String,
    pub current_node_id: String,
    pub turn_number: u32,
    pub in_game_date: String,
    pub queued_actions: Vec<String>,
    pub regions: Vec<RegionMeta>,
    pub polities: Vec<Polity>,
    pub leaders: Vec<Leader>,
    pub battalions: Vec<Battalion>,
    pub relations: Vec<DiplomaticRelation>,
    pub era_summaries: Vec<EraSummary>,
    pub recent_deltas: Vec<TurnDelta>,
}
