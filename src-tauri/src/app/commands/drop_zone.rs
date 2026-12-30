use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Emitter, Manager};

use super::vault::{VaultItem, VaultState};

/// Tamaño de la franja en reposo: es invisible, solo espera el arrastre.
const ZONE_COLLAPSED: (i32, i32) = (100, 3);

/// `true` mientras un arrastre está sobre la zona.
///
/// La ventana principal también recibe el evento de soltado del sistema, así que
/// necesita saber si la zona del sistema se quedó con el archivo para no
/// procesarlo dos veces.
static ZONE_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Indica si la zona de recepción del sistema está atrapando un arrastre.
#[tauri::command]
pub fn drop_zone_is_active() -> bool {
    ZONE_ACTIVE.load(Ordering::Relaxed)
}

/// Coloca la zona en el borde superior central del escritorio virtual.
fn place(zone: &tauri::WebviewWindow, width: i32, height: i32, orbital: bool) {
    let scale = zone.scale_factor().unwrap_or(1.0);
    let width = (width as f64 * scale).round() as i32;
    let height = (height as f64 * scale).round() as i32;
    let (virtual_x, virtual_y, virtual_width, _) =
        crate::features::screen_capture::recorder::virtual_screen_rect();
    let (left, top, screen_width) = zone.primary_monitor().ok().flatten()
        .map(|monitor| (monitor.position().x, monitor.position().y, monitor.size().width as i32))
        .unwrap_or((virtual_x, virtual_y, virtual_width as i32));
    let x = left + (screen_width - width) / 2;
    let _ = zone.set_size(tauri::Size::Physical(tauri::PhysicalSize {
        width: width as u32,
        height: height as u32,
    }));
    let _ = zone.set_position(tauri::Position::Physical(tauri::PhysicalPosition {
        x,
        y: top,
    }));
    // Una región nativa recorta la silueta de la ventana: semi-elipse orbital al
    // arrastrar o bordes inferiores redondeados en vista de bóveda.
    #[cfg(windows)]
    if let Ok(hwnd) = zone.hwnd() {
        use windows::Win32::Graphics::Gdi::{
            CombineRgn, CreateEllipticRgn, CreateRectRgn, CreateRoundRectRgn, DeleteObject,
            SetWindowRgn, RGN_AND, RGN_OR,
        };
        unsafe {
            let region = if orbital && height > (3.0 * scale) as i32 {
                let ellipse = CreateEllipticRgn(0, -height, width + 1, height + 1);
                let clip = CreateRectRgn(0, 0, width + 1, height + 1);
                CombineRgn(ellipse, ellipse, clip, RGN_AND);
                let _ = DeleteObject(clip);
                ellipse
            } else {
                let radius = if height <= (3.0 * scale) as i32 {
                    height * 2
                } else {
                    (32.0 * scale) as i32
                };
                let rounded = CreateRoundRectRgn(0, 0, width + 1, height + 1, radius, radius);
                let top_edge = CreateRectRgn(0, 0, width, height / 2);
                CombineRgn(rounded, rounded, top_edge, RGN_OR);
                let _ = DeleteObject(top_edge);
                rounded
            };
            if SetWindowRgn(windows::Win32::Foundation::HWND(hwnd.0), region, true) == 0 {
                let _ = DeleteObject(region);
            }
        }
    }
}

/// ¿Está el puntero del ratón dentro de la ventana de la zona?
///
/// La webview deja de recibir eventos cuando el puntero sale de la ventana, así
/// que la pregunta se le hace al backend: él compara la posición real del
/// cursor con el rectángulo de la ventana.
#[tauri::command]
pub fn drop_zone_pointer_inside(zone: tauri::WebviewWindow, activation_area: Option<bool>) -> bool {
    if !ZONE_CURRENTLY_SHOWN.load(Ordering::Relaxed) {
        return false;
    }
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::POINT;
        use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
        let mut cursor = POINT::default();
        if unsafe { GetCursorPos(&mut cursor) }.is_err() {
            return false;
        }
        let Ok(position) = zone.outer_position() else {
            return false;
        };
        let Ok(size) = zone.outer_size() else {
            return false;
        };
        let height = if activation_area.unwrap_or(false) { size.height.max((12.0 * zone.scale_factor().unwrap_or(1.0)) as u32) } else { size.height };
        let left = position.x as i32;
        let top = position.y as i32;
        cursor.x >= left
            && cursor.x < left + size.width as i32
            && cursor.y >= top
            && cursor.y < top + height as i32
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Deja una nota en la consola: sirve para seguir el camino de un evento.
#[tauri::command]
pub fn vault_log(message: String) {
    println!("[Barra Synapse] {message}");
}

/// Comprobar la entrada existente; nunca convertir ni inyectar eventos del lápiz.
#[tauri::command]
pub fn native_drag_mouse_contact_active() -> bool {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
        let active = GetAsyncKeyState(VK_LBUTTON.0 as i32) < 0;
        println!("[Barra Synapse] Contacto de mouse disponible para arrastre con lápiz: {active}");
        active
    }
    #[cfg(not(windows))]
    { true }
}

