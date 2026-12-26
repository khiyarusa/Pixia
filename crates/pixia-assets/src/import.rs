//! Rust image import pipeline (docs/06, stage 11): decode PNG/JPG/WebP/GIF,
//! trim transparent borders with recorded offsets, slice grids / alpha-gap
//! auto-detect, parse Aseprite + TexturePacker JSON tags, and encode frames
//! as deterministic RGBA PNGs. Shipped path is pure Rust (rayon batch on
//! native; sequential on wasm).

use image::AnimationDecoder;
use serde_json::Value;
use std::io::Cursor;

pub const MAX_IMAGE_DIM: u32 = 8192;
pub const MAX_IMAGE_PIXELS: u64 = 32 * 1024 * 1024;
pub const MAX_FRAMES: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SliceMode {
    None,
    Grid,
    Auto,
}

#[derive(Debug, Clone)]
pub struct SliceOptions {
    pub mode: SliceMode,
    pub rows: u32,
    pub cols: u32,
    pub trim: bool,
    pub max_dim: u32,
    pub resize_to: Option<u32>,
}

impl Default for SliceOptions {
    fn default() -> Self {
        Self {
            mode: SliceMode::None,
            rows: 1,
            cols: 1,
            trim: false,
            max_dim: 4096,
            resize_to: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetError {
    Oversized { width: u32, height: u32 },
    Unsupported(String),
    Decode(String),
    InvalidGrid(String),
    InvalidJson(String),
    TooManyFrames(usize),
    Encode(String),
}

impl std::fmt::Display for AssetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AssetError::Oversized { width, height } => write!(
                f,
                "image is {width}x{height} px, larger than the {} px limit — resize it to import",
                MAX_IMAGE_DIM.min(4096)
            ),
            AssetError::Unsupported(what) => write!(f, "unsupported image format: {what}"),
            AssetError::Decode(what) => write!(f, "image could not be decoded: {what}"),
            AssetError::InvalidGrid(what) => write!(f, "invalid slice grid: {what}"),
            AssetError::InvalidJson(what) => write!(f, "spritesheet JSON is not valid: {what}"),
            AssetError::TooManyFrames(count) => {
                write!(f, "too many frames ({count} > {MAX_FRAMES})")
            }
            AssetError::Encode(what) => write!(f, "frame PNG could not be encoded: {what}"),
        }
    }
}

impl std::error::Error for AssetError {}

#[derive(Debug, Clone)]
pub struct SourceFrame {
    pub rgba: Vec<u8>,
    pub duration_ms: u32,
}

