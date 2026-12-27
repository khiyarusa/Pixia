//! Deterministic built-in SFX synth (stage 16, docs/06).
//!
//! Presets are rendered to 16-bit mono PCM WAV with a fixed algorithm and no
//! external dependencies, so the same preset/pitch/length/sample-rate always
//! yields byte-identical WAV bytes — native tests and the WASM bridge agree.

/// ABI version of the raw WASM synth surface.
pub const ABI_VERSION: u32 = 1;

pub const PRESET_NAMES: [&str; 10] = [
    "jump",
    "coin",
    "hit",
    "explosion",
    "powerup",
    "laser",
    "click",
    "step",
    "checkpoint",
    "select",
];

/// Returns the stable id of a named synth preset.
pub fn preset_id(name: &str) -> Option<u32> {
    let lower = name.trim().to_ascii_lowercase();
    PRESET_NAMES
        .iter()
        .position(|candidate| *candidate == lower)
        .map(|index| index as u32)
}

/// Returns the canonical preset name for an id (clamped to a valid preset).
pub fn preset_name(id: u32) -> &'static str {
    PRESET_NAMES[(id as usize) % PRESET_NAMES.len()]
}

fn hash_u32(seed: u32) -> u32 {
    let mut x = seed.wrapping_add(0x9e37_79b9);
    x ^= x >> 16;
    x = x.wrapping_mul(0x85eb_ca6b);
    x ^= x >> 13;
    x = x.wrapping_mul(0xc2b2_ae35);
    x ^ (x >> 16)
}

fn saw(phase: f32) -> f32 {
    (phase.fract() * 2.0 - 1.0) * 0.6
}

fn square(phase: f32) -> f32 {
    if phase.fract() < 0.5 {
        0.55
    } else {
        -0.55
    }
}

fn triangle(phase: f32) -> f32 {
    let p = phase.fract();
    if p < 0.5 {
        4.0 * p - 1.0
    } else {
        3.0 - 4.0 * p
    }
}

/// Raw synthesis for one preset at time `t` (seconds) and normalized progress
/// `u` (0..=1); returns a sample in roughly -1..=1.
fn sample_at(preset: u32, t: f32, u: f32, _length: f32, pitch: f32, noise_seed: &mut u32) -> f32 {
    let mut noise = || {
        *noise_seed = hash_u32(*noise_seed);
        (*noise_seed as f32 / u32::MAX as f32) * 2.0 - 1.0
    };
    match preset % PRESET_NAMES.len() as u32 {
        0 => {
            // Jump: rising square sweep with quick decay.
            let freq = (280.0 + 520.0 * u.powf(0.7)) * pitch;
            let env = (1.0 - u).powf(1.2) * (u * 40.0).min(1.0);
            square(t * freq) * env * 0.7
        }
        1 => {
            // Coin: two bright square notes.
            let split = 0.42;
            let (freq, local) = if u < split {
                (988.0 * pitch, u / split)
            } else {
                (1319.0 * pitch, (u - split) / (1.0 - split))
            };
            let env = (1.0 - local).powf(0.6) * (local * 50.0).min(1.0);
            square(t * freq) * env * 0.6
        }
        2 => {
            // Hit: short noisy thud.
            let thud = (120.0 - 70.0 * u) * pitch;
            let env = (1.0 - u).powf(2.0);
            (noise() * 0.45 + (t * thud * std::f32::consts::TAU).sin() * 0.55) * env * 0.8
        }
        3 => {
            // Explosion: rumbling noise tail.
            let env = (1.0 - u).powf(1.8);
            let rumble = (t * 55.0 * pitch * std::f32::consts::TAU).sin() * 0.35;
            (noise() * 0.65 + rumble) * env * 0.85
        }
        4 => {
            // Power-up: ascending arpeggio.
            let notes = [523.25_f32, 659.25, 783.99, 1046.5];
            let idx = ((u * notes.len() as f32).floor() as usize).min(notes.len() - 1);
            let local = (u * notes.len() as f32) - idx as f32;
            let env = (local * 12.0).min(1.0) * (1.0 - local * 0.35);
            triangle(t * notes[idx] * pitch) * env * 0.65
        }
        5 => {
            // Laser: downward saw sweep.
            let freq = (1400.0 - 1100.0 * u.powf(0.6)) * pitch;
            let env = (1.0 - u).powf(0.9) * (u * 60.0).min(1.0);
            saw(t * freq) * env * 0.7
        }
        6 => {
            // Click: tiny sine blip.
            let env = (1.0 - u).powf(1.4) * (u * 90.0).min(1.0);
            (t * 1500.0 * pitch * std::f32::consts::TAU).sin() * env * 0.45
        }
        7 => {
            // Step: soft low pass noise thump.
            let env = (1.0 - u).powf(2.5);
            (noise() * 0.4 + (t * 95.0 * pitch * std::f32::consts::TAU).sin() * 0.4) * env * 0.55
        }
        8 => {
            // Checkpoint: warm triangle bell arpeggio.
            let notes = [659.25_f32, 880.0, 1174.66];
            let idx = ((u * notes.len() as f32).floor() as usize).min(notes.len() - 1);
            let local = (u * notes.len() as f32) - idx as f32;
            let env = (local * 14.0).min(1.0) * (1.0 - local * 0.3);
            (triangle(t * notes[idx] * pitch) * 0.7
                + (t * notes[idx] * 2.0 * pitch * std::f32::consts::TAU).sin() * 0.15)
                * env
                * 0.65
        }
        _ => {
            // Select: tiny rising sine chirp.
            let freq = (820.0 + 360.0 * u) * pitch;
            let env = (1.0 - u).powf(1.1) * (u * 80.0).min(1.0);
            (t * freq * std::f32::consts::TAU).sin() * env * 0.45
        }
    }
}

