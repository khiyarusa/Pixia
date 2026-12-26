use pixia_ir::{deserialize_project, serialize_project, ValidationError};

const GOLDEN: &str = include_str!("fixtures/project.v1.json");

#[test]
fn golden_v1_project_round_trips_byte_identically() {
    let project = deserialize_project(GOLDEN).expect("golden fixture must validate");
    assert_eq!(project.name, "Golden Slice");
    assert_eq!(project.scenes.len(), 1);
    assert_eq!(project.scenes[0].entities.len(), 2);
    assert_eq!(project.scenes[0].layers.len(), 2);
    assert_eq!(project.scenes[0].layers[0].get_tile(1, 0), 1);
    assert_eq!(serialize_project(&project).unwrap(), GOLDEN);
}

#[test]
fn golden_v1_rejects_corrupted_next_id_without_panicking() {
    let corrupted = GOLDEN.replace("\"nextId\": 8", "\"nextId\": 2");
    let error = deserialize_project(&corrupted).unwrap_err();
    assert!(matches!(
        error,
        pixia_ir::ProjectFileError::Validation(ValidationError::NextIdTooSmall { .. })
    ));
}
