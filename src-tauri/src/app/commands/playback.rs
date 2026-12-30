use tauri::{Emitter, Manager, State};

use crate::{
    app::state::{InitialFileState, PlaybackProbeState},
    features::playback::model::{PlaybackCapabilities, PlaybackSnapshot},
};

#[tauri::command]
pub fn get_initial_file(state: State<'_, InitialFileState>) -> Option<String> {
    state.0.lock().ok().and_then(|mut guard| guard.take())
}

#[tauri::command]
pub fn playback_capabilities(state: State<'_, PlaybackProbeState>) -> PlaybackCapabilities {
    state.capabilities()
}

#[tauri::command]
pub fn playback_load(
    path: String,
    state: State<'_, PlaybackProbeState>,
) -> Result<PlaybackSnapshot, String> {
    state.load(&path)
}

#[tauri::command]
pub fn playback_next(state: State<'_, PlaybackProbeState>) -> Result<PlaybackSnapshot, String> {
    state.next()
}

#[tauri::command]
pub fn playback_previous(state: State<'_, PlaybackProbeState>) -> Result<PlaybackSnapshot, String> {
    state.previous()
}

#[tauri::command]
pub fn playback_toggle_pause(
    state: State<'_, PlaybackProbeState>,
) -> Result<PlaybackSnapshot, String> {
    state.with_backend(|backend| backend.toggle_pause())
}

#[tauri::command]
pub fn playback_pause(
    state: State<'_, PlaybackProbeState>,
) -> Result<PlaybackSnapshot, String> {
    state.pause()
}

#[tauri::command]
pub fn playback_resume(
    state: State<'_, PlaybackProbeState>,
) -> Result<PlaybackSnapshot, String> {
    state.resume()
}

#[tauri::command]
pub fn playback_seek(
    seconds: f64,
    state: State<'_, PlaybackProbeState>,
) -> Result<PlaybackSnapshot, String> {
    state.with_backend(|backend| backend.seek(seconds))
}

#[tauri::command]
pub fn playback_set_volume(
    volume: f64,
    state: State<'_, PlaybackProbeState>,
) -> Result<PlaybackSnapshot, String> {
    state.with_backend(|backend| backend.set_volume(volume))
}

#[tauri::command]
pub fn playback_set_speed(
    speed: f64,
    state: State<'_, PlaybackProbeState>,
) -> Result<PlaybackSnapshot, String> {
    state.with_backend(|backend| backend.set_speed(speed))
}

#[tauri::command]
pub fn playback_snapshot(state: State<'_, PlaybackProbeState>) -> Result<PlaybackSnapshot, String> {
    state.with_backend(|backend| backend.snapshot())
}

#[tauri::command]
pub fn playback_set_dsp_config(
    config: crate::features::playback::model::DspConfig,
    state: State<'_, PlaybackProbeState>,
    passthru: State<'_, std::sync::Arc<crate::infrastructure::media::passthru::PassthruService>>,
) -> Result<(), String> {
    let params = (&config).into();
    passthru.set_dsp_params(params);
    state.set_dsp_config(&config)
}

#[tauri::command]
pub fn playback_get_audio_devices(
    state: State<'_, PlaybackProbeState>,
) -> Result<Vec<crate::features::playback::model::AudioDeviceItem>, String> {
    state.get_audio_devices()
}

#[tauri::command]
pub fn playback_set_audio_device(
    device_name: String,
    through_global_dsp: Option<bool>,
    state: State<'_, PlaybackProbeState>,
) -> Result<(), String> {
    state.set_audio_route(&device_name, through_global_dsp.unwrap_or(false))
}

#[tauri::command]
pub fn global_passthru_get_status(
    passthru: State<'_, std::sync::Arc<crate::infrastructure::media::passthru::PassthruService>>,
) -> crate::infrastructure::media::passthru::GlobalPassthruStatus {
    passthru.get_status()
}

