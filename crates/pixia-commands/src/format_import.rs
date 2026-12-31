//! Stage 48 external map import (Tiled TMX, LDtk JSON, Godot TSCN subset).
//! Parsers are total over malformed input and never panic; unsupported
//! features are listed in the fa/en report instead of silently dropped.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ImportedObject {
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub kind: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ParsedMap {
    pub format: String,
    pub width_tiles: u32,
    pub height_tiles: u32,
    pub tile_size: u32,
    pub tiles: Vec<(u32, u32, u16)>,
    pub objects: Vec<ImportedObject>,
    pub skipped: Vec<String>,
    pub report_fa: String,
    pub report_en: String,
    pub licence_reminder_fa: String,
    pub licence_reminder_en: String,
}

fn attr<'a>(tag: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("{key}=");
    let idx = tag.find(&needle)?;
    let rest = &tag[idx + needle.len()..];
    let quote = rest.chars().next()?;
    if quote != '"' && quote != '\'' {
        let end = rest
            .find(|c: char| c.is_whitespace() || c == '>' || c == '/')
            .unwrap_or(rest.len());
        return Some(&rest[..end]);
    }
    let rest = &rest[1..];
    let end = rest.find(quote)?;
    Some(&rest[..end])
}

fn decode_xml_attr(value: &str) -> String {
    value
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
}

fn finish(mut map: ParsedMap) -> ParsedMap {
    map.tiles.sort_by_key(|(x, y, _)| (*y, *x));
    map.skipped.sort();
    map.skipped.dedup();
    let skipped_fa = if map.skipped.is_empty() {
        "هیچ".to_string()
    } else {
        map.skipped.join("، ")
    };
    let skipped_en = if map.skipped.is_empty() {
        "none".to_string()
    } else {
        map.skipped.join(", ")
    };
    map.report_fa = format!(
        "قالب {}: {}×{} خانه ({} پیکسل)، {} موجودیت، {} کاشی. رد شده: {}",
        map.format,
        map.width_tiles,
        map.height_tiles,
        map.tile_size,
        map.objects.len(),
        map.tiles.len(),
        skipped_fa
    );
    map.report_en = format!(
        "{} map: {}×{} tiles ({} px), {} entities, {} tiles. Skipped: {}",
        map.format,
        map.width_tiles,
        map.height_tiles,
        map.tile_size,
        map.objects.len(),
        map.tiles.len(),
        skipped_en
    );
    map.licence_reminder_fa =
        "تصویرها و صدای قالب واردشده مجوز خودت را دارن؛ باید منبع و مجوزشون رو ثبت کنی."
            .to_string();
    map.licence_reminder_en =
        "Imported art/audio keeps its own licence; record source and licence before shipping."
            .to_string();
    map
}

