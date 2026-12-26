//! Asset import, slicing, atlas packing and licence records.
//!
//! Contract (docs/06):
//! - No asset ships without a complete record: source + licence + attribution.
//! - Shipped atlas packing and image processing live here in Rust.
//!
//! Stage 00 defines the licence record type used by the CI audit.

mod import;
pub use import::*;

/// A licence record for one asset pack or file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LicenceRecord {
    pub name: &'static str,
    pub source: &'static str,
    /// SPDX-style identifier or explicit licence name (for example `CC0-1.0`).
    pub licence: &'static str,
}

impl LicenceRecord {
    /// Requires: none. Ensures: true iff source and licence are non-empty.
    pub fn is_complete(&self) -> bool {
        !self.name.trim().is_empty()
            && !self.source.trim().is_empty()
            && !self.licence.trim().is_empty()
    }
}

/// Thumbnail generator (docs/03/10): nearest-neighbour downscale preserving
/// pixel-art crispness, capped at `max_w` x `max_h`. Pure Rust, deterministic.
pub fn thumbnail_png(png_bytes: &[u8], max_w: u32, max_h: u32) -> Result<Vec<u8>, String> {
    use std::io::Cursor;
    const MAX_DIM: u32 = 8192;
    const MAX_PIXELS: u64 = 32 * 1024 * 1024;
    if max_w == 0 || max_h == 0 || max_w > MAX_DIM || max_h > MAX_DIM {
        return Err("invalid thumbnail bounds".to_string());
    }
    let mut decoder = png::Decoder::new(Cursor::new(png_bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let mut buffer = vec![
        0_u8;
        reader
            .output_buffer_size()
            .ok_or_else(|| "image too large".to_string())?
    ];
    let info = reader.next_frame(&mut buffer).map_err(|e| e.to_string())?;
    let (sw, sh) = (info.width, info.height);
    if sw == 0 || sh == 0 || u64::from(sw) * u64::from(sh) > MAX_PIXELS {
        return Err("image dimensions out of range".to_string());
    }
    let pixels = &buffer[..info.buffer_size()];
    let channels = match info.color_type {
        png::ColorType::Rgba => 4_usize,
        png::ColorType::Rgb => 3,
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Indexed => return Err("indexed PNG was not expanded".to_string()),
    };
    let scale = (f64::from(max_w) / f64::from(sw))
        .min(f64::from(max_h) / f64::from(sh))
        .min(1.0);
    let tw = ((f64::from(sw) * scale).round() as u32).max(1);
    let th = ((f64::from(sh) * scale).round() as u32).max(1);
    let mut out_rgba = vec![0_u8; (tw * th * 4) as usize];
    for y in 0..th {
        let sy = ((u64::from(y) * u64::from(sh)) / u64::from(th)).min(u64::from(sh - 1)) as u32;
        for x in 0..tw {
            let sx = ((u64::from(x) * u64::from(sw)) / u64::from(tw)).min(u64::from(sw - 1)) as u32;
            let si = ((sy * sw + sx) as usize) * channels;
            let di = ((y * tw + x) as usize) * 4;
            match channels {
                4 => out_rgba[di..di + 4].copy_from_slice(&pixels[si..si + 4]),
                3 => {
                    out_rgba[di..di + 3].copy_from_slice(&pixels[si..si + 3]);
                    out_rgba[di + 3] = 255;
                }
                2 => {
                    let g = pixels[si];
                    out_rgba[di] = g;
                    out_rgba[di + 1] = g;
                    out_rgba[di + 2] = g;
                    out_rgba[di + 3] = pixels[si + 1];
                }
                _ => {
                    let g = pixels[si];
                    out_rgba[di] = g;
                    out_rgba[di + 1] = g;
                    out_rgba[di + 2] = g;
                    out_rgba[di + 3] = 255;
                }
            }
        }
    }
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, tw, th);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
        writer
            .write_image_data(&out_rgba)
            .map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// Record for the CC0 starter art vendored under `assets-cc0/kenney-match3/`.
pub const KENNEY_MATCH3: LicenceRecord = LicenceRecord {
    name: "Kenney Starter Kit Match-3 sprites",
    source: "https://github.com/KenneyNL/Starter-Kit-Match-3",
    licence: "CC0-1.0",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_starter_art_has_complete_licence_record() {
        assert!(KENNEY_MATCH3.is_complete());
        assert_eq!(KENNEY_MATCH3.licence, "CC0-1.0");
    }

    #[test]
    fn thumbnail_downscales_pixel_exact_and_rejects_bad_bounds() {
        // 4x2 RGBA: left half red, right half blue.
        let mut pixels = Vec::new();
        for _y in 0..2 {
            for x in 0..4 {
                if x < 2 {
                    pixels.extend_from_slice(&[255, 0, 0, 255]);
                } else {
                    pixels.extend_from_slice(&[0, 0, 255, 255]);
                }
            }
        }
        let mut png_bytes = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut png_bytes, 4, 2);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            let mut w = enc.write_header().unwrap();
            w.write_image_data(&pixels).unwrap();
        }
        let thumb = thumbnail_png(&png_bytes, 2, 1).unwrap();
        let dec = png::Decoder::new(std::io::Cursor::new(&thumb));
        let mut r = dec.read_info().unwrap();
        let mut buf = vec![0_u8; r.output_buffer_size().unwrap()];
        let info = r.next_frame(&mut buf).unwrap();
        assert_eq!((info.width, info.height), (2, 1));
        assert_eq!(&buf[0..4], &[255, 0, 0, 255]);
        assert_eq!(&buf[4..8], &[0, 0, 255, 255]);
        assert!(thumbnail_png(&png_bytes, 0, 10).is_err());
        assert!(thumbnail_png(b"not a png", 10, 10).is_err());
    }
}
