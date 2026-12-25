//! WASM surface exposing the deterministic simulation core to the game shell.
//!
//! Contract (docs/01, docs/04):
//! - Exported ABI is versioned; the shell checks the version on boot.
//! - Same simulation crate as the editor; no duplicated physics in TypeScript.
//! - Rust core compiles for `wasm32-unknown-unknown` and native test targets.
//!
//! Stage 00 exposes only the ABI version; stage 04/05 add the step/input API.

/// ABI version bumped whenever an exported signature or message schema changes.
pub const ABI_VERSION: u32 = 1;

/// Returns the ABI version expected by the runtime shell.
#[no_mangle]
pub extern "C" fn pixia_abi_version() -> u32 {
    ABI_VERSION
}

/// Returns the simulation tick rate; the shell must use this value.
#[no_mangle]
pub extern "C" fn pixia_tick_hz() -> u32 {
    pixia_physics::TICK_HZ
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_exposes_tick_rate() {
        assert_eq!(pixia_abi_version(), ABI_VERSION);
        assert_eq!(pixia_tick_hz(), 60);
    }
}