pub fn parse_tmx(xml: &str) -> Result<ParsedMap, String> {
    if xml.len() > 8 * 1024 * 1024 {
        return Err("TMX file is larger than 8 MB".to_string());
    }
    if !xml.contains("<map") {
        return Err("not a Tiled TMX map (missing <map>)".to_string());
    }
    let mut map = ParsedMap {
        format: "Tiled".to_string(),
        tile_size: 32,
        ..ParsedMap::default()
    };
    if let Some(map_tag) = xml.split("<map").nth(1).and_then(|s| s.split('>').next()) {
        if attr(map_tag, "tilewidth")
            .and_then(|v| v.parse::<u32>().ok())
            .is_some()
        {
            map.tile_size = attr(map_tag, "tilewidth")
                .and_then(|v| v.parse().ok())
                .unwrap_or(32)
                .clamp(8, 256);
        }
        if let Some(w) = attr(map_tag, "width").and_then(|v| v.parse::<u32>().ok()) {
            map.width_tiles = w.min(500);
        }
        if let Some(h) = attr(map_tag, "height").and_then(|v| v.parse::<u32>().ok()) {
            map.height_tiles = h.min(500);
        }
    }
    let mut tile_idx: u16 = 0;
    let mut rest = xml;
    while let Some(pos) = rest.find("<layer") {
        let slice = &rest[pos..];
        let Some(end) = slice.find("</layer>") else {
            break;
        };
        let block = &slice[..end + 8];
        let head = slice.split('>').next().unwrap_or("");
        let name = attr(head, "name")
            .map(decode_xml_attr)
            .unwrap_or_else(|| "Layer".to_string());
        let cols = attr(head, "width")
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(map.width_tiles.max(1))
            .min(500);
        let rows = attr(head, "height")
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(map.height_tiles.max(1))
            .min(500);
        map.width_tiles = map.width_tiles.max(cols);
        map.height_tiles = map.height_tiles.max(rows);
        if let Some(data_start) = block.find("<data") {
            let data = &block[data_start..];
            let body = data
                .split_once('>')
                .map(|(_, tail)| tail)
                .unwrap_or("")
                .split("</data>")
                .next()
                .unwrap_or("");
            if data.starts_with("<data")
                && attr(data.split('>').next().unwrap_or(""), "encoding") == Some("base64")
            {
                map.skipped.push(format!("layer '{name}': base64 data"));
            } else {
                for token in body.split(|c: char| c == ',' || c.is_whitespace()) {
                    if token.is_empty() {
                        continue;
                    }
                    let Ok(gid) = token.parse::<u32>() else {
                        continue;
                    };
                    let x = tile_idx as u32 % cols;
                    let y = tile_idx as u32 / cols;
                    tile_idx += 1;
                    if gid > 0 && x < 500 && y < 500 {
                        map.tiles.push((x, y, (gid % 32).max(1) as u16));
                    }
                }
            }
        }
        if block.contains("<data")
            && attr(
                block
                    .split("<data")
                    .nth(1)
                    .unwrap_or("")
                    .split('>')
                    .next()
                    .unwrap_or(""),
                "compression",
            )
            .is_some()
        {
            map.skipped.push(format!("layer '{name}': compressed data"));
        }
        rest = &slice[end + 8..];
    }
    if xml.contains("infinite=\"1\"") || xml.contains("infinite='1'") {
        map.skipped
            .push("infinite chunks (only finite maps supported)".to_string());
    }
    let mut obj_rest = xml;
    while let Some(pos) = obj_rest.find("<object") {
        let slice = &obj_rest[pos..];
        let tag = slice.split('>').next().unwrap_or("");
        let after = slice["<object".len()..].chars().next().unwrap_or(' ');
        if after != ' ' && after != '>' && after != '\t' && after != '\n' {
            obj_rest = &slice["<object".len()..];
            continue;
        }
        let name = attr(tag, "name")
            .or_else(|| attr(tag, "type"))
            .map(decode_xml_attr)
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| format!("Object {}", map.objects.len() + 1));
        let x = attr(tag, "x")
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(0.0);
        let y = attr(tag, "y")
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(0.0);
        let w = attr(tag, "width")
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(32.0);
        let h = attr(tag, "height")
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(32.0);
        if x.is_finite()
            && y.is_finite()
            && w.is_finite()
            && h.is_finite()
            && map.objects.len() < 1000
        {
            map.objects.push(ImportedObject {
                name,
                x,
                y,
                width: w.abs().min(2048.0),
                height: h.abs().min(2048.0),
                kind: "tiledObject".into(),
            });
        }
        obj_rest = &slice[1..];
    }
    if xml.contains("<imagelayer") {
        map.skipped
            .push("image layers (import as sprite instead)".to_string());
    }
    if xml.contains("<group") {
        map.skipped
            .push("group layers (flattened by name)".to_string());
    }
    if map.width_tiles == 0 || map.height_tiles == 0 {
        map.width_tiles = map.width_tiles.max(1);
        map.height_tiles = map.height_tiles.max(1);
    }
    Ok(finish(map))
}

pub fn parse_ldtk(json: &str) -> Result<ParsedMap, String> {
    if json.len() > 8 * 1024 * 1024 {
        return Err("LDtk file is larger than 8 MB".to_string());
    }
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("LDtk JSON is invalid: {e}"))?;
    let object = value
        .as_object()
        .ok_or_else(|| "LDtk root must be an object".to_string())?;
    let mut map = ParsedMap {
        format: "LDTK".to_string(),
        tile_size: object
            .get("defs")
            .and_then(|d| d.get("tileSize"))
            .and_then(|v| v.as_u64())
            .unwrap_or(32)
            .clamp(8, 256) as u32,
        ..ParsedMap::default()
    };
    let levels = object
        .get("levels")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "LDtk file has no levels".to_string())?;
    let level = levels
        .first()
        .and_then(|v| v.as_object())
        .ok_or_else(|| "LDtk level is malformed".to_string())?;
    let ts = map.tile_size.max(1) as f64;
    map.width_tiles = ((level
        .get("pxWid")
        .and_then(|v| v.as_f64())
        .unwrap_or(ts * 30.0))
        / ts)
        .ceil()
        .clamp(1.0, 500.0) as u32;
    map.height_tiles = ((level
        .get("pxHei")
        .and_then(|v| v.as_f64())
        .unwrap_or(ts * 17.0))
        / ts)
        .ceil()
        .clamp(1.0, 500.0) as u32;
    if levels.len() > 1 {
        map.skipped.push(format!(
            "{} extra levels (first level imported)",
            levels.len() - 1
        ));
    }
    let layers = level
        .get("layerInstances")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    for layer in layers {
        let Some(layer) = layer.as_object() else {
            continue;
        };
        let kind = layer.get("__type").and_then(|v| v.as_str()).unwrap_or("");
        let offset_x = layer
            .get("__pxTotalOffsetX")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);
        let offset_y = layer
            .get("__pxTotalOffsetY")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);
        if kind == "IntGrid" || kind == "Tiles" {
            let grid = layer
                .get("intGridCsv")
                .or_else(|| layer.get("__intGrid"))
                .or_else(|| layer.get("__grid"))
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();
            let w = layer
                .get("__cWid")
                .and_then(|v| v.as_u64())
                .unwrap_or(map.width_tiles as u64)
                .max(1) as u32;
            for (idx, value) in grid.iter().enumerate() {
                let v = value.as_i64().unwrap_or(0);
                if v > 0 {
                    let x = idx as u32 % w;
                    let y = idx as u32 / w;
                    if x < 500 && y < 500 {
                        map.tiles.push((x, y, (v % 32).max(1) as u16));
                    }
                }
            }
            if let Some(gtiles) = layer.get("gridTiles").and_then(|v| v.as_array()) {
                for tile in gtiles {
                    let cx = tile.get("cx").and_then(|v| v.as_f64()).unwrap_or(-1.0);
                    let cy = tile.get("cy").and_then(|v| v.as_f64()).unwrap_or(-1.0);
                    if cx >= 0.0 && cy >= 0.0 {
                        map.tiles.push((
                            (cx / ts).floor() as u32 % 500,
                            (cy / ts).floor() as u32 % 500,
                            1,
                        ));
                    }
                }
            }
        } else if kind == "Entities" {
            if let Some(entities) = layer.get("entityInstances").and_then(|v| v.as_array()) {
                for entity in entities.iter().take(1000) {
                    let name = entity
                        .get("__identifier")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Entity");
                    let px = entity
                        .get("px")
                        .and_then(|v| v.as_array())
                        .and_then(|a| a.first())
                        .and_then(|v| v.as_f64())
                        .unwrap_or(0.0);
                    let py = entity
                        .get("px")
                        .and_then(|v| v.as_array())
                        .and_then(|a| a.get(1))
                        .and_then(|v| v.as_f64())
                        .unwrap_or(0.0);
                    let w = entity.get("width").and_then(|v| v.as_f64()).unwrap_or(ts);
                    let h = entity.get("height").and_then(|v| v.as_f64()).unwrap_or(ts);
                    map.objects.push(ImportedObject {
                        name: name.to_string(),
                        x: (px + offset_x) as f32,
                        y: (py + offset_y) as f32,
                        width: w.clamp(1.0, 2048.0) as f32,
                        height: h.clamp(1.0, 2048.0) as f32,
                        kind: "ldtkEntity".into(),
                    });
                }
            }
        } else if !kind.is_empty() {
            map.skipped.push(format!("LDtk layer type '{kind}'"));
        }
    }
    Ok(finish(map))
}