#[tauri::command]
pub fn global_passthru_toggle(
    enabled: bool,
    capture_device_id: Option<String>,
    render_device_id: Option<String>,
    route_system_default: Option<bool>,
    passthru: State<'_, std::sync::Arc<crate::infrastructure::media::passthru::PassthruService>>,
) -> Result<crate::infrastructure::media::passthru::GlobalPassthruStatus, String> {
    if enabled {
        if route_system_default.unwrap_or(true) {
            passthru.start(capture_device_id, render_device_id)?;
        } else {
            passthru.start_with_routing(capture_device_id, render_device_id, false)?;
        }
    } else {
        passthru.stop()?;
    }
    Ok(passthru.get_status())
}

#[tauri::command]
pub fn playback_get_multi_output(
    passthru: State<'_, std::sync::Arc<crate::infrastructure::media::passthru::PassthruService>>,
) -> crate::infrastructure::media::passthru::MultiOutputConfig {
    passthru.get_multi_output()
}

#[derive(Default)]
pub struct GlobalMultiOutputShortcutStatus {
    pub error: std::sync::Mutex<Option<String>>,
}

#[tauri::command]
pub fn playback_get_global_multi_output_shortcut_error(
    status: State<'_, GlobalMultiOutputShortcutStatus>,
) -> Option<String> {
    status.error.lock().ok().and_then(|error| error.clone())
}

#[tauri::command]
pub fn playback_set_multi_output_devices(
    devices: Vec<crate::infrastructure::media::passthru::MultiOutputDevice>,
    passthru: State<'_, std::sync::Arc<crate::infrastructure::media::passthru::PassthruService>>,
) -> Result<crate::infrastructure::media::passthru::MultiOutputConfig, String> {
    passthru.set_multi_output(devices)
}

#[tauri::command]
pub fn playback_toggle_multi_output(
    enabled: bool,
    passthru: State<'_, std::sync::Arc<crate::infrastructure::media::passthru::PassthruService>>,
) -> Result<crate::infrastructure::media::passthru::MultiOutputConfig, String> {
    passthru.toggle_multi_output(enabled)
}

#[tauri::command]
pub fn global_passthru_list_endpoints(
) -> Result<Vec<crate::infrastructure::media::passthru::AudioEndpointInfo>, String> {
    crate::infrastructure::media::passthru::PassthruService::list_endpoints()
}

#[tauri::command]
pub fn global_passthru_set_volume(
    volume: f32,
    passthru: State<'_, std::sync::Arc<crate::infrastructure::media::passthru::PassthruService>>,
) -> Result<(), String> {
    passthru.set_volume(volume)
}

pub const OUTPUT_LOCK_GLOBAL_SHORTCUT: &str = "Ctrl+Shift+Alt+B";

#[derive(Default)]
pub struct GlobalOutputLockShortcutStatus {
    pub error: std::sync::Mutex<Option<String>>,
}

#[cfg(target_os = "windows")]
pub fn apply_output_lock_shortcut(app: &tauri::AppHandle) {
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

    let held = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let registration = app.global_shortcut().on_shortcut(
        OUTPUT_LOCK_GLOBAL_SHORTCUT,
        move |app, _shortcut, event| {
            if event.state() == ShortcutState::Released {
                held.store(false, std::sync::atomic::Ordering::Relaxed);
                return;
            }
            if event.state() == ShortcutState::Pressed
                && (cfg!(target_os = "windows") || !held.swap(true, std::sync::atomic::Ordering::Relaxed))
            {
                let app = app.clone();
                tauri::async_runtime::spawn_blocking(move || {
                    let service = app.state::<std::sync::Arc<crate::infrastructure::media::passthru::PassthruService>>();
                    let main_focused = app
                        .get_webview_window("main")
                        .and_then(|window| window.is_focused().ok())
                        .unwrap_or(false);
                    match service.toggle_output_lock() {
                        Ok(config) => {
                            let _ = app.emit("prisma://output-lock-changed", config.clone());
                            if !main_focused {
                                let msg = if config.locked {
                                    let name = config
                                        .device_name
                                        .as_deref()
                                        .unwrap_or("salida actual");
                                    format!("🔒 Salida bloqueada: {name}")
                                } else {
                                    "🔓 Salida de audio desbloqueada".to_string()
                                };
                                crate::features::audio_relay::toast::show(&app, msg);
                            }
                        }
                        Err(error) => {
                            let _ = app.emit("prisma://output-lock-error", error.clone());
                            if !main_focused {
                                crate::features::audio_relay::toast::show(&app, error);
                            }
                        }
                    }
                });
            }
        },
    );

    if let Err(error) = registration {
        let message = "El atajo global está ocupado; Ctrl + Mayús + B sigue disponible dentro de Prisma.".to_string();
        eprintln!("[Prisma] No se pudo registrar {OUTPUT_LOCK_GLOBAL_SHORTCUT}: {error}");
        if let Ok(mut status) = app.state::<GlobalOutputLockShortcutStatus>().error.lock() {
            *status = Some(message);
        }
    }
}

