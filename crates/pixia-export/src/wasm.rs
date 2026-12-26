//! Browser WASM surface for the Rust HTML5 packager (stage 08).
//! Same length-prefixed JSON protocol as the core bridge.
use crate::{handle_export_request, ExportRequest, ExportResponse};

#[no_mangle]
pub extern "C" fn pixia_alloc(len: usize) -> *mut u8 {
    let boxed = vec![0_u8; len].into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}

/// # Safety
/// `ptr` must come from `pixia_alloc` and `len` must be its exact byte length.
#[no_mangle]
pub unsafe extern "C" fn pixia_free(ptr: *mut u8, len: usize) {
    if ptr.is_null() {
        return;
    }
    let slice = std::ptr::slice_from_raw_parts_mut(ptr, len);
    unsafe {
        drop(Box::from_raw(slice));
    }
}

/// Handles one ExportRequest JSON, taking ownership of input and returning
/// `[u32 length LE][ExportResponse JSON]`.
///
/// # Safety
/// `ptr` must come from `pixia_alloc` and `len` must be its exact byte length.
#[no_mangle]
pub unsafe extern "C" fn pixia_export_call(ptr: *mut u8, len: usize) -> *mut u8 {
    let input_box = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) };
    let response = match std::str::from_utf8(&input_box)
        .ok()
        .and_then(|text| serde_json::from_str::<ExportRequest>(text).ok())
    {
        Some(request) => handle_export_request(&request),
        None => ExportResponse::error("badRequest", "request was not valid ExportRequest JSON"),
    };
    let payload = serde_json::to_string(&response).unwrap_or_else(|error| {
        format!(
            "{{\"ok\":false,\"error\":{{\"code\":\"serialize\",\"message\":\"{}\"}}}}",
            error.to_string().replace('"', "'")
        )
    });
    let mut out = Vec::with_capacity(4 + payload.len());
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload.as_bytes());
    Box::into_raw(out.into_boxed_slice()) as *mut u8
}
