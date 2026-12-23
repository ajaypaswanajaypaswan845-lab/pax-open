//! REST & SSE API DTOs including Per-Role Model Binding (`ADR-005` & `ADR-006`).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::state::{GameState, TimelineBranch, TimelineNodeSummary, TurnDelta, ValidationWarning};

/// Endpoint + model selector for a single AI role.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct ModelEndpointSpec {
    /// OpenAI-compatible base URL, or `"mock"` for deterministic offline mode.
    pub base_url: String,
    pub model: String,
}

/// Per-role LLM routing configuration (`ADR-005`, inspired by `pax-futura`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct RoleModelRouting {
    pub narrative: ModelEndpointSpec,
    pub cartographer: ModelEndpointSpec,
    pub diplomacy: ModelEndpointSpec,
    pub advisor: ModelEndpointSpec,
    pub consolidator: ModelEndpointSpec,
}

/// Requested time jump duration for `Jump Forward`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub enum JumpSpan {
    OneWeek,
    OneMonth,
    ThreeMonths,
    SixMonths,
    OneYear,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct CreateSaveRequest {
    pub scenario_id: String,
    pub player_polity_id: String,
    pub save_name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct CreateSaveResponse {
    pub state: GameState,
    pub branches: Vec<TimelineBranch>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct QueueActionsRequest {
    pub actions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct JumpForwardRequest {
    pub expected_turn: u32,
    pub jump_span: JumpSpan,
    pub model_routing: Option<RoleModelRouting>,
}

/// Server-Sent Event frame emitted during `Jump Forward` (`ADR-006`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub enum JumpForwardSseFrame {
    PhaseStarted {
        phase: String,
    },
    NarrativeChunk {
        text: String,
    },
    CartographerPass {
        operation_count: u32,
    },
    Warning {
        warning: ValidationWarning,
    },
    Completed {
        delta: Box<TurnDelta>,
        state: Box<GameState>,
    },
    Error {
        code: String,
        message: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct DiplomacyChatRequest {
    pub target_polity_id: String,
    pub message: String,
    pub model_override: Option<ModelEndpointSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct AdvisorChatRequest {
    pub message: String,
    pub model_override: Option<ModelEndpointSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub enum ChatSseFrame {
    Chunk { text: String },
    Done { full_text: String },
    Error { code: String, message: String },
}

/// Rewind to any historical node, optionally forking a new named timeline branch (`ADR-003`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct RewindRequest {
    pub target_node_id: String,
    /// If provided, creates a new branch rooted at `target_node_id` instead of truncating.
    pub fork_branch_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct RewindResponse {
    pub state: GameState,
    pub branches: Vec<TimelineBranch>,
    pub timeline_nodes: Vec<TimelineNodeSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct ApiErrorResponse {
    pub code: String,
    pub message: String,
}