/// Atajo global que abre la bóveda con lo que haya guardado.
pub const VAULT_SHORTCUT: &str = "Ctrl+Shift+U";

/// Evento que le pide a la ventana de la bóveda que se abra.
pub const VAULT_OPEN_EVENT: &str = "prisma:vault-open";

/// Evento que le pide a la ventana de la bóveda que se colapse al ocultarse.
pub const VAULT_HIDE_EVENT: &str = "prisma:vault-hide";

/// Preferencia del usuario: mostrar o no la barra superior Synapse.
static ZONE_USER_ENABLED: AtomicBool = AtomicBool::new(true);
/// Preferencia del usuario: ocultar automáticamente en juegos o apps en pantalla completa.
static ZONE_HIDE_IN_FULLSCREEN: AtomicBool = AtomicBool::new(true);
/// Estado actual detectado de pantalla completa en el monitor activo.
static ZONE_FULLSCREEN_ACTIVE: AtomicBool = AtomicBool::new(false);
/// Estado efectivo de visibilidad de la ventana `system_drop_zone`.
static ZONE_CURRENTLY_SHOWN: AtomicBool = AtomicBool::new(false);
/// Evita iniciar más de un hilo observador de pantalla completa.
static FULLSCREEN_WATCHER_STARTED: AtomicBool = AtomicBool::new(false);

pub(crate) fn should_zone_be_visible(
    user_enabled: bool,
    hide_in_fullscreen: bool,
    fullscreen_active: bool,
) -> bool {
    user_enabled && !(hide_in_fullscreen && fullscreen_active)
}

fn is_ignored_shell_class(class_name: &str) -> bool {
    matches!(
        class_name,
        "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "PrismaDesktopWallpaperHost"
    )
}

fn is_fullscreen_window_rect(
    window: (i32, i32, i32, i32),
    monitor: (i32, i32, i32, i32),
    is_zoomed: bool,
    has_caption: bool,
) -> bool {
    // Una ventana maximizada normal con barra de título no cuenta como pantalla completa,
    // incluso si la barra de tareas de Windows se oculta automáticamente.
    if is_zoomed && has_caption {
        return false;
    }
    if monitor.2 - monitor.0 <= 0 || monitor.3 - monitor.1 <= 0 {
        return false;
    }
    window.0 <= monitor.0 && window.1 <= monitor.1 && window.2 >= monitor.2 && window.3 >= monitor.3
}

fn zone_hwnd_raw(zone: &tauri::WebviewWindow) -> Option<isize> {
    #[cfg(windows)]
    {
        zone.hwnd().ok().map(|hwnd| hwnd.0 as isize)
    }
    #[cfg(not(windows))]
    {
        let _ = zone;
        None
    }
}

fn show_zone_no_activate(zone: &tauri::WebviewWindow) {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{
            SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW,
        };
        if let Ok(hwnd) = zone.hwnd() {
            unsafe {
                let _ = SetWindowPos(
                    windows::Win32::Foundation::HWND(hwnd.0),
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
        }
        let _ = zone.with_webview(|webview| unsafe {
            let _ = webview.controller().SetIsVisible(true);
        });
    }
    #[cfg(not(windows))]
    {
        let _ = zone.show();
    }
}

fn hide_zone(zone: &tauri::WebviewWindow) {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
        if let Ok(hwnd) = zone.hwnd() {
            unsafe {
                let _ = ShowWindow(windows::Win32::Foundation::HWND(hwnd.0), SW_HIDE);
            }
        }
        let _ = zone.with_webview(|webview| unsafe {
            let _ = webview.controller().SetIsVisible(false);
        });
    }
    #[cfg(not(windows))]
    {
        let _ = zone.hide();
    }
}

