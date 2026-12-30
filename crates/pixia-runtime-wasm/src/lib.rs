//! WASM surface exposing the deterministic simulation core to the game shell.
//!
//! Contract (docs/01, docs/04):
//! - Exported ABI is versioned; the shell checks the version on boot.
//! - Same simulation crate as the editor; no duplicated physics in TypeScript.
//! - Rust core compiles for `wasm32-unknown-unknown` and native test targets.
//! - Hot path (`pixia_runtime_step`) allocates nothing and takes no JSON.

use std::cell::RefCell;

mod engine;
pub use engine::{
    extract_puzzle_def, frame_two_players, handle_compile_request, CompiledRuntime, ReplayV2,
    RuntimeCompileRequest, RuntimeCompileResponse, RuntimeEngine, RuntimeErrorInfo, TwoPlayerFrame,
};

/// ABI version bumped whenever an exported signature or message schema changes.
pub const ABI_VERSION: u32 = 18;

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

thread_local! {
    static ENGINE: RefCell<Option<RuntimeEngine>> = const { RefCell::new(None) };
}

#[cfg(target_arch = "wasm32")]
fn with_engine<R>(fallback: impl FnOnce() -> R, f: impl FnOnce(&mut RuntimeEngine) -> R) -> R {
    ENGINE.with(|cell| match cell.borrow_mut().as_mut() {
        Some(engine) => f(engine),
        None => fallback(),
    })
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_alloc(len: usize) -> *mut u8 {
    let boxed = vec![0_u8; len].into_boxed_slice();
    Box::into_raw(boxed) as *mut u8
}

#[cfg(target_arch = "wasm32")]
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

#[cfg(target_arch = "wasm32")]
/// Compiles a `RuntimeCompileRequest` JSON and loads the simulation engine.
/// Input buffer is consumed; returns `[u32 len LE][RuntimeCompileResponse JSON]`.
///
/// # Safety
/// `ptr` must come from `pixia_alloc` and `len` must be its exact byte length.
#[no_mangle]
pub unsafe extern "C" fn pixia_runtime_compile(ptr: *mut u8, len: usize) -> *mut u8 {
    let input_box = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) };
    let response = match std::str::from_utf8(&input_box)
        .ok()
        .and_then(|text| serde_json::from_str::<RuntimeCompileRequest>(text).ok())
    {
        Some(request) => {
            ENGINE.with(|cell| handle_compile_request(request, &mut cell.borrow_mut()))
        }
        None => RuntimeCompileResponse::error(crate::engine::RuntimeErrorInfo::new(
            "badRequest",
            "request was not valid RuntimeCompileRequest JSON",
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
    Box::into_raw(out.into_boxed_slice()) as *mut u8
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_set_input(mask: u32) {
    with_engine(|| (), |engine| engine.set_input(mask));
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_set_aim(dx: f32, dy: f32) -> u32 {
    with_engine(|| 0, |engine| engine.set_aim(dx, dy))
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_aim_at(world_x: f32, world_y: f32) -> u32 {
    with_engine(|| 0, |engine| engine.aim_at(world_x, world_y))
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_set_fire(active: u32) -> u32 {
    with_engine(|| 0, |engine| engine.set_fire(active))
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_step() -> u32 {
    with_engine(|| 0, |engine| engine.step())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_tick_count() -> f64 {
    with_engine(|| 0.0, |engine| engine.tick_count() as f64)
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_tick_hash() -> u32 {
    with_engine(|| 0, |engine| engine.tick_hash())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_entity_count() -> u32 {
    with_engine(|| 0, |engine| engine.entity_count() as u32)
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_state_ptr() -> *const f32 {
    ENGINE.with(|cell| match cell.borrow().as_ref() {
        Some(engine) => engine.state_ptr(),
        None => std::ptr::null(),
    })
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_state_len() -> u32 {
    with_engine(|| 0, |engine| engine.state_len() as u32)
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_variable_count() -> u32 {
    with_engine(|| 0, |engine| engine.variable_count() as u32)
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_variable_value(index: u32) -> f64 {
    with_engine(|| 0.0, |engine| engine.variable_value(index as usize))
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_set_variable(index: u32, value: f64) -> u32 {
    with_engine(|| 0, |engine| engine.set_variable_number(index, value))
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_shooter_bullets() -> u32 {
    with_engine(|| 0, |engine| engine.shooter_bullet_count() as u32)
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_shooter_wave() -> u32 {
    with_engine(|| 0, |engine| engine.shooter_wave() as u32)
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_shooter_boss_phase() -> u32 {
    with_engine(|| 0, |engine| u32::from(engine.shooter_boss_phase()))
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_ai_count() -> u32 {
    with_engine(|| 0, |engine| engine.ai_count())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_ai_x() -> f32 {
    with_engine(|| 0.0, |engine| engine.first_ai_position().0)
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_ai_y() -> f32 {
    with_engine(|| 0.0, |engine| engine.first_ai_position().1)
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_boss_phase() -> u32 {
    with_engine(|| 0, |engine| engine.first_boss_phase())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_particle_ptr() -> *const f32 {
    with_engine(|| std::ptr::null(), |engine| engine.particle_ptr())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_particle_count() -> u32 {
    with_engine(|| 0, |engine| engine.particle_count())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_particle_stride() -> u32 {
    7
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_fx_ptr() -> *const f32 {
    with_engine(|| std::ptr::null(), |engine| engine.fx_ptr())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_fx_count() -> u32 {
    with_engine(|| 0, |engine| engine.fx_count())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_fx_stride() -> u32 {
    5
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_set_input_p2(mask: u32) {
    with_engine(|| (), |engine| engine.set_input_p2(mask));
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_set_quality(low: u32) {
    with_engine(|| (), |engine| engine.set_particle_quality(low != 0));
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_set_flash_limiter(limit: u32) {
    with_engine(|| (), |engine| engine.set_flash_limiter(limit != 0));
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_hit_stop_ticks() -> u32 {
    with_engine(|| 0, |engine| engine.hit_stop_ticks())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_story_json() -> *mut u8 {
    let text = ENGINE.with(|cell| match cell.borrow().as_ref() {
        Some(engine) => engine.story_state_json(),
        None => "{\"dialogue\":null,\"prompt\":null,\"quests\":[],\"inventory\":[]}".to_string(),
    });
    let mut out = Vec::with_capacity(4 + text.len());
    out.extend_from_slice(&(text.len() as u32).to_le_bytes());
    out.extend_from_slice(text.as_bytes());
    Box::into_raw(out.into_boxed_slice()) as *mut u8
}

#[cfg(target_arch = "wasm32")]
/// # Safety
/// `ptr` must come from `pixia_runtime_story_json` or `pixia_runtime_story_save_json`
/// and `len` must be 4 + payload len.
#[no_mangle]
pub unsafe extern "C" fn pixia_runtime_story_free(ptr: *mut u8, len: usize) {
    if ptr.is_null() {
        return;
    }
    let slice = std::ptr::slice_from_raw_parts_mut(ptr, len);
    unsafe {
        drop(Box::from_raw(slice));
    }
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_story_save_json() -> *mut u8 {
    let text = ENGINE.with(|cell| match cell.borrow().as_ref() {
        Some(engine) => engine.export_story_state(),
        None => "{}".to_string(),
    });
    let mut out = Vec::with_capacity(4 + text.len());
    out.extend_from_slice(&(text.len() as u32).to_le_bytes());
    out.extend_from_slice(text.as_bytes());
    Box::into_raw(out.into_boxed_slice()) as *mut u8
}

#[cfg(target_arch = "wasm32")]
/// Restores a story save snapshot from `pixia_alloc` JSON. Consumes input.
///
/// # Safety
/// `ptr` must come from `pixia_alloc` and `len` must be its exact byte length.
#[no_mangle]
pub unsafe extern "C" fn pixia_runtime_story_load_json(ptr: *mut u8, len: usize) -> u32 {
    let input_box = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) };
    let Ok(text) = std::str::from_utf8(&input_box) else {
        return 0;
    };
    ENGINE.with(|cell| match cell.borrow_mut().as_mut() {
        Some(engine) => u32::from(engine.import_story_state(text)),
        None => 0,
    })
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_interact() -> u32 {
    with_engine(|| 0, |engine| engine.interact())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_dialogue_advance() -> u32 {
    with_engine(|| 0, |engine| engine.dialogue_advance())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_dialogue_choose(choice_index: u32) -> u32 {
    with_engine(|| 0, |engine| engine.dialogue_choose(choice_index))
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_dialogue_close() -> u32 {
    with_engine(|| 0, |engine| engine.dialogue_close())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_item_use(index: u32) -> u32 {
    with_engine(|| 0, |engine| engine.item_use(index))
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_item_equip(index: u32) -> u32 {
    with_engine(|| 0, |engine| engine.item_equip(index))
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_checkpoint_serial() -> u32 {
    with_engine(|| 0, |engine| engine.checkpoint_serial())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_start_scene(scene_id: u32) -> u32 {
    with_engine(
        || 0,
        |engine| engine.start_scene(pixia_ir::Id(u64::from(scene_id))),
    )
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_persistent_vars_json() -> *mut u8 {
    let text = ENGINE.with(|cell| match cell.borrow().as_ref() {
        Some(engine) => engine.persistent_variables_json(),
        None => "{\"variables\":[]}".to_string(),
    });
    let mut out = Vec::with_capacity(4 + text.len());
    out.extend_from_slice(&(text.len() as u32).to_le_bytes());
    out.extend_from_slice(text.as_bytes());
    Box::into_raw(out.into_boxed_slice()) as *mut u8
}

#[cfg(target_arch = "wasm32")]
/// Consumes a persistent-vars JSON input from `pixia_alloc`.
///
/// # Safety
/// `ptr` must come from `pixia_alloc` and `len` must be its exact byte length.
#[no_mangle]
pub unsafe extern "C" fn pixia_runtime_persistent_vars_load(ptr: *mut u8, len: usize) -> u32 {
    let input_box = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) };
    let Ok(text) = std::str::from_utf8(&input_box) else {
        return 0;
    };
    ENGINE.with(|cell| match cell.borrow_mut().as_mut() {
        Some(engine) => engine.load_persistent_variables(text),
        None => 0,
    })
}

#[cfg(target_arch = "wasm32")]
/// Consumes a `SaveMetadata` JSON input and returns `[len][GameSaveFile JSON]`.
///
/// # Safety
/// `ptr` must come from `pixia_alloc` and `len` must be its exact byte length.
#[no_mangle]
pub unsafe extern "C" fn pixia_runtime_save_export(ptr: *mut u8, len: usize) -> *mut u8 {
    let input_box = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) };
    let meta = std::str::from_utf8(&input_box).unwrap_or("{}");
    let text = ENGINE.with(|cell| match cell.borrow().as_ref() {
        Some(engine) => engine.export_save_json(meta),
        None => "{}".to_string(),
    });
    let mut out = Vec::with_capacity(4 + text.len());
    out.extend_from_slice(&(text.len() as u32).to_le_bytes());
    out.extend_from_slice(text.as_bytes());
    Box::into_raw(out.into_boxed_slice()) as *mut u8
}

#[cfg(target_arch = "wasm32")]
/// Consumes a save slot JSON input; returns 0 bad, 1 loaded, 2 migrated.
///
/// # Safety
/// `ptr` must come from `pixia_alloc` and `len` must be its exact byte length.
#[no_mangle]
pub unsafe extern "C" fn pixia_runtime_save_import(ptr: *mut u8, len: usize) -> u32 {
    let input_box = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) };
    let Ok(text) = std::str::from_utf8(&input_box) else {
        return 0;
    };
    ENGINE.with(|cell| match cell.borrow_mut().as_mut() {
        Some(engine) => engine.import_save_json(text),
        None => 0,
    })
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_goal_reached() -> u32 {
    with_engine(|| 0, |engine| u32::from(engine.goal_reached()))
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_sound_serial() -> u32 {
    with_engine(|| 0, |engine| engine.sound_serial())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_player_health() -> f32 {
    with_engine(|| 0.0, |engine| engine.player_health())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_player_max_health() -> f32 {
    with_engine(|| 0.0, |engine| engine.player_max_health())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_active_scene() -> u32 {
    with_engine(|| 0, |engine| engine.active_scene_index() as u32)
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_camera_x() -> f32 {
    with_engine(|| 0.0, |engine| engine.camera_x())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_camera_y() -> f32 {
    with_engine(|| 0.0, |engine| engine.camera_y())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_camera_zoom() -> f32 {
    with_engine(|| 1.0, |engine| engine.camera_zoom())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_camera_shake_x() -> f32 {
    with_engine(|| 0.0, |engine| engine.camera_shake_x())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_camera_shake_y() -> f32 {
    with_engine(|| 0.0, |engine| engine.camera_shake_y())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_last_sound_ptr() -> *const u8 {
    ENGINE.with(|cell| match cell.borrow().as_ref() {
        Some(engine) => engine.last_sound_ptr(),
        None => std::ptr::null(),
    })
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_last_sound_len() -> u32 {
    with_engine(|| 0, |engine| engine.last_sound_len() as u32)
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_last_sound_kind() -> u32 {
    with_engine(|| 0, |engine| engine.last_sound_kind())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_last_sound_volume() -> f32 {
    with_engine(|| 1.0, |engine| engine.last_sound_volume())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_last_sound_pan() -> f32 {
    with_engine(|| 0.0, |engine| engine.last_sound_pan())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_last_sound_crossfade() -> f32 {
    with_engine(|| 0.0, |engine| engine.last_sound_crossfade())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_sound_stop_serial() -> u32 {
    with_engine(|| 0, |engine| engine.sound_stop_serial())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_last_stop_ptr() -> *const u8 {
    ENGINE.with(|cell| match cell.borrow().as_ref() {
        Some(engine) => engine.last_stop_ptr(),
        None => std::ptr::null(),
    })
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_last_stop_len() -> u32 {
    with_engine(|| 0, |engine| engine.last_stop_len() as u32)
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_sound_emitter_count() -> u32 {
    with_engine(|| 0, |engine| engine.sound_emitter_count() as u32)
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_sound_emitter_id(index: u32) -> u32 {
    with_engine(
        || 0,
        |engine| {
            engine
                .sound_emitter_id(index as usize)
                .map_or(0, |id| id.raw() as u32)
        },
    )
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_sound_emitter_clip_ptr(index: u32) -> *const u8 {
    ENGINE.with(|cell| match cell.borrow().as_ref() {
        Some(engine) => engine.sound_emitter_clip_ptr(index as usize),
        None => std::ptr::null(),
    })
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_sound_emitter_clip_len(index: u32) -> u32 {
    with_engine(
        || 0,
        |engine| engine.sound_emitter_clip_len(index as usize) as u32,
    )
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_sound_emitter_volume(index: u32) -> f32 {
    with_engine(|| 0.0, |engine| engine.sound_emitter_volume(index as usize))
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_sound_emitter_pan(index: u32) -> f32 {
    with_engine(|| 0.0, |engine| engine.sound_emitter_pan(index as usize))
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_sound_emitter_loop(index: u32) -> u32 {
    with_engine(
        || 0,
        |engine| u32::from(engine.sound_emitter_looping(index as usize)),
    )
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_variables_json() -> *mut u8 {
    let text = ENGINE.with(|cell| match cell.borrow().as_ref() {
        Some(engine) => engine.variables_json(),
        None => "{\"variables\":[]}".to_string(),
    });
    let mut out = Vec::with_capacity(4 + text.len());
    out.extend_from_slice(&(text.len() as u32).to_le_bytes());
    out.extend_from_slice(text.as_bytes());
    Box::into_raw(out.into_boxed_slice()) as *mut u8
}

#[cfg(target_arch = "wasm32")]
/// # Safety
/// `ptr` must come from `pixia_runtime_variables_json` and `len` must be 4 + payload len.
#[no_mangle]
pub unsafe extern "C" fn pixia_runtime_variables_free(ptr: *mut u8, len: usize) {
    if ptr.is_null() {
        return;
    }
    let slice = std::ptr::slice_from_raw_parts_mut(ptr, len);
    unsafe {
        drop(Box::from_raw(slice));
    }
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_ui_bindings() -> *mut u8 {
    let text = ENGINE.with(|cell| match cell.borrow().as_ref() {
        Some(engine) => engine.ui_bindings_json(),
        None => "{\"screens\":[],\"paused\":false,\"tick\":0}".to_string(),
    });
    let mut out = Vec::with_capacity(4 + text.len());
    out.extend_from_slice(&(text.len() as u32).to_le_bytes());
    out.extend_from_slice(text.as_bytes());
    Box::into_raw(out.into_boxed_slice()) as *mut u8
}

#[cfg(target_arch = "wasm32")]
/// # Safety
/// `ptr` must come from `pixia_runtime_ui_bindings` and `len` must be 4 + payload len.
#[no_mangle]
pub unsafe extern "C" fn pixia_runtime_ui_free(ptr: *mut u8, len: usize) {
    if ptr.is_null() {
        return;
    }
    let slice = std::ptr::slice_from_raw_parts_mut(ptr, len);
    unsafe {
        drop(Box::from_raw(slice));
    }
}

#[cfg(target_arch = "wasm32")]
/// Drains pending direct-code triggers as JSON `[ScriptTriggerEvent]`,
/// allocated like `pixia_runtime_variables_json` (4-byte LE len prefix).
#[no_mangle]
pub extern "C" fn pixia_runtime_script_events() -> *mut u8 {
    let text = ENGINE.with(|cell| match cell.borrow_mut().as_mut() {
        Some(engine) => engine.take_script_events_json(),
        None => "[]".to_string(),
    });
    let mut out = Vec::with_capacity(4 + text.len());
    out.extend_from_slice(&(text.len() as u32).to_le_bytes());
    out.extend_from_slice(text.as_bytes());
    Box::into_raw(out.into_boxed_slice()) as *mut u8
}

#[cfg(target_arch = "wasm32")]
/// # Safety
/// `ptr` must come from `pixia_runtime_script_events` and `len` must be 4 + payload len.
#[no_mangle]
pub unsafe extern "C" fn pixia_runtime_script_events_free(ptr: *mut u8, len: usize) {
    if ptr.is_null() {
        return;
    }
    let slice = std::ptr::slice_from_raw_parts_mut(ptr, len);
    unsafe {
        drop(Box::from_raw(slice));
    }
}

#[cfg(target_arch = "wasm32")]
/// Applies a JSON array of script actions through the deterministic engine.
/// Input buffer is consumed. Returns the number of accepted actions.
///
/// # Safety
/// `ptr` must come from `pixia_alloc` and `len` must be its exact byte length.
#[no_mangle]
pub unsafe extern "C" fn pixia_runtime_script_actions(ptr: *mut u8, len: usize) -> u32 {
    let input_box = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) };
    let Ok(text) = std::str::from_utf8(&input_box) else {
        return 0;
    };
    ENGINE.with(|cell| match cell.borrow_mut().as_mut() {
        Some(engine) => engine.apply_script_actions(text),
        None => 0,
    })
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_ui_action(widget_id: u32) -> u32 {
    with_engine(
        || 0,
        |engine| engine.ui_action(pixia_ir::Id(widget_id as u64)),
    )
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_ui_paused() -> u32 {
    with_engine(|| 0, |engine| u32::from(engine.is_paused()))
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_toggle_pause() -> u32 {
    with_engine(|| 0, |engine| u32::from(engine.toggle_pause()))
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_animation_count() -> u32 {
    with_engine(|| 0, |engine| engine.animation_count() as u32)
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_animation_owner(index: u32) -> u32 {
    with_engine(
        || 0,
        |engine| {
            engine
                .animation_owner(index as usize)
                .map_or(0, |id| id.raw() as u32)
        },
    )
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_animation_frame(index: u32) -> u32 {
    with_engine(|| 0, |engine| engine.animation_sheet_frame(index as usize))
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_animation_state(index: u32) -> u32 {
    with_engine(|| 0, |engine| engine.animation_state_index(index as usize))
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_anim_event_serial() -> u32 {
    with_engine(|| 0, |engine| engine.animation_event_serial())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_last_anim_event_ptr() -> *const u8 {
    ENGINE.with(|cell| match cell.borrow().as_ref() {
        Some(engine) => engine.last_animation_event().as_ptr(),
        None => std::ptr::null(),
    })
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn pixia_runtime_last_anim_event_len() -> u32 {
    with_engine(|| 0, |engine| engine.last_animation_event().len() as u32)
}

/// Loads pre-compiled baked data JSON directly into the engine (exported
/// games ship data.json and do not re-run the IR compiler). Returns
/// `[u32 len LE][{"ok":bool,"error":...} JSON]`.
///
/// # Safety
/// `ptr` must come from `pixia_alloc` and `len` must be its exact byte length.
#[no_mangle]
pub unsafe extern "C" fn pixia_runtime_load_baked(ptr: *mut u8, len: usize) -> *mut u8 {
    unsafe { load_baked_impl(ptr, len, 0x5049_5849) }
}

#[cfg(target_arch = "wasm32")]
/// Same as `pixia_runtime_load_baked` with a shareable runner seed (stage 21).
///
/// # Safety
/// `ptr` must come from `pixia_alloc` and `len` must be its exact byte length.
#[no_mangle]
pub unsafe extern "C" fn pixia_runtime_load_baked_seed(
    ptr: *mut u8,
    len: usize,
    seed: f64,
) -> *mut u8 {
    let seed = if seed.is_finite() && seed >= 0.0 {
        (seed as u64) % 16_777_216
    } else {
        0x5049_5849
    };
    unsafe { load_baked_impl(ptr, len, seed) }
}

unsafe fn load_baked_impl(ptr: *mut u8, len: usize, seed: u64) -> *mut u8 {
    let input_box = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) };
    let response = match std::str::from_utf8(&input_box)
        .ok()
        .and_then(|text| serde_json::from_str::<pixia_compiler::BakedData>(text).ok())
    {
        Some(data) => {
            ENGINE.with(|cell| {
                *cell.borrow_mut() = Some(RuntimeEngine::from_baked(data, seed));
            });
            "{\"ok\":true}".to_string()
        }
        None => "{\"ok\":false,\"error\":{\"code\":\"badData\",\"message\":\"baked data JSON was invalid\"}}".to_string(),
    };
    let mut out = Vec::with_capacity(4 + response.len());
    out.extend_from_slice(&(response.len() as u32).to_le_bytes());
    out.extend_from_slice(response.as_bytes());
    Box::into_raw(out.into_boxed_slice()) as *mut u8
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
