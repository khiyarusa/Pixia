//! Golden slicing fixtures (grid/auto/JSON), trim offsets, dedupe hashes,
//! oversized offer, GIF timing online and 200-file batch import.
use pixia_assets::{
    decode_image, encode_png, import_batch, import_image, parse_spritesheet_json, AssetError,
    SliceMode, SliceOptions,
};

fn sheet_png(width: u32, height: u32, cells: &[(u32, u32, u32, u32, [u8; 4])]) -> Vec<u8> {
    let mut rgba = vec![0_u8; (width * height * 4) as usize];
    for (x, y, w, h, color) in cells {
        for yy in *y..(y + h) {
            for xx in *x..(x + w) {
                let i = ((yy * width + xx) * 4) as usize;
                rgba[i..i + 4].copy_from_slice(color);
            }
        }
    }
    encode_png(&rgba, width, height).unwrap()
}

#[test]
fn golden_grid_slice_is_pixel_exact_with_trim_offsets() {
    // 2x2 grid of 16x16 cells; each has a 4x4 colored square with padding.
    let mut cells = Vec::new();
    let colors: [[u8; 4]; 4] = [
        [255, 0, 0, 255],
        [0, 255, 0, 255],
        [0, 0, 255, 255],
        [255, 255, 0, 255],
    ];
    for (index, color) in colors.iter().enumerate() {
        let ox = (index % 2) as u32 * 16;
        let oy = (index / 2) as u32 * 16;
        cells.push((ox + 4, oy + 6, 4, 4, *color));
    }
    let png = sheet_png(32, 32, &cells);
    let options = SliceOptions {
        mode: SliceMode::Grid,
        rows: 2,
        cols: 2,
        trim: true,
        ..Default::default()
    };
    let processed = import_image(&png, "tiles.png", &options, None).unwrap();
    assert_eq!(processed.frames.len(), 4);
    assert_eq!(processed.width, 32);
    assert!(!processed.resized);
    for (index, frame) in processed.frames.iter().enumerate() {
        assert_eq!((frame.width, frame.height), (4, 4));
        assert_eq!((frame.offset_x, frame.offset_y), (4, 6));
        assert_eq!((frame.source_width, frame.source_height), (16, 16));
        let decoded = decode_image(&processed.frame_pngs[index]).unwrap();
        assert_eq!((decoded.width, decoded.height), (4, 4));
        assert_eq!(&decoded.frames[0].rgba[0..4], &colors[index]);
    }
}

#[test]
fn golden_auto_slice_detects_alpha_gaps_and_skips_empty_cells() {
    // 2 rows x 3 columns with transparent gaps; middle cell in row 2 empty.
    let cells = vec![
        (1, 1, 4, 4, [255, 0, 0, 255]),
        (8, 1, 5, 4, [0, 255, 0, 255]),
        (15, 1, 3, 4, [0, 0, 255, 255]),
        (1, 8, 4, 5, [255, 255, 0, 255]),
        (15, 8, 3, 5, [255, 0, 255, 255]),
    ];
    let png = sheet_png(20, 16, &cells);
    let options = SliceOptions {
        mode: SliceMode::Auto,
        trim: false,
        ..Default::default()
    };
    let processed = import_image(&png, "atlas.png", &options, None).unwrap();
    assert_eq!(processed.frames.len(), 5);
    let got: Vec<(u32, u32, u32, u32)> = processed
        .frames
        .iter()
        .map(|f| (f.x, f.y, f.width, f.height))
        .collect();
    assert_eq!(
        got,
        vec![
            (1, 1, 4, 4),
            (8, 1, 5, 4),
            (15, 1, 3, 4),
            (1, 8, 4, 5),
            (15, 8, 3, 5),
        ]
    );
}

#[test]
fn golden_aseprite_json_tags_and_texturepacker_json_parse_pixel_exact() {
    let json = r#"{
      "frames": [
        {"filename": "hero_run_0.png", "frame": {"x":0,"y":0,"w":8,"h":8}, "duration": 120, "spriteSourceSize": {"x":2,"y":1,"w":4,"h":5}, "sourceSize": {"w":8,"h":8}},
        {"filename": "hero_run_1.png", "frame": {"x":8,"y":0,"w":8,"h":8}, "duration": 120}
      ],
      "meta": {"frameTags": [{"name": "run", "from": 0, "to": 1}]}
    }"#;
    let (frames, tags) = parse_spritesheet_json(json, 16, 8).unwrap();
    assert_eq!(frames.len(), 2);
    assert_eq!(frames[0].duration_ms, 120);
    assert_eq!((frames[0].offset_x, frames[0].offset_y), (2, 1));
    assert_eq!(tags[0].name, "run");
    assert_eq!(tags[0].frames, vec![0, 1]);

    let tp = r#"{
      "frames": {
        "slime_idle_0": {"frame": {"x":0,"y":0,"w":4,"h":4}},
        "slime_idle_1": {"frame": {"x":4,"y":0,"w":4,"h":4}},
        "coin_0": {"frame": {"x":8,"y":0,"w":4,"h":4}}
      },
      "animations": {"slime_idle": ["slime_idle_0", "slime_idle_1"]}
    }"#;
    let (frames, tags) = parse_spritesheet_json(tp, 12, 4).unwrap();
    assert_eq!(frames.len(), 3);
    assert_eq!(tags.len(), 1);
    assert_eq!(tags[0].name, "slime_idle");
    assert_eq!(
        tags[0].frames,
        vec![1, 2],
        "frames are stored sorted by name"
    );

    let bad = r#"{"frames": [{"filename": "x", "frame": {"x": 30, "y": 0, "w": 4, "h": 4}}]}"#;
    assert!(matches!(
        parse_spritesheet_json(bad, 16, 16),
        Err(AssetError::InvalidJson(_))
    ));
}