fn is_fullscreen_app_active(zone_hwnd_raw: Option<isize>) -> bool {
    #[cfg(windows)]
    unsafe {
        use std::ffi::c_void;
        use windows::Win32::Foundation::{BOOL, RECT};
        use windows::Win32::Graphics::Dwm::{
            DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
        };
        use windows::Win32::Graphics::Gdi::{
            GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
        };
        use windows::Win32::UI::Shell::{
            SHQueryUserNotificationState, QUNS_BUSY, QUNS_PRESENTATION_MODE,
            QUNS_RUNNING_D3D_FULL_SCREEN,
        };
        use windows::Win32::UI::WindowsAndMessaging::{
            GetClassNameW, GetDesktopWindow, GetForegroundWindow, GetShellWindow, GetWindowLongW,
            GetWindowRect, IsIconic, IsWindowVisible, IsZoomed, GWL_STYLE, WS_CAPTION, WS_CHILD,
        };

        let foreground = GetForegroundWindow();
        if let Some(own_hwnd) = zone_hwnd_raw {
            if !foreground.is_invalid() && foreground.0 as isize == own_hwnd {
                return false;
            }
        }

        let is_ignored_foreground = if foreground.is_invalid()
            || foreground == GetDesktopWindow()
            || foreground == GetShellWindow()
            || !IsWindowVisible(foreground).as_bool()
            || IsIconic(foreground).as_bool()
        {
            true
        } else {
            let mut name = [0u16; 128];
            let count = GetClassNameW(foreground, &mut name);
            let class_name = String::from_utf16_lossy(&name[..count.max(0) as usize]);
            is_ignored_shell_class(&class_name)
        };

        if let Ok(state) = SHQueryUserNotificationState() {
            if state == QUNS_RUNNING_D3D_FULL_SCREEN || state == QUNS_PRESENTATION_MODE {
                return true;
            }
            if state == QUNS_BUSY && !is_ignored_foreground {
                return true;
            }
        }

        if is_ignored_foreground {
            return false;
        }

        let mut cloaked: u32 = 0;
        if DwmGetWindowAttribute(
            foreground,
            DWMWA_CLOAKED,
            (&mut cloaked as *mut u32).cast::<c_void>(),
            std::mem::size_of::<u32>() as u32,
        )
        .is_ok()
            && cloaked != 0
        {
            return false;
        }

        let style = GetWindowLongW(foreground, GWL_STYLE) as u32;
        if (style & WS_CHILD.0) != 0 {
            return false;
        }
        let has_caption = (style & WS_CAPTION.0) == WS_CAPTION.0;
        let is_zoomed = IsZoomed(foreground).as_bool();

        let mut rect = RECT::default();
        if DwmGetWindowAttribute(
            foreground,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&mut rect as *mut RECT).cast::<c_void>(),
            std::mem::size_of::<RECT>() as u32,
        )
        .is_err()
            && GetWindowRect(foreground, &mut rect).is_err()
        {
            return false;
        }

        let mut monitor = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let hmonitor = MonitorFromWindow(foreground, MONITOR_DEFAULTTONEAREST);
        if hmonitor.is_invalid() || GetMonitorInfoW(hmonitor, &mut monitor) == BOOL(0) {
            return false;
        }

        is_fullscreen_window_rect(
            (rect.left, rect.top, rect.right, rect.bottom),
            (
                monitor.rcMonitor.left,
                monitor.rcMonitor.top,
                monitor.rcMonitor.right,
                monitor.rcMonitor.bottom,
            ),
            is_zoomed,
            has_caption,
        )
    }
    #[cfg(not(windows))]
    {
        let _ = zone_hwnd_raw;
        false
    }
}

