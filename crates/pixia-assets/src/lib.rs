//! Asset import, slicing, atlas packing and licence records.
//!
//! Contract (docs/06):
//! - No asset ships without a complete record: source + licence + attribution.
//! - Shipped atlas packing and image processing live here in Rust.
//!
//! Stage 00 defines the licence record type used by the CI audit.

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
}