#[test]
fn oversized_requires_explicit_resize_offer_and_never_downscales_silently() {
    // 5000 px wide would be a big fixture; use tiny max_dim override instead.
    let png = sheet_png(8, 8, &[(0, 0, 8, 8, [10, 20, 30, 255])]);
    let options = SliceOptions {
        max_dim: 64,
        ..Default::default()
    };
    assert!(import_image(&png, "big.png", &options, None).is_ok());
    // Forge a header-only oversized source? Use real 64+ image at 65x8.
    let big = sheet_png(65, 8, &[(0, 0, 65, 8, [1, 2, 3, 255])]);
    let options = SliceOptions {
        max_dim: 64,
        resize_to: None,
        ..Default::default()
    };
    assert!(matches!(
        import_image(&big, "big.png", &options, None),
        Err(AssetError::Oversized { width: 65, .. })
    ));
    let offer = SliceOptions {
        max_dim: 64,
        resize_to: Some(32),
        ..Default::default()
    };
    let processed = import_image(&big, "big.png", &offer, None).unwrap();
    assert!(processed.resized);
    assert_eq!((processed.width, processed.height), (32, 4));
    assert!(processed.warnings.iter().any(|w| w.contains("resized")));
}

#[test]
fn gif_frames_preserve_timing_and_batch_import_200_files_is_complete() {
    // Tiny 2-frame GIF built with image's GIF encoder.
    let mut gif: Vec<u8> = Vec::new();
    {
        let mut encoder = image::codecs::gif::GifEncoder::new(&mut gif);
        let mut frame1 = image::RgbaImage::from_pixel(4, 4, image::Rgba([255, 0, 0, 255]));
        let mut frame2 = image::RgbaImage::from_pixel(4, 4, image::Rgba([0, 0, 255, 255]));
        frame1.put_pixel(0, 0, image::Rgba([0, 0, 0, 0]));
        frame2.put_pixel(0, 0, image::Rgba([0, 0, 0, 0]));
        encoder
            .set_repeat(image::codecs::gif::Repeat::Infinite)
            .unwrap();
        encoder
            .encode_frame(image::Frame::from_parts(
                frame1,
                0,
                0,
                image::Delay::from_numer_denom_ms(80, 1),
            ))
            .unwrap();
        encoder
            .encode_frame(image::Frame::from_parts(
                frame2,
                0,
                0,
                image::Delay::from_numer_denom_ms(160, 1),
            ))
            .unwrap();
    }
    let options = SliceOptions::default();
    let processed = import_image(&gif, "walk.gif", &options, None).unwrap();
    assert_eq!(processed.frames.len(), 2);
    assert_eq!(processed.frames[0].duration_ms, 80);
    assert_eq!(processed.frames[1].duration_ms, 160);
    assert_eq!(processed.animations[0].name, "walk");

    let png = sheet_png(4, 4, &[(0, 0, 4, 4, [9, 8, 7, 255])]);
    let items: Vec<(String, Vec<u8>)> = (0..200)
        .map(|index| (format!("file_{index}.png"), png.clone()))
        .collect();
    let results = import_batch(&items, &SliceOptions::default());
    assert_eq!(results.len(), 200);
    assert!(results.iter().all(|result| result.is_ok()));
    assert!(results[199].as_ref().unwrap().frames[0].name == "file_199");
}

#[test]
fn png_roundtrip_is_pixel_exact() {
    let mut rgba = Vec::new();
    for y in 0..7_u8 {
        for x in 0..5_u8 {
            rgba.extend_from_slice(&[
                x * 40,
                y * 30,
                (x + y) * 20,
                if (x + y) % 3 == 0 { 0 } else { 255 },
            ]);
        }
    }
    let png = encode_png(&rgba, 5, 7).unwrap();
    let decoded = decode_image(&png).unwrap();
    assert_eq!((decoded.width, decoded.height), (5, 7));
    assert_eq!(decoded.frames[0].rgba, rgba);
}