fn apply_zone_visibility(app: &AppHandle, force: bool) {
    let desired = should_zone_be_visible(
        ZONE_USER_ENABLED.load(Ordering::Relaxed),
        ZONE_HIDE_IN_FULLSCREEN.load(Ordering::Relaxed),
        ZONE_FULLSCREEN_ACTIVE.load(Ordering::Relaxed),
    );
    let was_shown = ZONE_CURRENTLY_SHOWN.swap(desired, Ordering::Relaxed);
    if !force && desired == was_shown {
        return;
    }

    let Some(zone) = app.get_webview_window("system_drop_zone") else {
        return;
    };

    if desired {
        place(&zone, ZONE_COLLAPSED.0, ZONE_COLLAPSED.1, false);
        show_zone_no_activate(&zone);
    } else {
        ZONE_ACTIVE.store(false, Ordering::Relaxed);
        hide_zone(&zone);
        place(&zone, ZONE_COLLAPSED.0, ZONE_COLLAPSED.1, false);
        let _ = app.emit_to("system_drop_zone", VAULT_HIDE_EVENT, ());
    }
}

fn start_fullscreen_watcher(app: &AppHandle, zone_hwnd: Option<isize>) {
    if FULLSCREEN_WATCHER_STARTED.swap(true, Ordering::SeqCst) {
        return;
    }

    let app_handle = app.clone();
    let _ = std::thread::Builder::new()
        .name("synapse-fullscreen-watcher".into())
        .spawn(move || {
            loop {
                if app_handle.get_webview_window("system_drop_zone").is_none() {
                    break;
                }

                let user_enabled = ZONE_USER_ENABLED.load(Ordering::Relaxed);
                let hide_in_fullscreen = ZONE_HIDE_IN_FULLSCREEN.load(Ordering::Relaxed);

                if !user_enabled || !hide_in_fullscreen {
                    ZONE_FULLSCREEN_ACTIVE.store(false, Ordering::Relaxed);
                    std::thread::sleep(std::time::Duration::from_millis(500));
                    continue;
                }

                if ZONE_ACTIVE.load(Ordering::Relaxed) {
                    std::thread::sleep(std::time::Duration::from_millis(350));
                    continue;
                }

                let fullscreen = is_fullscreen_app_active(zone_hwnd);
                ZONE_FULLSCREEN_ACTIVE.store(fullscreen, Ordering::Relaxed);

                let desired = should_zone_be_visible(true, true, fullscreen);
                if desired != ZONE_CURRENTLY_SHOWN.load(Ordering::Relaxed) {
                    let app_main = app_handle.clone();
                    let _ = app_handle.run_on_main_thread(move || {
                        apply_zone_visibility(&app_main, false);
                    });
                }

                std::thread::sleep(std::time::Duration::from_millis(350));
            }
        });
}

/// Registra el atajo que abre la bóveda.
///
/// La bóveda no está visible en reposo: el atajo es la forma de llegar a los
/// elementos guardados sin dejar una franja en pantalla todo el tiempo.
pub fn apply_vault_shortcut(app: &tauri::AppHandle) {
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutEvent, ShortcutState};

    let global_shortcut = app.global_shortcut();
    let app_handle = app.clone();
    let handler = move |_app: &tauri::AppHandle,
                        _shortcut: &tauri_plugin_global_shortcut::Shortcut,
                        event: ShortcutEvent| {
        if event.state() == ShortcutState::Released {
            return;
        }
        let app = app_handle.clone();
        let _ = app_handle.run_on_main_thread(move || {
            if !ZONE_USER_ENABLED.load(Ordering::Relaxed) {
                return;
            }
            println!("[Barra Synapse] Atajo global '{VAULT_SHORTCUT}' pulsado");
            if let Some(zone) = app.get_webview_window("system_drop_zone") {
                ZONE_CURRENTLY_SHOWN.store(true, Ordering::Relaxed);
                show_zone_no_activate(&zone);
                let _ = zone.set_focus();
            }
            let _ = app.emit(VAULT_OPEN_EVENT, ());
        });
    };

    match global_shortcut.on_shortcut(VAULT_SHORTCUT, handler) {
        Ok(_) => println!("[Barra Synapse] Atajo global '{VAULT_SHORTCUT}' registrado"),
        Err(error) => eprintln!("[Barra Synapse] No se pudo registrar el atajo: {error}"),
    }
}

