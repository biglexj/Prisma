use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::State;
use crate::features::quick_look::keyboard_hook::{get_shortcut_mode, set_shortcut_mode};
use crate::features::quick_look::{QuickLookPayload, QuickLookState};
use crate::infrastructure::autostart::{is_autostart_enabled, set_autostart};

static MINIMIZE_TO_TRAY: AtomicBool = AtomicBool::new(true);
static MAIN_WINDOW_WAS_MAXIMIZED: AtomicBool = AtomicBool::new(true);
static PREV_BOUNDS: Mutex<Option<HashMap<String, (f64, f64, f64, f64)>>> = Mutex::new(None);
static PREV_COMPARISON_BOUNDS: Mutex<Option<(f64, f64, f64, f64)>> = Mutex::new(None);
static WINDOWS_MAXIMIZED: Mutex<Option<HashMap<String, bool>>> = Mutex::new(None);

pub fn is_main_window_was_maximized() -> bool {
    MAIN_WINDOW_WAS_MAXIMIZED.load(Ordering::SeqCst)
}

pub fn record_main_window_maximized(maximized: bool) {
    MAIN_WINDOW_WAS_MAXIMIZED.store(maximized, Ordering::SeqCst);
}

pub fn reset_maximize_state() {
    if let Ok(mut map) = WINDOWS_MAXIMIZED.lock() {
        if let Some(m) = map.as_mut() {
            m.insert("quicklook".to_string(), false);
        }
    }
    if let Ok(mut lock) = PREV_BOUNDS.lock() {
        if let Some(m) = lock.as_mut() {
            m.remove("quicklook");
        }
    }
    if let Ok(mut lock) = PREV_COMPARISON_BOUNDS.lock() {
        *lock = None;
    }
}

pub fn is_minimize_to_tray_enabled() -> bool {
    MINIMIZE_TO_TRAY.load(Ordering::SeqCst)
}

#[tauri::command]
pub fn quick_look_toggle(state: State<'_, QuickLookState>) {
    state.toggle();
}

#[tauri::command]
pub fn quick_look_hide(state: State<'_, QuickLookState>) {
    state.set_pinned(false);
    state.hide();
}

#[tauri::command]
pub fn quick_look_open_in_main(
    state: State<'_, QuickLookState>,
    path: String,
    current_time: Option<f64>,
    edit_mode: Option<bool>,
) {
    state.open_in_main(path, current_time, edit_mode);
}

#[tauri::command]
pub fn quick_look_get_current(state: State<'_, QuickLookState>) -> Option<QuickLookPayload> {
    state.get_current_payload()
}

#[tauri::command]
pub fn quick_look_open_detached(
    state: State<'_, QuickLookState>,
    path: String,
) -> Result<String, String> {
    state.open_detached(&path)
}

#[tauri::command]
pub fn quick_look_get_detached_payload(
    state: State<'_, QuickLookState>,
    label: String,
) -> Option<QuickLookPayload> {
    state.get_detached_payload(&label)
}

#[tauri::command]
pub fn quick_look_step_selection(state: State<'_, QuickLookState>, forward: bool) -> bool {
    state.step_selection(forward)
}

#[tauri::command]
pub fn quick_look_show_file(path: String, state: State<'_, QuickLookState>) -> bool {
    state.show_file_path(std::path::Path::new(&path))
}

#[tauri::command]
pub fn quick_look_set_shortcut(shortcut: String) {
    set_shortcut_mode(&shortcut);
}

#[tauri::command]
pub fn quick_look_get_shortcut() -> String {
    get_shortcut_mode()
}

#[tauri::command]
pub fn quick_look_set_wrap_navigation(state: State<'_, QuickLookState>, enabled: bool) {
    state.set_wrap_navigation(enabled);
}

#[tauri::command]
pub fn quick_look_get_wrap_navigation(state: State<'_, QuickLookState>) -> bool {
    state.is_wrap_navigation()
}