#[derive(Debug, Clone)]
pub struct DecodedSource {
    pub width: u32,
    pub height: u32,
    pub frames: Vec<SourceFrame>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameRect {
    pub name: String,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    /// Offset of the trimmed pixels inside the original frame cell.
    pub offset_x: u32,
    pub offset_y: u32,
    /// Original (untrimmed) cell size.
    pub source_width: u32,
    pub source_height: u32,
    pub duration_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationTag {
    pub name: String,
    /// Indices into `frames` in playback order.
    pub frames: Vec<u32>,
}

#[derive(Debug, Clone)]
pub struct ProcessedImage {
    pub width: u32,
    pub height: u32,
    pub resized: bool,
    pub frames: Vec<FrameRect>,
    pub frame_pngs: Vec<Vec<u8>>,
    pub animations: Vec<AnimationTag>,
    pub warnings: Vec<String>,
}

fn check_dims(width: u32, height: u32) -> Result<(), AssetError> {
    if width == 0 || height == 0 {
        return Err(AssetError::Decode("image has zero size".to_string()));
    }
    if width > MAX_IMAGE_DIM || height > MAX_IMAGE_DIM {
        return Err(AssetError::Oversized { width, height });
    }
    if u64::from(width) * u64::from(height) > MAX_IMAGE_PIXELS {
        return Err(AssetError::Decode("image has too many pixels".to_string()));
    }
    Ok(())
}

/// Decodes PNG/JPG/WebP/GIF into RGBA frames with timing. GIF animations keep
/// every frame and its delay in ms; other formats yield one frame.
pub fn decode_image(bytes: &[u8]) -> Result<DecodedSource, AssetError> {
    if bytes.is_empty() {
        return Err(AssetError::Decode("empty file".to_string()));
    }
    let format = image::guess_format(bytes)
        .map_err(|_| AssetError::Unsupported("unknown format".to_string()))?;
    if format == image::ImageFormat::Gif {
        let reader = image::ImageReader::with_format(Cursor::new(bytes), format);
        let decoder = image::codecs::gif::GifDecoder::new(reader.into_inner())
            .map_err(|e| AssetError::Decode(e.to_string()))?;
        let mut frames = Vec::new();
        let mut dimensions = (0_u32, 0_u32);
        for frame in decoder.into_frames() {
            let frame = frame.map_err(|e| AssetError::Decode(e.to_string()))?;
            let delay = frame.delay();
            let (num, den) = delay.numer_denom_ms();
            let ms = num.checked_div(den).unwrap_or(100);
            let buffer = frame.into_buffer();
            let (w, h) = (buffer.width(), buffer.height());
            if dimensions.0 == 0 {
                check_dims(w, h)?;
                dimensions = (w, h);
            } else if (w, h) != dimensions {
                return Err(AssetError::Decode(
                    "GIF frames have different sizes".to_string(),
                ));
            }
            if frames.len() >= MAX_FRAMES {
                return Err(AssetError::TooManyFrames(frames.len() + 1));
            }
            frames.push(SourceFrame {
                rgba: buffer.into_raw(),
                duration_ms: ms.max(20),
            });
        }
        if frames.is_empty() {
            return Err(AssetError::Decode("GIF has no frames".to_string()));
        }
        return Ok(DecodedSource {
            width: dimensions.0,
            height: dimensions.1,
            frames,
        });
    }
    let reader = image::ImageReader::with_format(Cursor::new(bytes), format);
    let decoded = reader
        .decode()
        .map_err(|e| AssetError::Decode(e.to_string()))?;
    let rgba = decoded.to_rgba8();
    let (width, height) = (rgba.width(), rgba.height());
    check_dims(width, height)?;
    Ok(DecodedSource {
        width,
        height,
        frames: vec![SourceFrame {
            rgba: rgba.into_raw(),
            duration_ms: 100,
        }],
    })
}

fn resize_nearest(rgba: &[u8], sw: u32, sh: u32, tw: u32, th: u32) -> Vec<u8> {
    let mut out = vec![0_u8; (tw * th * 4) as usize];
    for y in 0..th {
        let sy = ((u64::from(y) * u64::from(sh)) / u64::from(th)).min(u64::from(sh - 1)) as u32;
        for x in 0..tw {
            let sx = ((u64::from(x) * u64::from(sw)) / u64::from(tw)).min(u64::from(sw - 1)) as u32;
            let si = ((sy * sw + sx) as usize) * 4;
            let di = ((y * tw + x) as usize) * 4;
            out[di..di + 4].copy_from_slice(&rgba[si..si + 4]);
        }
    }
    out
}

fn trim_bounds(rgba: &[u8], width: u32, height: u32, ox: u32, oy: u32) -> (u32, u32, u32, u32) {
    let mut min_x = width;
    let mut min_y = height;
    let mut max_x = 0_u32;
    let mut max_y = 0_u32;
    let mut found = false;
    for y in 0..height {
        for x in 0..width {
            let alpha = rgba[((y * width + x) * 4 + 3) as usize];
            if alpha > 0 {
                found = true;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    if !found {
        return (ox, oy, 1.max(width), 1.max(height));
    }
    (ox + min_x, oy + min_y, max_x - min_x + 1, max_y - min_y + 1)
}

fn crop_rgba(rgba: &[u8], width: u32, x: u32, y: u32, w: u32, h: u32) -> Vec<u8> {
    let mut out = vec![0_u8; (w * h * 4) as usize];
    for row in 0..h {
        let src = (((y + row) * width + x) * 4) as usize;
        let dst = (row * w * 4) as usize;
        out[dst..dst + (w * 4) as usize].copy_from_slice(&rgba[src..src + (w * 4) as usize]);
    }
    out
}

pub fn encode_png(rgba: &[u8], width: u32, height: u32) -> Result<Vec<u8>, AssetError> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        let mut writer = encoder
            .write_header()
            .map_err(|e| AssetError::Encode(e.to_string()))?;
        writer
            .write_image_data(rgba)
            .map_err(|e| AssetError::Encode(e.to_string()))?;
    }
    Ok(out)
}

/// Auto-detect sprite cells by fully transparent gap rows/columns.
fn detect_alpha_gaps(rgba: &[u8], width: u32, height: u32) -> Vec<(u32, u32, u32, u32)> {
    let col_used: Vec<bool> = (0..width)
        .map(|x| (0..height).any(|y| rgba[((y * width + x) * 4 + 3) as usize] > 0))
        .collect();
    let row_used: Vec<bool> = (0..height)
        .map(|y| (0..width).any(|x| rgba[((y * width + x) * 4 + 3) as usize] > 0))
        .collect();
    fn spans(used: &[bool]) -> Vec<(u32, u32)> {
        let mut out = Vec::new();
        let mut start: Option<u32> = None;
        for (i, &flag) in used.iter().enumerate() {
            if flag && start.is_none() {
                start = Some(i as u32);
            }
            if (!flag || i + 1 == used.len()) && start.is_some() {
                let end = if flag { (i + 1) as u32 } else { i as u32 };
                let begin = start.take().unwrap();
                out.push((begin, end - begin));
            }
        }
        out
    }
    let cols = spans(&col_used);
    let rows = spans(&row_used);
    let mut rects = Vec::new();
    for &(ry, rh) in &rows {
        for &(cx, cw) in &cols {
            let any = (ry..ry + rh)
                .any(|y| (cx..cx + cw).any(|x| rgba[((y * width + x) * 4 + 3) as usize] > 0));
            if any {
                rects.push((cx, ry, cw, rh));
            }
        }
    }
    rects
}

/// Parses Aseprite (`frames` array/object + `meta.frameTags`) and
/// TexturePacker (`frames` + `animations`) JSON into frame rects + tags.
pub fn parse_spritesheet_json(
    json: &str,
    sheet_width: u32,
    sheet_height: u32,
) -> Result<(Vec<FrameRect>, Vec<AnimationTag>), AssetError> {
    let value: Value =
        serde_json::from_str(json).map_err(|e| AssetError::InvalidJson(e.to_string()))?;
    let object = value
        .as_object()
        .ok_or_else(|| AssetError::InvalidJson("root must be an object".to_string()))?;
    let frames_value = object
        .get("frames")
        .ok_or_else(|| AssetError::InvalidJson("missing frames".to_string()))?;
    let mut entries: Vec<(String, Value)> = Vec::new();
    match frames_value {
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                let name = item
                    .get("filename")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| format!("frame_{index}"));
                entries.push((name, item.clone()));
            }
        }
        Value::Object(map) => {
            for (name, item) in map {
                entries.push((name.clone(), item.clone()));
            }
        }
        _ => {
            return Err(AssetError::InvalidJson(
                "frames must be an array or object".to_string(),
            ))
        }
    }
    if entries.is_empty() {
        return Err(AssetError::InvalidJson("no frames found".to_string()));
    }
    if entries.len() > MAX_FRAMES {
        return Err(AssetError::TooManyFrames(entries.len()));
    }
    let mut frames = Vec::new();
    let mut name_to_index = std::collections::BTreeMap::new();
    for (name, entry) in &entries {
        let frame = entry
            .get("frame")
            .or_else(|| entry.get("bounds"))
            .ok_or_else(|| AssetError::InvalidJson(format!("frame {name} has no frame rect")))?;
        let x = frame.get("x").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let y = frame.get("y").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let w = frame.get("w").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let h = frame.get("h").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        if w == 0 || h == 0 {
            return Err(AssetError::InvalidJson(format!(
                "frame {name} has zero size"
            )));
        }
        if x.saturating_add(w) > sheet_width || y.saturating_add(h) > sheet_height {
            return Err(AssetError::InvalidJson(format!(
                "frame {name} lies outside the {sheet_width}x{sheet_height} sheet"
            )));
        }
        let duration = entry
            .get("duration")
            .and_then(|v| v.as_u64())
            .unwrap_or(100) as u32;
        // Trim offset inside the source cell (Aseprite) or texture frame.
        let offset = entry
            .get("spriteSourceSize")
            .or_else(|| entry.get("spriteSourceSize"));
        let source = entry.get("sourceSize");
        let offset_x = offset
            .and_then(|v| v.get("x"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;
        let offset_y = offset
            .and_then(|v| v.get("y"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;
        let source_width = source
            .and_then(|v| v.get("w"))
            .and_then(|v| v.as_u64())
            .unwrap_or(u64::from(w)) as u32;
        let source_height = source
            .and_then(|v| v.get("h"))
            .and_then(|v| v.as_u64())
            .unwrap_or(u64::from(h)) as u32;
        let index = frames.len() as u32;
        name_to_index.insert(name.clone(), index);
        frames.push(FrameRect {
            name: name.clone(),
            x,
            y,
            width: w,
            height: h,
            offset_x,
            offset_y,
            source_width,
            source_height,
            duration_ms: duration,
        });
    }
    let mut animations = Vec::new();
    if let Some(tags) = object
        .get("meta")
        .and_then(|meta| meta.get("frameTags"))
        .and_then(|tags| tags.as_array())
    {
        for tag in tags {
            let name = tag
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("animation")
                .to_string();
            let from = tag.get("from").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
            let to = tag
                .get("to")
                .and_then(|v| v.as_u64())
                .unwrap_or(u64::from(from)) as u32;
            let list: Vec<u32> = if from <= to {
                (from..=to)
                    .filter(|i| (*i as usize) < frames.len())
                    .collect()
            } else {
                Vec::new()
            };
            if !list.is_empty() {
                animations.push(AnimationTag { name, frames: list });
            }
        }
    }
    if let Some(map) = object.get("animations").and_then(|v| v.as_object()) {
        for (name, list) in map {
            let mut indices = Vec::new();
            if let Some(items) = list.as_array() {
                for item in items {
                    if let Some(index) = item
                        .as_str()
                        .and_then(|frame_name| name_to_index.get(frame_name).copied())
                    {
                        indices.push(index);
                    }
                }
            }
            if !indices.is_empty() {
                animations.push(AnimationTag {
                    name: name.clone(),
                    frames: indices,
                });
            }
        }
    }
    if animations.is_empty() {
        // Derive animation groups from filename prefixes (hero_run_0, hero_run_1).
        let mut groups: std::collections::BTreeMap<String, Vec<u32>> =
            std::collections::BTreeMap::new();
        for (index, frame) in frames.iter().enumerate() {
            let stem = frame
                .name
                .rsplit('/')
                .next()
                .unwrap_or(&frame.name)
                .rsplit('.')
                .next_back()
                .unwrap_or(&frame.name);
            let trimmed = stem.trim_end_matches(|c: char| c.is_ascii_digit());
            let group = trimmed.trim_end_matches(['_', '-', ' ']).to_string();
            if !group.is_empty() && group != stem {
                groups.entry(group).or_default().push(index as u32);
            }
        }
        for (name, list) in groups {
            if list.len() > 1 {
                animations.push(AnimationTag { name, frames: list });
            }
        }
    }
    Ok((frames, animations))
}

fn push_frame(
    processed: &mut ProcessedImage,
    rgba: &[u8],
    src_w: u32,
    _src_h: u32,
    rect: FrameRect,
    trim: bool,
) -> Result<(), AssetError> {
    let (x, y, w, h, ox, oy, sw, sh) = if trim {
        let (tx, ty, tw, th) = trim_bounds(
            &crop_rgba(rgba, src_w, rect.x, rect.y, rect.width, rect.height),
            rect.width,
            rect.height,
            0,
            0,
        );
        (
            rect.x + tx,
            rect.y + ty,
            tw,
            th,
            rect.offset_x + tx,
            rect.offset_y + ty,
            rect.source_width,
            rect.source_height,
        )
    } else {
        (
            rect.x,
            rect.y,
            rect.width,
            rect.height,
            rect.offset_x,
            rect.offset_y,
            rect.source_width,
            rect.source_height,
        )
    };
    let cropped = crop_rgba(rgba, src_w, x, y, w, h);
    let png = encode_png(&cropped, w, h)?;
    processed.frames.push(FrameRect {
        name: rect.name,
        x,
        y,
        width: w,
        height: h,
        offset_x: ox,
        offset_y: oy,
        source_width: sw,
        source_height: sh,
        duration_ms: rect.duration_ms,
    });
    processed.frame_pngs.push(png);
    Ok(())
}

/// Runs the full import pipeline for one image file.
pub fn import_image(
    bytes: &[u8],
    file_name: &str,
    options: &SliceOptions,
    sheet_json: Option<&str>,
) -> Result<ProcessedImage, AssetError> {
    let mut source = decode_image(bytes)?;
    let max_dim = options.max_dim.clamp(64, MAX_IMAGE_DIM);
    let oversized = source.width > max_dim || source.height > max_dim;
    let mut warnings = Vec::new();
    let mut resized = false;
    if oversized {
        if let Some(limit) = options.resize_to {
            let limit = limit.clamp(16, max_dim);
            let scale = (f64::from(limit) / f64::from(source.width))
                .min(f64::from(limit) / f64::from(source.height))
                .min(1.0);
            let tw = ((f64::from(source.width) * scale).round() as u32).max(1);
            let th = ((f64::from(source.height) * scale).round() as u32).max(1);
            for frame in &mut source.frames {
                frame.rgba = resize_nearest(&frame.rgba, source.width, source.height, tw, th);
            }
            warnings.push(format!(
                "resized {}x{} → {}x{} (nearest neighbour)",
                source.width, source.height, tw, th
            ));
            source.width = tw;
            source.height = th;
            resized = true;
        } else {
            return Err(AssetError::Oversized {
                width: source.width,
                height: source.height,
            });
        }
    }
    let base_name = file_name
        .rsplit('/')
        .next()
        .unwrap_or(file_name)
        .rsplit_once('.')
        .map(|(stem, _)| stem)
        .unwrap_or(file_name)
        .to_string();
    let mut processed = ProcessedImage {
        width: source.width,
        height: source.height,
        resized,
        frames: Vec::new(),
        frame_pngs: Vec::new(),
        animations: Vec::new(),
        warnings: std::mem::take(&mut warnings),
    };
    if let Some(json) = sheet_json {
        let first = &source.frames[0];
        let (rects, animations) = parse_spritesheet_json(json, source.width, source.height)?;
        if rects.len() > MAX_FRAMES {
            return Err(AssetError::TooManyFrames(rects.len()));
        }
        for rect in rects {
            push_frame(
                &mut processed,
                &first.rgba,
                source.width,
                source.height,
                rect,
                options.trim,
            )?;
        }
        processed.animations = animations;
        return Ok(processed);
    }
    if source.frames.len() > 1 {
        // Animated GIF: each frame becomes a slice with its own delay.
        if source.frames.len() > MAX_FRAMES {
            return Err(AssetError::TooManyFrames(source.frames.len()));
        }
        for (index, frame) in source.frames.iter().enumerate() {
            let rect = FrameRect {
                name: format!("{base_name}_{index}"),
                x: 0,
                y: 0,
                width: source.width,
                height: source.height,
                offset_x: 0,
                offset_y: 0,
                source_width: source.width,
                source_height: source.height,
                duration_ms: frame.duration_ms,
            };
            push_frame(
                &mut processed,
                &frame.rgba,
                source.width,
                source.height,
                rect,
                options.trim,
            )?;
        }
        processed.animations.push(AnimationTag {
            name: base_name,
            frames: (0..source.frames.len() as u32).collect(),
        });
        return Ok(processed);
    }
    let rgba = source.frames[0].rgba.clone();
    let rects: Vec<FrameRect> = match options.mode {
        SliceMode::None => vec![FrameRect {
            name: base_name.clone(),
            x: 0,
            y: 0,
            width: source.width,
            height: source.height,
            offset_x: 0,
            offset_y: 0,
            source_width: source.width,
            source_height: source.height,
            duration_ms: 100,
        }],
        SliceMode::Grid => {
            let rows = options.rows.max(1);
            let cols = options.cols.max(1);
            if rows > 64 || cols > 64 {
                return Err(AssetError::InvalidGrid(
                    "grid is capped at 64x64".to_string(),
                ));
            }
            let cell_w = source.width / cols;
            let cell_h = source.height / rows;
            if cell_w == 0 || cell_h == 0 {
                return Err(AssetError::InvalidGrid(
                    "grid cells would be empty".to_string(),
                ));
            }
            if (rows * cols) as usize > MAX_FRAMES {
                return Err(AssetError::TooManyFrames((rows * cols) as usize));
            }
            let mut list = Vec::new();
            for row in 0..rows {
                for col in 0..cols {
                    list.push(FrameRect {
                        name: format!("{base_name}_{}", list.len()),
                        x: col * cell_w,
                        y: row * cell_h,
                        width: cell_w,
                        height: cell_h,
                        offset_x: 0,
                        offset_y: 0,
                        source_width: cell_w,
                        source_height: cell_h,
                        duration_ms: 100,
                    });
                }
            }
            list
        }
        SliceMode::Auto => {
            let rects = detect_alpha_gaps(&rgba, source.width, source.height);
            if rects.is_empty() {
                processed
                    .warnings
                    .push("no opaque pixels found; kept the full image".to_string());
                vec![FrameRect {
                    name: base_name.clone(),
                    x: 0,
                    y: 0,
                    width: source.width,
                    height: source.height,
                    offset_x: 0,
                    offset_y: 0,
                    source_width: source.width,
                    source_height: source.height,
                    duration_ms: 100,
                }]
            } else {
                if rects.len() > MAX_FRAMES {
                    return Err(AssetError::TooManyFrames(rects.len()));
                }
                rects
                    .into_iter()
                    .enumerate()
                    .map(|(index, (x, y, w, h))| FrameRect {
                        name: format!("{base_name}_{index}"),
                        x,
                        y,
                        width: w,
                        height: h,
                        offset_x: 0,
                        offset_y: 0,
                        source_width: w,
                        source_height: h,
                        duration_ms: 100,
                    })
                    .collect()
            }
        }
    };
    for rect in rects {
        push_frame(
            &mut processed,
            &rgba,
            source.width,
            source.height,
            rect,
            options.trim,
        )?;
    }
    Ok(processed)
}

/// Batch import used by the 200-file contract test: native builds fan out
/// over rayon; wasm stays sequential. Order is preserved, failures are
/// reported per item, never silently dropped.
pub fn import_batch<S: AsRef<[u8]> + Sync>(
    items: &[(String, S)],
    options: &SliceOptions,
) -> Vec<Result<ProcessedImage, AssetError>> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use rayon::prelude::*;
        items
            .par_iter()
            .map(|(name, bytes)| import_image(bytes.as_ref(), name, options, None))
            .collect()
    }
    #[cfg(target_arch = "wasm32")]
    {
        items
            .iter()
            .map(|(name, bytes)| import_image(bytes.as_ref(), name, options, None))
            .collect()
    }
}