#[tauri::command]
pub fn playback_get_output_lock(
    passthru: State<'_, std::sync::Arc<crate::infrastructure::media::passthru::PassthruService>>,
) -> crate::infrastructure::media::passthru::OutputLockConfig {
    passthru.get_output_lock()
}

#[tauri::command]
pub fn playback_set_output_lock(
    locked: bool,
    device_id: Option<String>,
    device_name: Option<String>,
    allow_offline: Option<bool>,
    passthru: State<'_, std::sync::Arc<crate::infrastructure::media::passthru::PassthruService>>,
) -> Result<crate::infrastructure::media::passthru::OutputLockConfig, String> {
    passthru.set_output_lock(locked, device_id, device_name, allow_offline.unwrap_or(false))
}

#[tauri::command]
pub fn playback_toggle_output_lock(
    passthru: State<'_, std::sync::Arc<crate::infrastructure::media::passthru::PassthruService>>,
) -> Result<crate::infrastructure::media::passthru::OutputLockConfig, String> {
    passthru.toggle_output_lock()
}

#[tauri::command]
pub fn playback_set_current_output(
    device_id: Option<String>,
    passthru: State<'_, std::sync::Arc<crate::infrastructure::media::passthru::PassthruService>>,
) {
    passthru.set_current_physical_output(device_id);
}

#[tauri::command]
pub fn playback_get_global_output_lock_shortcut_error(
    status: State<'_, GlobalOutputLockShortcutStatus>,
) -> Option<String> {
    status.error.lock().ok().and_then(|error| error.clone())
}

#[tauri::command]
pub fn playback_set_system_default_device(
    device_id: String,
    _passthru: State<'_, std::sync::Arc<crate::infrastructure::media::passthru::PassthruService>>,
) -> Result<(), String> {
    crate::infrastructure::media::passthru::PassthruService::set_system_default_endpoint(&device_id)?;
    Ok(())
}

#[tauri::command]
pub fn smtc_update_playback(
    is_playing: bool,
    state: State<'_, crate::infrastructure::media::smtc::NativeSmtcState>,
) -> Result<(), String> {
    if let Ok(guard) = state.lock() {
        if let Some(mgr_arc) = guard.as_ref() {
            if let Ok(mgr) = mgr_arc.lock() {
                mgr.set_playback_status(is_playing);
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub fn smtc_update_metadata(
    title: String,
    artist: String,
    album: String,
    source_path: Option<String>,
    media_type: Option<String>,
    state: State<'_, crate::infrastructure::media::smtc::NativeSmtcState>,
) -> Result<(), String> {
    if let Ok(guard) = state.lock() {
        if let Some(mgr_arc) = guard.as_ref() {
            if let Ok(mgr) = mgr_arc.lock() {
                mgr.update_metadata(
                    &title,
                    &artist,
                    &album,
                    source_path.as_deref(),
                    media_type.as_deref(),
                );
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub fn smtc_update_timeline(
    position_secs: f64,
    duration_secs: f64,
    state: State<'_, crate::infrastructure::media::smtc::NativeSmtcState>,
) -> Result<(), String> {
    if let Ok(guard) = state.lock() {
        if let Some(mgr_arc) = guard.as_ref() {
            if let Ok(mgr) = mgr_arc.lock() {
                mgr.update_timeline(position_secs, duration_secs);
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub fn smtc_clear(
    state: State<'_, crate::infrastructure::media::smtc::NativeSmtcState>,
) -> Result<(), String> {
    if let Ok(guard) = state.lock() {
        if let Some(mgr_arc) = guard.as_ref() {
            if let Ok(mgr) = mgr_arc.lock() {
                mgr.clear();
            }
        }
    }
    Ok(())
}


