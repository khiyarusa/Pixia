use pixia_commands::{ApplyResponse, BridgeInfo};

const GOLDEN: &str = include_str!("fixtures/bridge.apply.response.json");

#[test]
fn bridge_apply_response_matches_shared_golden_fixture() {
    let response: ApplyResponse = serde_json::from_str(GOLDEN).expect("valid bridge fixture");
    assert!(response.project.validate().is_ok());
    assert_eq!(response.transaction.commands.len(), 2);
    assert_eq!(response.transaction.events.len(), 2);
    assert_eq!(response.undo_depth, 1);
    let mut serialized = serde_json::to_string_pretty(&response).unwrap();
    serialized.push('\n');
    assert_eq!(serialized, GOLDEN);
}

#[test]
fn bridge_info_serializes_camel_case_fields() {
    let json = serde_json::to_string(&BridgeInfo::current()).unwrap();
    assert!(json.contains("\"bridgeVersion\":1"));
    assert!(json.contains("\"irSchemaVersion\":19"));
}
