//! Browser-preview WASM surface over the real Rust Command Bus.
//! Uses a tiny length-prefixed JSON protocol so it needs no JS glue generator;
//! every request/response type is the shared typed `CoreRequest`/`CoreResponse`.
use std::cell::RefCell;

use crate::session::{handle_core_request, CommandSession, CoreRequest, CoreResponse};
use crate::BridgeErrorInfo;

thread_local! {
    static SESSION: RefCell<Option<CommandSession>> = RefCell::new(None);
}

/// Allocates `len` zeroed bytes owned by the caller; pass to `pixia_core_call`.
#[no_mangle]
pub extern "C" fn pixia_alloc(len: usize) -> *mut u8 {
    let boxed = vec![0_u8; len].into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}

/// Frees a buffer previously returned by `pixia_alloc` or `pixia_core_call`.
///
/// # Safety
/// `ptr` must come from this module and `len` must be its exact byte length.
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

/// Handles one encrypted-free JSON `CoreRequest`, taking ownership of the
/// input buffer and returning `[u32 length LE][JSON CoreResponse]`.
///
/// # Safety
/// `ptr` must come from `pixia_alloc` and `len` must be its exact byte length.
#[no_mangle]
pub unsafe extern "C" fn pixia_core_call(ptr: *mut u8, len: usize) -> *mut u8 {
    let input_slice = std::ptr::slice_from_raw_parts_mut(ptr, len);
    let input_box = unsafe { Box::from_raw(input_slice) };
    let response = match std::str::from_utf8(&input_box)
        .ok()
        .and_then(|text| serde_json::from_str::<CoreRequest>(text).ok())
    {
        Some(request) => SESSION.with(|cell| {
            let mut guard = cell.borrow_mut();
            handle_core_request(&mut guard, request)
        }),
        None => CoreResponse::error(BridgeErrorInfo::new(
            "badRequest",
            "request was not valid CoreRequest JSON",
        )),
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
    let boxed = out.into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}
