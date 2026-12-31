//! Stage 48 external map import: golden fixtures per format + malformed fuzz.
use pixia_commands::format_import::{parse_map, parse_tmx};

const TMX: &str = r#"<?xml version="1.0"?><map width="3" height="2" tilewidth="32" tileheight="32" infinite="1"><tileset name="T" tilewidth="32"/><layer name="Ground" width="3" height="2"><data encoding="csv">1,2,0,0,3,4</data></layer><objectgroup><object name="Spawn" type="spawn" x="64" y="32" width="32" height="32"/><object name="Chest" x="96" y="64"/></objectgroup><imagelayer name="bg"/></map>"#;
const LDTK: &str = r#"{"defs":{"tileSize":16},"levels":[{"pxWid":48,"pxHei":32,"layerInstances":[{"__type":"IntGrid","__cWid":3,"__grid":[0,1,0,2,0,0]},{"__type":"Entities","entityInstances":[{"__identifier":"Player","px":[16,8],"width":16,"height":16}]}]}]}"#;
const TSCN: &str = "[gd_scene load_steps=2]\n[node name=\"World\" type=\"Node2D\" parent=\".\"]\nposition = Vector2(10, 20)\n[node name=\"Hero\" type=\"Sprite2D\" parent=\".\"]\nposition = Vector2(30, 40)\ntexture = ExtResource(\"1\")\n[node name=\"Camera\" type=\"Camera2D\" parent=\".\"]\n";

#[test]
fn tiled_ldtk_godot_golden_fixtures_and_limits_reports() {
    let tmx = parse_tmx(TMX).unwrap();
    assert_eq!(tmx.format, "Tiled");
    assert_eq!(
        (tmx.width_tiles, tmx.height_tiles, tmx.tile_size),
        (3, 2, 32)
    );
    assert_eq!(tmx.tiles.len(), 4);
    assert_eq!(tmx.objects.len(), 2);
    assert_eq!(tmx.objects[0].name, "Spawn");
    assert!(tmx.skipped.iter().any(|s| s.contains("infinite")));
    assert!(tmx.skipped.iter().any(|s| s.contains("image")));
    assert!(tmx.report_en.contains("Tiled") && tmx.report_fa.contains("Tiled"));
    assert!(tmx.licence_reminder_en.contains("licence"));
    let ldtk = parse_map("ldtk", LDTK).unwrap();
    assert_eq!(ldtk.tile_size, 16);
    assert_eq!(ldtk.tiles.len(), 2);
    assert_eq!(ldtk.objects.len(), 1);
    assert_eq!(ldtk.objects[0].name, "Player");
    assert!(ldtk.report_en.contains("LDTK"));
    let godot = parse_map("tscn", TSCN).unwrap();
    assert_eq!(godot.format, "Godot");
    assert_eq!(godot.objects.len(), 2);
    assert_eq!(godot.objects[1].name, "Hero");
    assert!((godot.objects[1].x - 30.0).abs() < 0.01);
    assert!(godot.skipped.iter().any(|s| s.contains("texture")));
    assert!(godot.skipped.iter().any(|s| s.contains("Camera2D")));
}

#[test]
fn malformed_external_maps_are_total_and_never_panic() {
    let corpus = [
        ("tmx", ""),
        ("tmx", "<map"),
        (
            "tmx",
            "<map width=\"999999\" height=\"-3\"><layer><data>a,b,c</data></layer></map>",
        ),
        ("ldtk", "{}"),
        ("ldtk", "[]"),
        ("ldtk", "{\"levels\":[{}]}"),
        (
            "ldtk",
            "{\"levels\":[{\"layerInstances\":[{\"__type\":\"Tiles\",\"gridTiles\":\"x\"}]}]}",
        ),
        ("tscn", ""),
        (
            "tscn",
            "[node name=\"X\" type=\"Sprite2D\" position = Vector2(notnum)\"]",
        ),
        ("obj", "anything"),
    ];
    for (format, content) in corpus {
        let result = parse_map(format, content);
        if let Ok(map) = result {
            assert!(map.width_tiles <= 500 && map.height_tiles <= 500);
            assert!(map.tiles.len() <= 60_000);
        }
    }
    // Random-ish garbage corpus must never panic.
    for i in 0..200 {
        let garbage: String = (0..(i * 17 % 300))
            .map(|n| char::from_u32(((n * 7 + i) % 95 + 32) as u32).unwrap())
            .collect();
        let _ = parse_map(["tmx", "ldtk", "tscn"][i % 3], &garbage);
    }
}
