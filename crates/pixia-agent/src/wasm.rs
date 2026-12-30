//! Browser WASM surface for the Rust agent planner/tool layer (stage 09).
//! Same length-prefixed JSON protocol as the core bridge. The browser sends
//! the current project snapshot + request; Rust returns typed Command Bus
//! steps; the UI applies them to the live core session.
use crate::{
    build_context, critique_screenshot, diagnose_failure, plan_request, plan_tool,
    tool_definitions_json, AgentContextRequest, AgentContextResponse, PlanRequest, PlanResponse,
    PlaytestReport, ScreenshotCritique, ScreenshotMetrics, ToolErrorInfo, ToolRequest,
};

#[no_mangle]
pub extern "C" fn pixia_agent_alloc(len: usize) -> *mut u8 {
    let boxed = vec![0_u8; len].into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}

/// # Safety
/// `ptr` must come from `pixia_alloc` and `len` must be its exact byte length.
#[no_mangle]
pub unsafe extern "C" fn pixia_agent_free(ptr: *mut u8, len: usize) {
    if ptr.is_null() {
        return;
    }
    let slice = std::ptr::slice_from_raw_parts_mut(ptr, len);
    unsafe {
        drop(Box::from_raw(slice));
    }
}

fn encode_text(payload: String) -> *mut u8 {
    let mut out = Vec::with_capacity(4 + payload.len());
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload.as_bytes());
    Box::into_raw(out.into_boxed_slice()) as *mut u8
}

fn encode(response: &PlanResponse) -> *mut u8 {
    let payload = serde_json::to_string(response).unwrap_or_else(|error| {
        format!(
            "{{\"ok\":false,\"steps\":[],\"error\":\"{}\"}}",
            error.to_string().replace('"', "'")
        )
    });
    encode_text(payload)
}

/// Plan from a natural-language request (built-in deterministic planner).
///
/// # Safety
/// `ptr` must come from `pixia_alloc` and `len` must be its exact byte length.
#[no_mangle]
pub unsafe extern "C" fn pixia_agent_plan(ptr: *mut u8, len: usize) -> *mut u8 {
    let input_box = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) };
    let response = match std::str::from_utf8(&input_box)
        .ok()
        .and_then(|text| serde_json::from_str::<PlanRequest>(text).ok())
    {
        Some(request) => plan_request(&request.project, &request.text, &request.lang),
        None => PlanResponse {
            ok: false,
            steps: Vec::new(),
            reply_fa: None,
            reply_en: None,
            error: Some("request was not valid PlanRequest JSON".to_string()),
            error_info: None,
            latency_ms: 0.0,
            tool_class: None,
        },
    };
    encode(&response)
}

/// Translate one provider tool call into typed Command Bus steps.
///
/// # Safety
/// `ptr` must come from `pixia_alloc` and `len` must be its exact byte length.
#[no_mangle]
pub unsafe extern "C" fn pixia_agent_tool(ptr: *mut u8, len: usize) -> *mut u8 {
    let input_box = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) };
    let response = match std::str::from_utf8(&input_box)
        .ok()
        .and_then(|text| serde_json::from_str::<ToolRequest>(text).ok())
    {
        Some(request) => plan_tool(&request),
        None => PlanResponse {
            ok: false,
            steps: Vec::new(),
            reply_fa: None,
            reply_en: None,
            error: Some("request was not valid ToolRequest JSON".to_string()),
            error_info: None,
            latency_ms: 0.0,
            tool_class: None,
        },
    };
    encode(&response)
}

/// Versioned tool definitions JSON for the UI/model (no project input).
#[no_mangle]
pub extern "C" fn pixia_agent_definitions() -> *mut u8 {
    encode_text(tool_definitions_json())
}

/// Builds the bounded context snapshot (summary + selection + viewport +
/// recent history) for the agent.
///
/// # Safety
/// `ptr` must come from `pixia_agent_alloc` and `len` must be its exact length.
#[no_mangle]
pub unsafe extern "C" fn pixia_agent_context(ptr: *mut u8, len: usize) -> *mut u8 {
    let input_box = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) };
    let response = match std::str::from_utf8(&input_box)
        .ok()
        .and_then(|text| serde_json::from_str::<AgentContextRequest>(text).ok())
    {
        Some(request) => AgentContextResponse {
            ok: true,
            context: Some(build_context(&request)),
            error: None,
        },
        None => AgentContextResponse {
            ok: false,
            context: None,
            error: Some(ToolErrorInfo::new(
                "invalid_args",
                serde_json::json!({ "reason": "invalid AgentContextRequest JSON" }),
            )),
        },
    };
    let payload = serde_json::to_string(&response).unwrap_or_else(|_| "{\"ok\":false}".to_string());
    encode_text(payload)
}

/// Diagnoses a playtest failure and returns undoable repair transactions
/// (stage 31). The browser drives the shared runtime harness for retests.
///
/// # Safety
/// `ptr` must come from `pixia_agent_alloc` and `len` must be its exact length.
#[no_mangle]
pub unsafe extern "C" fn pixia_agent_diagnose(ptr: *mut u8, len: usize) -> *mut u8 {
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct DiagnoseRequest {
        project: pixia_ir::Project,
        report: PlaytestReport,
    }
    let input_box = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) };
    let payload = match std::str::from_utf8(&input_box)
        .ok()
        .and_then(|text| serde_json::from_str::<DiagnoseRequest>(text).ok())
    {
        Some(request) => {
            serde_json::to_string(&diagnose_failure(&request.project, &request.report))
                .unwrap_or_else(|_| "{}".to_string())
        }
        None => format!(
            "{{\"error\":{}}}",
            serde_json::to_string(&ToolErrorInfo::new(
                "invalid_args",
                serde_json::json!({ "reason": "invalid diagnose request" })
            ))
            .unwrap_or_else(|_| "null".to_string())
        ),
    };
    encode_text(payload)
}

/// Critiques screenshot metrics with a fixed checklist (stage 31).
///
/// # Safety
/// `ptr` must come from `pixia_agent_alloc` and `len` must be its exact length.
#[no_mangle]
pub unsafe extern "C" fn pixia_agent_critique(ptr: *mut u8, len: usize) -> *mut u8 {
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct CritiqueRequest {
        project: pixia_ir::Project,
        metrics: ScreenshotMetrics,
    }
    let input_box = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) };
    let payload = match std::str::from_utf8(&input_box)
        .ok()
        .and_then(|text| serde_json::from_str::<CritiqueRequest>(text).ok())
    {
        Some(request) => {
            serde_json::to_string(&critique_screenshot(&request.project, &request.metrics))
                .unwrap_or_else(|_| "{}".to_string())
        }
        None => format!(
            "{{\"ok\":false,\"error\":{}}}",
            serde_json::to_string(&ToolErrorInfo::new(
                "invalid_args",
                serde_json::json!({ "reason": "invalid critique request" })
            ))
            .unwrap_or_else(|_| "null".to_string())
        ),
    };
    let _ = std::marker::PhantomData::<ScreenshotCritique>;
    encode_text(payload)
}
