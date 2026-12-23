//! Scenario manifest, map metadata, polities, leaders, flags, and battalions.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Supported map projection modes (`ADR-002`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub enum Projection {
    Mercator,
    Globe,
    Planar,
}

/// Content copyright classification (`ADR-007`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub enum ContentLicense {
    PublicDomain,
    Cc0,
    CcBy,
    Original,
    PrivateUserImport,
}

/// Strategic terrain classification used by the AI and deterministic validator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub enum RegionType {
    Land,
    Coastal,
    Ocean,
    Strait,
}

/// Flag / coat-of-arms source supporting `lipis/flag-icons` (MIT) and `Azgaar/Armoria` (MIT/CC0).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub enum FlagSource {
    /// ISO 3166-1 alpha-2 code rendered via `lipis/flag-icons`.
    FlagIcon { code: String },
    /// Deterministic procedural heraldry rendered via `Azgaar/Armoria`.
    Armoria { seed: String, style: String },
    /// Custom user/scenario asset URL (must comply with `ADR-007`).
    CustomUrl { url: String },
}

/// Strategic region metadata (strictly separated from GeoJSON vertex coordinates).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct RegionMeta {
    pub id: String,
    pub name: String,
    pub region_type: RegionType,
    pub owner_id: Option<String>,
    /// Symmetric undirected adjacency list verified by `pax-map-pipeline`.
    pub neighbors: Vec<String>,
    /// `[lng, lat]` anchor point computed via pole-of-inaccessibility (`polylabel`).
    pub label_point: [f64; 2],
    #[serde(default)]
    pub tags: Vec<String>,
}

/// Structured political leader or advisor persona.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct Leader {
    pub id: String,
    pub name: String,
    pub title: String,
    pub polity_id: String,
    pub bio: String,
    #[serde(default)]
    pub traits: Vec<String>,
}

/// Playable or AI-controlled nation / faction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct Polity {
    pub id: String,
    pub name: String,
    /// Hex color string, e.g. `#3b82f6`.
    pub color: String,
    pub flag: FlagSource,
    pub capital_region_id: Option<String>,
    pub summary: String,
    pub leader_id: Option<String>,
}

/// Mobile military unit tracked on the strategic map.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct Battalion {
    pub id: String,
    pub name: String,
    pub owner_id: String,
    pub region_id: String,
    pub strength: u32,
}

/// Bilateral diplomatic state between two polities.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct DiplomaticRelation {
    pub polity_a: String,
    pub polity_b: String,
    /// Score from -100 (total war) to +100 (ironclad alliance).
    pub score: i32,
    pub status: DiplomaticStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub enum DiplomaticStatus {
    War,
    Hostile,
    Neutral,
    Friendly,
    Allied,
    Vassal,
}

/// Root manifest for a playable scenario bundle (`manifest.json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../../packages/contracts-ts/src/generated/")]
pub struct ScenarioManifest {
    pub id: String,
    pub title: String,
    pub description: String,
    pub start_date: String,
    pub projection: Projection,
    pub license: ContentLicense,
    /// Relative path to static GeoJSON geometry file, e.g. `regions.geojson`.
    pub geometry_file: String,
    /// Static cached prefix describing historical/world context (`ADR-005`).
    pub world_before: String,
    /// Static cached prefix defining simulation rules (`ADR-005`).
    pub simulation_rules: String,
    pub regions: Vec<RegionMeta>,
    pub polities: Vec<Polity>,
    pub leaders: Vec<Leader>,
    #[serde(default)]
    pub battalions: Vec<Battalion>,
    #[serde(default)]
    pub relations: Vec<DiplomaticRelation>,
}