pub fn parse_godot_tscn(text: &str) -> Result<ParsedMap, String> {
    if text.len() > 8 * 1024 * 1024 {
        return Err("Godot scene is larger than 8 MB".to_string());
    }
    if !text.contains("[gd_scene") && !text.contains("[node") {
        return Err("not a Godot .tscn scene".to_string());
    }
    let mut map = ParsedMap {
        format: "Godot".to_string(),
        tile_size: 32,
        ..ParsedMap::default()
    };
    if text.contains("[gd_scene") {
        map.skipped
            .push("Godot script/resource references (data-only nodes imported)".to_string());
    }
    let supported = ["Node2D", "Sprite2D", "TileMap"];
    fn flush(
        map: &mut ParsedMap,
        current: &mut Option<(String, String, f32, f32)>,
        supported: &[&str],
    ) {
        if let Some((name, kind, x, y)) = current.take() {
            if !supported.contains(&kind.as_str()) {
                map.skipped.push(format!("node type '{kind}' ({name})"));
            } else if map.objects.len() < 1000 {
                map.objects.push(ImportedObject {
                    name,
                    x,
                    y,
                    width: 32.0,
                    height: 32.0,
                    kind,
                });
            }
        }
    }
    let mut current: Option<(String, String, f32, f32)> = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("[node") {
            flush(&mut map, &mut current, &supported);
            let name = attr(trimmed, "name")
                .map(decode_xml_attr)
                .unwrap_or_else(|| "Node".to_string());
            let kind = attr(trimmed, "type").unwrap_or("Node").to_string();
            current = Some((name, kind, 0.0, 0.0));
        } else if trimmed.starts_with("position") {
            if let Some((_, _, x, y)) = current.as_mut() {
                let nums: Vec<f32> = trimmed
                    .split("Vector2(")
                    .nth(1)
                    .and_then(|s| s.split(')').next())
                    .map(|inner| {
                        inner
                            .split(',')
                            .filter_map(|n| n.trim().parse::<f32>().ok())
                            .collect()
                    })
                    .unwrap_or_default();
                if nums.len() >= 2 {
                    *x = nums[0];
                    *y = nums[1];
                }
            }
        } else if trimmed.starts_with("texture") {
            map.skipped
                .push("Sprite2D texture binding (assign asset after import)".to_string());
        }
    }
    flush(&mut map, &mut current, &supported);
    if map.width_tiles == 0 {
        map.width_tiles = 30;
        map.height_tiles = 17;
    }
    Ok(finish(map))
}

pub fn parse_map(format: &str, content: &str) -> Result<ParsedMap, String> {
    match format.trim().to_ascii_lowercase().as_str() {
        "tmx" | "tiled" => parse_tmx(content),
        "ldtk" => parse_ldtk(content),
        "tscn" | "godot" => parse_godot_tscn(content),
        other => Err(format!(
            "unsupported import format '{other}' (use tmx, ldtk or tscn)"
        )),
    }
}