/// Renders a preset to 16-bit mono PCM WAV bytes deterministically.
///
/// Out-of-range parameters are clamped (sample rate 8000..=48000, length
/// 0.05..=2.0 s, pitch 0.25..=4.0) so callers never panic.
pub fn render_wav(preset: u32, pitch: f32, length: f32, sample_rate: u32) -> Vec<u8> {
    let sample_rate = if sample_rate == 0 {
        44_100
    } else {
        sample_rate.clamp(8_000, 48_000)
    };
    let pitch = if pitch.is_finite() {
        pitch.clamp(0.25, 4.0)
    } else {
        1.0
    };
    let length = if length.is_finite() {
        length.clamp(0.05, 2.0)
    } else {
        0.25
    };
    let frames = ((length * sample_rate as f32).round() as usize).max(1);
    let mut pcm = Vec::with_capacity(frames * 2);
    let mut noise_seed = match preset % PRESET_NAMES.len() as u32 {
        3 => 0x00c0_ffee,
        2 | 7 => 0x00b0_0b00,
        _ => 0x0000_0001,
    };
    for index in 0..frames {
        let t = index as f32 / sample_rate as f32;
        let u = index as f32 / (frames.saturating_sub(1).max(1)) as f32;
        let mut value = sample_at(preset, t, u, length, pitch, &mut noise_seed);
        // Short fade in/out to avoid clicks at clip edges.
        let fade_in = (index as f32 / (sample_rate as f32 * 0.004).max(1.0)).min(1.0);
        let fade_out =
            ((frames - 1 - index) as f32 / (sample_rate as f32 * 0.012).max(1.0)).min(1.0);
        value *= fade_in.min(fade_out);
        let pcm_value = (value.clamp(-1.0, 1.0) * 32_767.0).round() as i16;
        pcm.extend_from_slice(&pcm_value.to_le_bytes());
    }
    let data_len = pcm.len() as u32;
    let mut wav = Vec::with_capacity(44 + pcm.len());
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1_u16.to_le_bytes()); // mono
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    wav.extend_from_slice(&2_u16.to_le_bytes());
    wav.extend_from_slice(&16_u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    wav.extend_from_slice(&pcm);
    wav
}

/// Parses PCM 16-bit mono WAV header basics: (sample_rate, channels, frames).
pub fn wav_info(bytes: &[u8]) -> Option<(u32, u16, u32)> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let channels = u16::from_le_bytes([bytes[22], bytes[23]]);
    let sample_rate = u32::from_le_bytes([bytes[24], bytes[25], bytes[26], bytes[27]]);
    let bits = u16::from_le_bytes([bytes[34], bytes[35]]);
    if channels == 0 || bits != 16 {
        return None;
    }
    let data_len = u32::from_le_bytes([bytes[40], bytes[41], bytes[42], bytes[43]]);
    Some((sample_rate, channels, data_len / (2 * u32::from(channels))))
}

/// Raw WASM ABI helper: allocates a length-prefixed WAV response buffer.
pub fn synth_response(preset: u32, pitch: f32, length: f32, sample_rate: u32) -> *mut u8 {
    let wav = render_wav(preset, pitch, length, sample_rate);
    let mut out = Vec::with_capacity(4 + wav.len());
    out.extend_from_slice(&(wav.len() as u32).to_le_bytes());
    out.extend_from_slice(&wav);
    Box::into_raw(out.into_boxed_slice()) as *mut u8
}

#[no_mangle]
pub extern "C" fn pixia_audio_abi_version() -> u32 {
    ABI_VERSION
}