/// Deja la zona de recepción del sistema lista al arrancar.
///
/// La ventana vive por encima de todas las demás: sirve desde el Explorador de
/// archivos o cualquier aplicación, no solo desde dentro de Prisma.
pub fn place_at_startup(app: &AppHandle) {
    let Some(zone) = app.get_webview_window("system_drop_zone") else {
        return;
    };
    let _ = zone.set_always_on_top(true);
    place(&zone, ZONE_COLLAPSED.0, ZONE_COLLAPSED.1, false);
    let own_hwnd = zone_hwnd_raw(&zone);
    if ZONE_HIDE_IN_FULLSCREEN.load(Ordering::Relaxed) {
        ZONE_FULLSCREEN_ACTIVE.store(is_fullscreen_app_active(own_hwnd), Ordering::Relaxed);
    }
    apply_zone_visibility(app, true);
    start_fullscreen_watcher(app, own_hwnd);
}

/// Marca si hay un arrastre sobre la zona.
///
/// La ventana principal consulta esta bandera antes de procesar un soltado:
/// si la zona del sistema ya se quedó con el archivo, no lo añade dos veces.
#[tauri::command]
pub fn system_drop_zone_set_active(active: bool) {
    ZONE_ACTIVE.store(active, Ordering::Relaxed);
}

/// Fija el tamaño exacto de la ventana flotante.
///
/// La bóveda cambia de tamaño según cuántos elementos tenga: una muesca de
/// 80 × 3 px cuando está vacía y la estantería cuando hay algo que mostrar.
#[tauri::command]
pub fn system_drop_zone_set_size(
    app: AppHandle,
    width: i32,
    height: i32,
    background: Option<[u8; 4]>,
    focus: Option<bool>,
    orbital: Option<bool>,
) -> Result<(), String> {
    if !ZONE_CURRENTLY_SHOWN.load(Ordering::Relaxed) {
        return Ok(());
    }
    let Some(zone) = app.get_webview_window("system_drop_zone") else {
        return Ok(());
    };
    // Pintar tanto la ventana como WebView2 antes de exponer el área nueva.
    // El alpha permite fondo transparente en la franja de puntos de música y sólido al abrir.
    if let Some([red, green, blue, alpha]) = background {
        zone.set_background_color(Some(tauri::window::Color(red, green, blue, alpha)))
            .map_err(|error| format!("No se pudo aplicar el fondo de Synapse: {error}"))?;
    }
    place(
        &zone,
        width.clamp(100, 660),
        height.clamp(3, 420),
        orbital.unwrap_or(false),
    );
    // Al abrir por hover, Ctrl+V debe llegar a Synapse y no a la app anterior.
    // Durante un arrastre se conserva el foco del origen hasta soltar.
    if focus.unwrap_or(false) {
        zone.set_focus().map_err(|error| format!("No se pudo enfocar Synapse: {error}"))?;
        zone.as_ref().set_focus().map_err(|error| format!("No se pudo enfocar el contenido de Synapse: {error}"))?;
    }
    Ok(())
}

/// Muestra u oculta la zona de recepción del sistema.
#[tauri::command]
pub fn system_drop_zone_set_visible(app: AppHandle, visible: bool) -> Result<(), String> {
    ZONE_USER_ENABLED.store(visible, Ordering::Relaxed);
    if visible && ZONE_HIDE_IN_FULLSCREEN.load(Ordering::Relaxed) {
        let own_hwnd = app
            .get_webview_window("system_drop_zone")
            .as_ref()
            .and_then(zone_hwnd_raw);
        ZONE_FULLSCREEN_ACTIVE.store(is_fullscreen_app_active(own_hwnd), Ordering::Relaxed);
    }
    apply_zone_visibility(&app, false);
    Ok(())
}

/// Activa o desactiva el ocultamiento automático de la barra en aplicaciones a pantalla completa.
#[tauri::command]
pub fn system_drop_zone_set_hide_in_fullscreen(
    app: AppHandle,
    enabled: bool,
) -> Result<(), String> {
    ZONE_HIDE_IN_FULLSCREEN.store(enabled, Ordering::Relaxed);
    if enabled && ZONE_USER_ENABLED.load(Ordering::Relaxed) {
        let own_hwnd = app
            .get_webview_window("system_drop_zone")
            .as_ref()
            .and_then(zone_hwnd_raw);
        ZONE_FULLSCREEN_ACTIVE.store(is_fullscreen_app_active(own_hwnd), Ordering::Relaxed);
    } else {
        ZONE_FULLSCREEN_ACTIVE.store(false, Ordering::Relaxed);
    }
    apply_zone_visibility(&app, false);
    Ok(())
}