#[tauri::command]
pub fn autostart_get_status() -> bool {
    is_autostart_enabled()
}

#[tauri::command]
pub fn autostart_set(enabled: bool) -> Result<(), String> {
    set_autostart(enabled)
}

#[tauri::command]
pub fn set_minimize_to_tray(enabled: bool) {
    MINIMIZE_TO_TRAY.store(enabled, Ordering::SeqCst);
}

#[tauri::command]
pub fn get_minimize_to_tray() -> bool {
    MINIMIZE_TO_TRAY.load(Ordering::SeqCst)
}

#[tauri::command]
pub fn quick_look_toggle_maximize(window: tauri::WebviewWindow) -> Result<bool, String> {
    let label = window.label().to_string();
    let currently_maximized = {
        let mut map = WINDOWS_MAXIMIZED.lock().unwrap();
        let m = map.get_or_insert_with(HashMap::new);
        m.get(&label).copied().unwrap_or(false)
    };

    if currently_maximized {
        let prev = {
            let mut lock = PREV_BOUNDS.lock().unwrap();
            let m = lock.get_or_insert_with(HashMap::new);
            m.remove(&label)
        };

        if let Some((x, y, w, h)) = prev {
            let _ = window.set_size(tauri::LogicalSize::new(w, h));
            let _ = window.set_position(tauri::LogicalPosition::new(x, y));
        } else {
            let (screen_w, screen_h) = window
                .current_monitor()
                .ok()
                .flatten()
                .map(|m| {
                    let s = m.scale_factor();
                    (
                        (m.size().width as f64 / s).round(),
                        (m.size().height as f64 / s).round(),
                    )
                })
                .unwrap_or((1920.0, 1080.0));
            let def_w = (screen_w * 0.60).round().max(680.0);
            let def_h = (screen_h * 0.80).round().max(580.0);
            let _ = window.set_size(tauri::LogicalSize::new(def_w, def_h));
            let _ = window.center();
        }

        if let Ok(mut map) = WINDOWS_MAXIMIZED.lock() {
            let m = map.get_or_insert_with(HashMap::new);
            m.insert(label, false);
        }
        Ok(false)
    } else {
        let scale = window.scale_factor().unwrap_or(1.0);
        let cur_size = window
            .inner_size()
            .map(|s| s.to_logical::<f64>(scale))
            .unwrap_or(tauri::LogicalSize::new(830.0, 630.0));
        let cur_pos = window
            .outer_position()
            .map(|p| p.to_logical::<f64>(scale))
            .unwrap_or(tauri::LogicalPosition::new(100.0, 100.0));

        {
            let mut lock = PREV_BOUNDS.lock().unwrap();
            let m = lock.get_or_insert_with(HashMap::new);
            m.insert(label.clone(), (cur_pos.x, cur_pos.y, cur_size.width, cur_size.height));
        }

        if let Ok(Some(monitor)) = window.current_monitor() {
            let m_scale = monitor.scale_factor();
            let m_pos = monitor.position().to_logical::<f64>(m_scale);
            let m_size = monitor.size().to_logical::<f64>(m_scale);

            let _ = window.set_position(tauri::LogicalPosition::new(m_pos.x, m_pos.y));
            let _ = window.set_size(tauri::LogicalSize::new(m_size.width, m_size.height));
        } else {
            let _ = window.set_size(tauri::LogicalSize::new(1920.0, 1080.0));
            let _ = window.center();
        }

        if let Ok(mut map) = WINDOWS_MAXIMIZED.lock() {
            let m = map.get_or_insert_with(HashMap::new);
            m.insert(label, true);
        }
        Ok(true)
    }
}

#[tauri::command]
pub fn quick_look_is_maximized(window: tauri::WebviewWindow) -> bool {
    let label = window.label().to_string();
    if let Ok(mut map) = WINDOWS_MAXIMIZED.lock() {
        let m = map.get_or_insert_with(HashMap::new);
        if let Some(&max) = m.get(&label) {
            return max;
        }
    }
    window.is_maximized().unwrap_or(false)
}

