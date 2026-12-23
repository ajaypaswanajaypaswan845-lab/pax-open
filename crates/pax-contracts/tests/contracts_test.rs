#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use pax_contracts::{
    atomic_operations_json_schema, AtomicOperation, FlagSource, JumpForwardSseFrame,
    ScenarioManifest, CONTRACT_VERSION,
};

#[test]
fn contract_version_is_v1() {
    assert_eq!(CONTRACT_VERSION, "1.0.0");
}

#[test]
fn mock_tiny_scenario_deserializes_and_is_symmetric() {
    let manifest_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/scenarios/mock_tiny/manifest.json");
    let raw = std::fs::read_to_string(&manifest_path)
        .expect("data/scenarios/mock_tiny/manifest.json must exist");
    let scenario: ScenarioManifest =
        serde_json::from_str(&raw).expect("mock_tiny manifest must conform to ScenarioManifest");

    assert_eq!(scenario.regions.len(), 6);
    assert_eq!(scenario.polities.len(), 3);
    assert_eq!(scenario.leaders.len(), 3);

    // Verify undirected neighbor symmetry
    for region in &scenario.regions {
        for nb_id in &region.neighbors {
            let nb = scenario
                .regions
                .iter()
                .find(|r| &r.id == nb_id)
                .expect("neighbor id must exist");
            assert!(
                nb.neighbors.contains(&region.id),
                "asymmetric neighbor link: {} -> {}",
                region.id,
                nb_id
            );
        }
    }
}

#[test]
fn atomic_operation_roundtrip_and_json_schema() {
    let op = AtomicOperation::CreatePolity {
        polity_id: "rebel_north".to_string(),
        name: "Northern Republic".to_string(),
        color: "#10b981".to_string(),
        flag: FlagSource::Armoria {
            seed: "north-1848".to_string(),
            style: "classic".to_string(),
        },
        capital_region_id: "r1".to_string(),
        summary: "Breakaway maritime republic.".to_string(),
    };
    let encoded = serde_json::to_string(&op).unwrap();
    assert!(encoded.contains(r#""op":"create_polity""#));
    let decoded: AtomicOperation = serde_json::from_str(&encoded).unwrap();
    assert_eq!(op, decoded);

    let schema = atomic_operations_json_schema();
    let schema_json = serde_json::to_string(&schema).unwrap();
    assert!(schema_json.contains("transfer_region"));
    assert!(schema_json.contains("create_polity"));
}

#[test]
fn sse_frame_serializes_tagged_type() {
    let frame = JumpForwardSseFrame::PhaseStarted {
        phase: "cartographer".to_string(),
    };
    let json = serde_json::to_string(&frame).unwrap();
    assert!(json.contains(r#""type":"phase_started""#));
}