/// Detecta si alguna aplicación externa (Spotify, navegador, etc.) está reproduciendo audio/vídeo en Windows.
#[tauri::command]
pub async fn system_external_media_playing() -> bool {
    #[cfg(windows)]
    {
        tauri::async_runtime::spawn_blocking(|| {
            use windows::Media::Control::{
                GlobalSystemMediaTransportControlsSessionManager,
                GlobalSystemMediaTransportControlsSessionPlaybackStatus,
            };
            let Ok(op) = GlobalSystemMediaTransportControlsSessionManager::RequestAsync() else {
                return false;
            };
            let Ok(manager) = op.get() else {
                return false;
            };
            let Ok(sessions) = manager.GetSessions() else {
                return false;
            };
            let count = sessions.Size().unwrap_or(0);
            for i in 0..count {
                let Ok(session) = sessions.GetAt(i) else {
                    continue;
                };
                if let Ok(app_id) = session.SourceAppUserModelId() {
                    if app_id.to_string_lossy().to_ascii_lowercase().contains("prisma") {
                        continue;
                    }
                }
                if let Ok(info) = session.GetPlaybackInfo() {
                    if info.PlaybackStatus().ok()
                        == Some(GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
                    {
                        return true;
                    }
                }
            }
            false
        })
        .await
        .unwrap_or(false)
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Carpeta de destino por defecto: las descargas del usuario, en una subcarpeta.
#[tauri::command]
pub fn drop_zone_default_folder(app: AppHandle) -> Result<String, String> {
    if let Ok(downloads) = app.path().download_dir() {
        return Ok(downloads.join("Prisma").to_string_lossy().into_owned());
    }
    if let Ok(userprofile) = std::env::var("USERPROFILE") {
        return Ok(PathBuf::from(userprofile)
            .join("Downloads")
            .join("Prisma")
            .to_string_lossy()
            .into_owned());
    }
    Ok("Prisma".to_string())
}

/// Copia un archivo a la carpeta de destino, como haría una descarga.
///
/// Si el archivo ya existe se le añade un número entre paréntesis para no
/// pisar nada.
#[tauri::command]
pub fn drop_zone_copy_file(source_path: String, folder: String) -> Result<String, String> {
    let source = PathBuf::from(&source_path);
    let destination = PathBuf::from(&folder);
    let copied = copy_to_folder(&source, &destination)?;
    Ok(copied.to_string_lossy().into_owned())
}

/// Elementos guardados en la bóveda flotante.
#[tauri::command]
pub fn vault_list(state: tauri::State<'_, VaultState>) -> Vec<VaultItem> {
    state.list()
}

/// Añade un elemento a la bóveda (máximo tres, uno de ellos fijable).
#[tauri::command]
pub fn vault_add(
    state: tauri::State<'_, VaultState>,
    path: Option<String>,
    url: Option<String>,
) -> Vec<VaultItem> {
    state.add(path, url)
}

/// Quita un elemento de la bóveda.
#[tauri::command]
pub fn vault_remove(state: tauri::State<'_, VaultState>, id: String) -> Vec<VaultItem> {
    state.remove(&id)
}

/// Fija o desfija un elemento. Solo puede quedar uno fijado.
#[tauri::command]
pub fn vault_toggle_pin(state: tauri::State<'_, VaultState>, id: String) -> Result<Vec<VaultItem>, String> {
    state.toggle_pin(&id)
}

/// Lógica de copia, separada del comando para poder probarla sin Tauri.
pub fn copy_to_folder(source: &Path, folder: &Path) -> Result<PathBuf, String> {
    use std::io;
    if !source.is_file() { return Err("El archivo de origen no existe o es una carpeta".into()); }
    std::fs::create_dir_all(folder).map_err(|e| format!("No se pudo crear la carpeta: {e}"))?;
    let name = source.file_name().ok_or("El archivo no tiene nombre")?;
    let stem = source.file_stem().unwrap_or(name).to_string_lossy();
    let extension = source.extension().map(|value| value.to_string_lossy());
    for index in 0..10000 {
        let name = if index == 0 { name.to_string_lossy().into_owned() }
            else if let Some(extension) = &extension { format!("{stem} ({index}).{extension}") }
            else { format!("{stem} ({index})") };
        let target = folder.join(name);
        let mut output = match std::fs::OpenOptions::new().write(true).create_new(true).open(&target) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.to_string()),
        };
        let mut input = std::fs::File::open(source).map_err(|e| e.to_string())?;
        if let Err(error) = io::copy(&mut input, &mut output) {
            drop(output);
            let _ = std::fs::remove_file(&target);
            return Err(error.to_string());
        }
        return Ok(target);
    }
    Err("No se encontró un nombre libre para la copia".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copia_el_archivo_y_no_pisa_el_existente() {
        let temp = std::env::temp_dir().join("prisma-drop-zone-test");
        let _ = std::fs::remove_dir_all(&temp);
        let source_dir = temp.join("origen");
        let target_dir = temp.join("destino");
        std::fs::create_dir_all(&source_dir).unwrap();
        std::fs::create_dir_all(&target_dir).unwrap();

        let source = source_dir.join("imagen.png");
        std::fs::write(&source, b"contenido").unwrap();

        let first = copy_to_folder(&source, &target_dir).unwrap();
        assert_eq!(first.file_name().unwrap(), "imagen.png");

        // Un segundo archivo con el mismo nombre no pisa el anterior.
        let second = copy_to_folder(&source, &target_dir).unwrap();
        assert_eq!(second.file_name().unwrap(), "imagen (1).png");
        assert_eq!(std::fs::read(&first).unwrap(), b"contenido");

        let _ = std::fs::remove_dir_all(&temp);
    }

    #[test]
    fn la_carpeta_de_destino_se_crea_sin_falta() {
        let temp = std::env::temp_dir().join("prisma-drop-zone-nueva");
        let _ = std::fs::remove_dir_all(&temp);
        let source = temp.join("origen.txt");
        std::fs::create_dir_all(temp.join("origen")).unwrap();
        std::fs::write(&source, b"datos").unwrap();

        let target = temp.join("a").join("b");
        let copied = copy_to_folder(&source, &target).unwrap();
        assert!(copied.exists());
        assert!(target.exists());

        let _ = std::fs::remove_dir_all(&temp);
    }

    #[test]
    fn visibilidad_respeta_preferencia_usuario_y_pantalla_completa() {
        assert!(should_zone_be_visible(true, true, false));
        assert!(!should_zone_be_visible(true, true, true));
        assert!(should_zone_be_visible(true, false, true));
        assert!(should_zone_be_visible(true, false, false));
        assert!(!should_zone_be_visible(false, true, false));
        assert!(!should_zone_be_visible(false, true, true));
        assert!(!should_zone_be_visible(false, false, false));
        assert!(!should_zone_be_visible(false, false, true));
    }

    #[test]
    fn detecta_pantalla_completa_sin_bordes_y_evita_maximizadas_normales() {
        let primary = (0, 0, 1920, 1080);
        let secondary = (-1920, 0, 0, 1080);

        assert!(is_fullscreen_window_rect(primary, primary, false, false));
        assert!(is_fullscreen_window_rect((-4, -4, 1924, 1084), primary, false, false));
        assert!(is_fullscreen_window_rect(secondary, secondary, false, false));

        // Ventana maximizada normal (con barra de título), incluso con barra de tareas auto-ocultable.
        assert!(!is_fullscreen_window_rect(primary, primary, true, true));
        assert!(!is_fullscreen_window_rect((0, 0, 1920, 1032), primary, true, true));

        // Ventana flotante o monitor inválido.
        assert!(!is_fullscreen_window_rect((100, 100, 1200, 800), primary, false, false));
        assert!(!is_fullscreen_window_rect(primary, (0, 0, 0, 0), false, false));
    }

    #[test]
    fn ignora_clases_de_escritorio_y_barra_de_tareas() {
        assert!(is_ignored_shell_class("Progman"));
        assert!(is_ignored_shell_class("WorkerW"));
        assert!(is_ignored_shell_class("Shell_TrayWnd"));
        assert!(is_ignored_shell_class("Shell_SecondaryTrayWnd"));
        assert!(is_ignored_shell_class("PrismaDesktopWallpaperHost"));
        assert!(!is_ignored_shell_class("UnityWndClass"));
        assert!(!is_ignored_shell_class("Chrome_WidgetWin_1"));
    }
}