#[tauri::command]
pub fn quick_look_start_dragging(window: tauri::WebviewWindow) -> Result<(), String> {
    let is_max = quick_look_is_maximized(window.clone());
    if !is_max {
        window.start_dragging().map_err(|e| e.to_string())
    } else {
        Ok(())
    }
}

#[tauri::command]
pub fn quick_look_get_position(window: tauri::WebviewWindow) -> Result<(f64, f64), String> {
    let scale = window.scale_factor().unwrap_or(1.0);
    let pos = window.outer_position().map_err(|e| e.to_string())?;
    let logical = pos.to_logical::<f64>(scale);
    Ok((logical.x, logical.y))
}

#[tauri::command]
pub fn quick_look_set_position(window: tauri::WebviewWindow, x: f64, y: f64) -> Result<(), String> {
    let is_max = quick_look_is_maximized(window.clone());
    if !is_max {
        window.set_position(tauri::LogicalPosition::new(x, y)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn quick_look_set_size(
    window: tauri::WebviewWindow,
    state: State<'_, QuickLookState>,
    width: f64,
    height: f64,
) -> Result<(), String> {
    let is_max = quick_look_is_maximized(window.clone());
    if !is_max {
        let _ = window.set_size(tauri::LogicalSize::new(width, height));
        if !state.is_pinned() {
            let _ = window.center();
        }
    }
    Ok(())
}

#[tauri::command]
pub fn quick_look_set_comparing(
    window: tauri::WebviewWindow,
    state: State<'_, QuickLookState>,
    comparing: bool,
) -> Result<(), String> {
    state.set_comparing(comparing);

    if window.label() == "quicklook" {
        if comparing {
            let scale = window.scale_factor().unwrap_or(1.0);
            let mut current_w = 0.0;
            let mut current_h = 0.0;
            if let (Ok(pos), Ok(size)) = (window.outer_position(), window.inner_size()) {
                let log_pos = pos.to_logical::<f64>(scale);
                let log_size = size.to_logical::<f64>(scale);
                current_w = log_size.width;
                current_h = log_size.height;
                let mut guard = PREV_COMPARISON_BOUNDS.lock().unwrap();
                *guard = Some((log_pos.x, log_pos.y, log_size.width, log_size.height));
            }

            let (screen_w, screen_h) = window
                .current_monitor()
                .ok()
                .flatten()
                .map(|m| {
                    let s = m.scale_factor();
                    (
                        (m.size().width as f64 / s).round(),
                        (m.size().height as f64 / s).round(),
                    )
                })
                .unwrap_or((1920.0, 1080.0));

            // Dimensiones ergonómicas para comparativa: +10% de aumento (68% ancho / 72% alto).
            // La ventana nunca se encoge en ninguna dimensión respecto a la imagen base:
            let comp_w = (screen_w * 0.68).round().max(1080.0).max(current_w).min(screen_w * 0.94);
            let comp_h = (screen_h * 0.72).round().max(680.0).max(current_h).min(screen_h * 0.94);

            let _ = window.set_size(tauri::LogicalSize::new(comp_w, comp_h));
            let _ = window.center();
        } else {
            let prev = {
                let mut guard = PREV_COMPARISON_BOUNDS.lock().unwrap();
                guard.take()
            };
            if let Some((x, y, w, h)) = prev {
                let _ = window.set_size(tauri::LogicalSize::new(w, h));
                let _ = window.set_position(tauri::LogicalPosition::new(x, y));
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub fn quick_look_set_pinned(
    window: tauri::WebviewWindow,
    state: State<'_, QuickLookState>,
    pinned: bool,
) -> Result<(), String> {
    state.set_pinned(pinned);
    let _ = window.set_always_on_top(pinned);
    Ok(())
}

#[tauri::command]
pub fn quick_look_is_pinned(state: State<'_, QuickLookState>) -> bool {
    state.is_pinned()
}

#[tauri::command]
pub fn quick_look_close_window(
    window: tauri::WebviewWindow,
    state: State<'_, QuickLookState>,
) -> Result<(), String> {
    state.set_pinned(false);
    let label = window.label().to_string();
    if label == "quicklook" {
        state.hide();
    } else {
        if label.starts_with(crate::features::quick_look::DETACHED_LABEL_PREFIX) {
            state.remove_detached(&label);
        }
        if let Ok(mut map) = PREV_BOUNDS.lock() {
            if let Some(m) = map.as_mut() {
                m.remove(&label);
            }
        }
        if let Ok(mut map) = WINDOWS_MAXIMIZED.lock() {
            if let Some(m) = map.as_mut() {
                m.remove(&label);
            }
        }
        let _ = window.close();
    }
    Ok(())
}

#[tauri::command]
pub async fn quick_look_edit_file(path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let clean_path = path.trim_start_matches(r"\\?\").trim_start_matches(r"\\?\UNC\").to_string();
        let p = std::path::Path::new(&clean_path);
        if !p.exists() {
            return Err("El archivo no existe".to_string());
        }

        #[cfg(target_os = "windows")]
        {
            use windows::core::HSTRING;
            use windows::Win32::UI::Shell::ShellExecuteW;
            use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

            let wide_path = HSTRING::from(&clean_path);
            let wide_edit = HSTRING::from("edit");
            let wide_open = HSTRING::from("open");

            unsafe {
                let result = ShellExecuteW(
                    None,
                    &wide_edit,
                    &wide_path,
                    None,
                    None,
                    SW_SHOWNORMAL,
                );

                if result.0 as usize <= 32 {
                    let fallback = ShellExecuteW(
                        None,
                        &wide_open,
                        &wide_path,
                        None,
                        None,
                        SW_SHOWNORMAL,
                    );
                    if fallback.0 as usize <= 32 {
                        return Err(format!("No se pudo abrir el editor para {:?}", clean_path));
                    }
                }
            }
            Ok(())
        }

        #[cfg(not(target_os = "windows"))]
        {
            let _ = clean_path;
            Ok(())
        }
    })
    .await
    .map_err(|e| format!("Error en runtime al editar archivo: {e}"))?
}

#[tauri::command]
pub fn window_hide_to_background(app: tauri::AppHandle, pause_video: bool) -> Result<(), String> {
    use tauri::{Emitter, Manager};
    use tauri_plugin_window_state::{AppHandleExt, StateFlags};

    if let Some(main_window) = app.get_webview_window("main") {
        if let Ok(is_min) = main_window.is_minimized() {
            if !is_min {
                if let Ok(max) = main_window.is_maximized() {
                    record_main_window_maximized(max);
                }
            }
        }
        if pause_video {
            let _ = main_window.emit("prisma://window-close-requested", ());
        }
        let _ = app.save_window_state(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED);
        let _ = main_window.hide();
    }
    Ok(())
}

/// Pre-maximiza la ventana principal mientras permanece oculta (cloaked en DWM)
/// para que WebView2 haga su primer layout ya en tamaño maximizado y nunca
/// aparezca un marco mediano al arrancar.
pub fn prepare_main_window_maximized(main_window: &tauri::WebviewWindow) {
    record_main_window_maximized(true);

    #[cfg(windows)]
    {
        if let Ok(hwnd) = main_window.hwnd() {
            use windows::Win32::Foundation::{BOOL, HWND};
            use windows::Win32::Graphics::Dwm::{
                DwmSetWindowAttribute, DWMWA_CLOAK, DWMWA_TRANSITIONS_FORCEDISABLED,
            };
            use windows::Win32::UI::WindowsAndMessaging::{
                GetWindowPlacement, IsWindowVisible, SetWindowPlacement, SW_SHOWMAXIMIZED,
                WINDOWPLACEMENT,
            };

            let win_hwnd = HWND(hwnd.0);
            unsafe {
                if !IsWindowVisible(win_hwnd).as_bool() {
                    let disable = BOOL(1);
                    let _ = DwmSetWindowAttribute(
                        win_hwnd,
                        DWMWA_TRANSITIONS_FORCEDISABLED,
                        &disable as *const _ as *const std::ffi::c_void,
                        std::mem::size_of_val(&disable) as u32,
                    );
                    let cloak = BOOL(1);
                    let _ = DwmSetWindowAttribute(
                        win_hwnd,
                        DWMWA_CLOAK,
                        &cloak as *const _ as *const std::ffi::c_void,
                        std::mem::size_of_val(&cloak) as u32,
                    );

                    let mut wp = WINDOWPLACEMENT {
                        length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
                        ..Default::default()
                    };
                    if GetWindowPlacement(win_hwnd, &mut wp).is_ok() {
                        wp.showCmd = SW_SHOWMAXIMIZED.0 as u32;
                        let _ = SetWindowPlacement(win_hwnd, &wp);
                    }
                }
            }
        }
    }
}

/// Muestra la ventana principal sin pasar por un estado intermedio restaurado
/// ni animaciones de expansión desde ventana mediana en Windows.
pub fn show_main_window(main_window: &tauri::WebviewWindow, maximize: bool) {
    if maximize {
        record_main_window_maximized(true);
    }

    #[cfg(windows)]
    {
        if let Ok(hwnd) = main_window.hwnd() {
            use windows::Win32::Foundation::{BOOL, HWND};
            use windows::Win32::Graphics::Dwm::{
                DwmFlush, DwmSetWindowAttribute, DWMWA_CLOAK, DWMWA_TRANSITIONS_FORCEDISABLED,
            };
            use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
            use windows::Win32::UI::WindowsAndMessaging::{
                BringWindowToTop, GetForegroundWindow, GetWindowPlacement,
                GetWindowThreadProcessId, IsWindowVisible, IsZoomed, SetForegroundWindow,
                SetWindowPlacement, ShowWindow, SW_RESTORE, SW_SHOW, SW_SHOWMAXIMIZED,
                WINDOWPLACEMENT,
            };

            let raw_hwnd = hwnd.0 as isize;
            let win_hwnd = HWND(raw_hwnd as *mut std::ffi::c_void);
            let needs_cloak = unsafe { !IsWindowVisible(win_hwnd).as_bool() }
                || (maximize && unsafe { !IsZoomed(win_hwnd).as_bool() });

            if needs_cloak {
                unsafe {
                    let disable = BOOL(1);
                    let _ = DwmSetWindowAttribute(
                        win_hwnd,
                        DWMWA_TRANSITIONS_FORCEDISABLED,
                        &disable as *const _ as *const std::ffi::c_void,
                        std::mem::size_of_val(&disable) as u32,
                    );
                    let cloak = BOOL(1);
                    let _ = DwmSetWindowAttribute(
                        win_hwnd,
                        DWMWA_CLOAK,
                        &cloak as *const _ as *const std::ffi::c_void,
                        std::mem::size_of_val(&cloak) as u32,
                    );
                }
            }

            if maximize {
                unsafe {
                    let mut wp = WINDOWPLACEMENT {
                        length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
                        ..Default::default()
                    };
                    if GetWindowPlacement(win_hwnd, &mut wp).is_ok() {
                        wp.showCmd = SW_SHOWMAXIMIZED.0 as u32;
                        let _ = SetWindowPlacement(win_hwnd, &wp);
                    }
                }
                // Sincronizar los flags internos de `tao` mientras la ventana sigue cloaked
                // para que posteriores `hide()` / `is_maximized()` funcionen con fidelidad.
                let _ = main_window.show();
                let _ = main_window.maximize();
            } else {
                if main_window.is_minimized().unwrap_or(false) {
                    let _ = main_window.unminimize();
                }
                let _ = main_window.show();
            }

            let win_clone = main_window.clone();
            let scheduled = main_window.run_on_main_thread(move || {
                let win_hwnd = HWND(raw_hwnd as *mut std::ffi::c_void);
                unsafe {
                    let show_cmd = if maximize {
                        SW_SHOWMAXIMIZED
                    } else if win_clone.is_minimized().unwrap_or(false) {
                        SW_RESTORE
                    } else {
                        SW_SHOW
                    };

                    if !maximize || !IsZoomed(win_hwnd).as_bool() || !IsWindowVisible(win_hwnd).as_bool() {
                        let _ = ShowWindow(win_hwnd, show_cmd);
                    }
                    if maximize && !IsZoomed(win_hwnd).as_bool() {
                        let _ = ShowWindow(win_hwnd, SW_SHOWMAXIMIZED);
                    }

                    let fg_hwnd = GetForegroundWindow();
                    let fg_thread = GetWindowThreadProcessId(fg_hwnd, None);
                    let current_thread = GetCurrentThreadId();
                    if fg_thread != current_thread && fg_thread != 0 {
                        let _ = AttachThreadInput(fg_thread, current_thread, true);
                        let _ = SetForegroundWindow(win_hwnd);
                        let _ = BringWindowToTop(win_hwnd);
                        let _ = AttachThreadInput(fg_thread, current_thread, false);
                    } else {
                        let _ = SetForegroundWindow(win_hwnd);
                        let _ = BringWindowToTop(win_hwnd);
                    }

                    let _ = DwmFlush();
                    let uncloak = BOOL(0);
                    let _ = DwmSetWindowAttribute(
                        win_hwnd,
                        DWMWA_CLOAK,
                        &uncloak as *const _ as *const std::ffi::c_void,
                        std::mem::size_of_val(&uncloak) as u32,
                    );
                }
                let _ = win_clone.set_focus();

                // Reactivar las transiciones DWM tras revelar el primer fotograma maximizado.
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(80));
                    let win_hwnd = HWND(raw_hwnd as *mut std::ffi::c_void);
                    unsafe {
                        let enable = BOOL(0);
                        let _ = DwmSetWindowAttribute(
                            win_hwnd,
                            DWMWA_TRANSITIONS_FORCEDISABLED,
                            &enable as *const _ as *const std::ffi::c_void,
                            std::mem::size_of_val(&enable) as u32,
                        );
                    }
                });
            });

            if scheduled.is_err() {
                unsafe {
                    let uncloak = BOOL(0);
                    let _ = DwmSetWindowAttribute(
                        win_hwnd,
                        DWMWA_CLOAK,
                        &uncloak as *const _ as *const std::ffi::c_void,
                        std::mem::size_of_val(&uncloak) as u32,
                    );
                    let enable = BOOL(0);
                    let _ = DwmSetWindowAttribute(
                        win_hwnd,
                        DWMWA_TRANSITIONS_FORCEDISABLED,
                        &enable as *const _ as *const std::ffi::c_void,
                        std::mem::size_of_val(&enable) as u32,
                    );
                }
            }
            return;
        }
    }

    if maximize {
        let _ = main_window.maximize();
        let _ = main_window.show();
    } else {
        if main_window.is_minimized().unwrap_or(false) {
            let _ = main_window.unminimize();
        }
        let _ = main_window.show();
    }
    let _ = main_window.set_focus();
}

#[tauri::command]
pub fn window_restore_from_background(app: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;

    if let Some(main_window) = app.get_webview_window("main") {
        let was_max = is_main_window_was_maximized();
        show_main_window(&main_window, was_max);
    }
    Ok(())
}


