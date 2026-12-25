//! Tauri 2 desktop shell for Pixia.
//!
//! Contract (docs/01, docs/11):
//! - The shell owns OS integration only (window, keyring, dialogs, updater).
//! - Bridge messages are typed and versioned; heavy work lives in Rust core crates.
//! - No secrets in the repository; the AI key is stored in the OS keyring.

/// Typed bridge probe: returns the IR schema version the shell was built against.
#[tauri::command]
fn schema_version() -> u32 {
    pixia_ir::SCHEMA_VERSION
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![schema_version])
        .run(tauri::generate_context!())
        .expect("error while running Pixia");
}