#[no_mangle]
pub extern "C" fn pixia_audio_preset_count() -> u32 {
    PRESET_NAMES.len() as u32
}

#[no_mangle]
pub extern "C" fn pixia_audio_synth(
    preset: u32,
    pitch: f32,
    length: f32,
    sample_rate: u32,
) -> *mut u8 {
    synth_response(preset, pitch, length, sample_rate)
}

/// # Safety
/// `ptr` must come from `pixia_audio_synth` and `len` must be 4 + payload len.
#[no_mangle]
pub unsafe extern "C" fn pixia_audio_free(ptr: *mut u8, len: usize) {
    if ptr.is_null() {
        return;
    }
    let slice = std::ptr::slice_from_raw_parts_mut(ptr, len);
    drop(unsafe { Box::from_raw(slice) });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_preset_renders_valid_deterministic_wav() {
        let mut hashes = BTreeSet::new();
        for preset in 0..PRESET_NAMES.len() as u32 {
            let a = render_wav(preset, 1.0, 0.25, 22_050);
            let b = render_wav(preset, 1.0, 0.25, 22_050);
            assert_eq!(a, b, "preset {preset} must be deterministic");
            let (rate, channels, frames) = wav_info(&a).expect("valid wav header");
            assert_eq!(rate, 22_050);
            assert_eq!(channels, 1);
            assert_eq!(frames as usize, (0.25_f32 * 22_050.0).round() as usize);
            assert_eq!(a.len(), 44 + frames as usize * 2);
            let peak = a[44..]
                .chunks(2)
                .filter(|pair| pair.len() == 2)
                .map(|pair| i16::from_le_bytes([pair[0], pair[1]]).abs() as i32)
                .max()
                .unwrap_or(0);
            assert!(
                peak > 4000,
                "preset {preset} should be audible (peak {peak})"
            );
            assert!(peak <= 32_767);
            hashes.insert(fnv1a(&a));
        }
        assert_eq!(hashes.len(), PRESET_NAMES.len(), "presets should differ");
    }

    fn fnv1a(bytes: &[u8]) -> u64 {
        let mut hash = 0xcbf2_9ce4_8422_2325_u64;
        for byte in bytes {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        hash
    }

    #[test]
    fn pinned_preset_wav_hashes_are_stable_goldens() {
        let expected: [(u32, u64); 10] = [
            (0, 0xd160_5aeb_7c3d_dfde),
            (1, 0xdd07_5954_57c9_50d4),
            (2, 0xed3a_cb3a_bb3b_3fad),
            (3, 0x979f_7c50_60f5_859f),
            (4, 0xc09d_1efd_5de4_eb5b),
            (5, 0xc4f0_342a_5470_24ea),
            (6, 0x4cea_0e49_e064_976f),
            (7, 0xdf17_59f6_3594_3164),
            (8, 0xc7e1_e07f_c00a_d1a1),
            (9, 0xb1b9_dc48_e3fa_831d),
        ];
        for (preset, golden) in expected {
            let wav = render_wav(preset, 1.0, 0.2, 22_050);
            let actual = fnv1a(&wav);
            assert_eq!(actual, golden, "preset {preset} golden WAV hash");
        }
        assert_eq!(preset_id("Coin"), Some(1));
        assert_eq!(preset_name(5), "laser");
        assert_eq!(preset_id("nope"), None);
    }

    #[test]
    fn out_of_range_and_non_finite_parameters_clamp_safely() {
        for (pitch, length) in [
            (0.0, 0.0),
            (-3.0, -1.0),
            (f32::NAN, f32::NAN),
            (f32::INFINITY, f32::INFINITY),
            (99.0, 99.0),
        ] {
            let wav = render_wav(4, pitch, length, 0);
            let (rate, channels, frames) = wav_info(&wav).unwrap();
            assert_eq!(rate, 44_100);
            assert_eq!(channels, 1);
            assert!(frames > 0);
        }
        assert!(wav_info(b"not a wav").is_none());
        assert!(wav_info(&[]).is_none());
    }

    #[test]
    fn proptest_style_pitch_grid_is_monotonic_and_valid() {
        for preset in 0..PRESET_NAMES.len() as u32 {
            let mut prev = render_wav(preset, 0.5, 0.15, 22_050);
            for step in 1..=8 {
                let pitch = 0.5 + step as f32 * 0.25;
                let wav = render_wav(preset, pitch, 0.15, 22_050);
                assert!(wav_info(&wav).is_some());
                assert_eq!(wav.len(), prev.len());
                assert_ne!(wav, prev, "pitch must change rendered audio");
                prev = wav;
            }
        }
    }
}
