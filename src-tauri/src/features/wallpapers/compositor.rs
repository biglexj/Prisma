//! Superficie transparente sobre el medio base y debajo de los iconos.
use tauri::{AppHandle, Manager};
use super::composition_settings::{LayerControls, LayerVisibility, ParallaxSettings, OverlayParticles, valid_scene, validate_controls, valid_color};

pub const COMPOSITOR_LABEL: &str = "wallpaper-compositor";
pub const COMPOSITOR_EVENT: &str = "prisma://compositor-config";

pub fn create_host(app: &AppHandle) -> Result<super::window::DesktopWallpaperWindow, String> {
    let (sender, receiver) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        let _ = sender.send(super::window::DesktopWallpaperWindow::create());
    }).map_err(|e| e.to_string())?;
    receiver.recv().map_err(|e| e.to_string())?
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompositorConfig {
    pub scenario: String,
    pub ambient: String,
    pub intensity: f32,
    pub audio_level: f32,
    pub paused: bool,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "no_particles")]
    pub particle: String,
    #[serde(default)]
    pub controls: std::collections::BTreeMap<String, LayerControls>,
    #[serde(default)]
    pub visibility: LayerVisibility,
    #[serde(default)]
    pub parallax: ParallaxSettings,
    #[serde(default = "no_particles")]
    pub dynamic: String,
    #[serde(default)]
    pub overlay: OverlayParticles,
    #[serde(default = "default_color")]
    pub ambient_color: String,
    #[serde(default = "default_color2")]
    pub ambient_color2: String,
    #[serde(default = "full_opacity")]
    pub ambient_opacity: f32,
}

fn no_particles() -> String { "none".into() }
fn default_color() -> String { "#00C9B9".into() }
fn default_color2() -> String { "#703ca5".into() }
fn full_opacity() -> f32 { 1.0 }

impl Default for CompositorConfig {
    fn default() -> Self {
        Self { scenario: "none".into(), ambient: "original".into(), intensity: 0.5,
            audio_level: 0.0, paused: false, enabled: false, particle: no_particles(),
            controls: Default::default(), visibility: Default::default(), parallax: Default::default(),
            dynamic:no_particles(), overlay:Default::default(), ambient_color:default_color(), ambient_color2:default_color2(), ambient_opacity:1.0 }
    }
}

impl CompositorConfig {
    pub fn migrate_layers(&mut self) {
        if self.overlay.color == "#b8efff" || self.overlay.color.eq_ignore_ascii_case("#691bde") {
            self.overlay.color = "#00C9B9".into();
        }
        if self.ambient_color == "#263b62" {
            self.ambient_color = "#00C9B9".into();
        }
        // La galería canónica elige un escenario. Evitar que perfiles de la UI
        // anterior sigan renderizando escenarios adicionales ocultos a la vez.
        if self.scenario != "none" { self.dynamic="none".into(); self.particle="none".into(); }
        else if self.dynamic != "none" { self.particle="none".into(); }
        let prefix=match super::composition_settings::scene_category(&self.scenario) {
            Some("dynamic") if self.dynamic=="none" => { self.dynamic=self.scenario.clone(); "dynamic:" },
            Some("particles") if self.particle=="none" => { self.particle=self.scenario.clone(); "particles:" },
            _=>return,
        };
        if let Some(value)=self.controls.remove(&format!("scene:{}",self.scenario)) {
            self.controls.insert(format!("{prefix}{}",self.scenario),value);
        }
        self.scenario="none".into();
    }
    pub fn validate(&self) -> Result<(), String> {
        if !valid_scene(&self.scenario) || !valid_scene(&self.particle) || !valid_scene(&self.dynamic) {
            return Err("Escenario no disponible en esta entrega".into());
        }
        if !["original", "violet", "warm", "bio", "deep", "stars", "solid", "gradient"].contains(&self.ambient.as_str()) {
            return Err("Ambiente no disponible".into());
        }
        if !self.intensity.is_finite() || !(0.0..=1.0).contains(&self.intensity) {
            return Err("La intensidad debe estar entre 0 y 1".into());
        }
        validate_controls(&self.controls)?;
        self.overlay.validate()?;
        if !valid_color(&self.ambient_color) || !valid_color(&self.ambient_color2)
            || !self.ambient_opacity.is_finite() || !(0.0..=1.0).contains(&self.ambient_opacity) { return Err("Color de ambiente no válido".into()); }
        if !self.parallax.strength.is_finite() || !(0.0..=2.0).contains(&self.parallax.strength) {
            return Err("Intensidad de parallax fuera de rango".into());
        }
        Ok(())
    }

    pub fn has_layers(&self) -> bool {
        (self.visibility.ambient && self.ambient!="original") || (self.visibility.dynamic && self.dynamic!="none")
            || (self.visibility.scenario && self.scenario!="none") || (self.visibility.particles && self.particle!="none")
            || self.overlay.enabled || self.parallax.enabled
    }
}

pub fn raise(app:&AppHandle) {
    let handle=app.clone();
    let _=app.run_on_main_thread(move||{
        #[cfg(windows)]
        if let Some(window)=handle.get_webview_window(COMPOSITOR_LABEL) {
            if let Ok(raw)=window.hwnd() {
                use windows::Win32::{Foundation::HWND,UI::WindowsAndMessaging::{SetWindowPos,HWND_TOP,SWP_NOMOVE,SWP_NOSIZE,SWP_NOACTIVATE}};
                let _=unsafe{SetWindowPos(HWND(raw.0 as *mut _),HWND_TOP,0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE)};
            }
        }
    });
}

/// Inicializa la opacidad global sin sustituir el alfa por píxel del contenido web.
#[cfg(windows)]
fn initialize_overlay_opacity(hwnd: windows::Win32::Foundation::HWND) -> Result<(),String> {
    use windows::Win32::{Foundation::COLORREF,UI::WindowsAndMessaging::{
        SetLayeredWindowAttributes,GetLayeredWindowAttributes,LWA_ALPHA,LAYERED_WINDOW_ATTRIBUTES_FLAGS,
    }};
    unsafe {
        // ignore_cursor_events añade WS_EX_LAYERED. Sin inicializar su alfa,
        // Windows puede marcar la ventana visible y no componer ningún píxel.
        #[cfg(debug_assertions)] {
            let mut alpha=0u8; let mut flags=LAYERED_WINDOW_ATTRIBUTES_FLAGS(0);
            let before=GetLayeredWindowAttributes(hwnd,None,Some(&mut alpha),Some(&mut flags));
            eprintln!("[Fondos Vivos] Alfa de capa antes: {:?}, alpha={alpha}",before);
        }
        SetLayeredWindowAttributes(hwnd,COLORREF(0),255,LWA_ALPHA).map_err(|e|format!("No se pudo inicializar la opacidad del compositor: {e}"))?;
        let mut alpha=0u8; let mut flags=LAYERED_WINDOW_ATTRIBUTES_FLAGS(0);
        GetLayeredWindowAttributes(hwnd,None,Some(&mut alpha),Some(&mut flags)).map_err(|e|e.to_string())?;
        if alpha!=255 || flags.0 & LWA_ALPHA.0==0 { return Err("La superficie de efectos tiene opacidad nativa inválida".into()); }
        #[cfg(debug_assertions)] eprintln!("[Fondos Vivos] Alfa de capa inicializada: {alpha}");
    }
    Ok(())
}

#[cfg(windows)]
fn apply_compositor_bounds(
    window: &tauri::WebviewWindow,
    width: u32,
    height: u32,
) -> Result<(), String> {
    use windows::{
        core::w,
        Win32::{
            Foundation::{HWND, RECT},
            UI::WindowsAndMessaging::{
                FindWindowExW, GetClientRect, SetWindowPos, HWND_TOP, SWP_FRAMECHANGED,
                SWP_NOACTIVATE, SWP_NOZORDER, SWP_SHOWWINDOW,
            },
        },
    };
    let _dpi = super::window::PerMonitorDpiGuard::enter();
    let w = width.max(1) as i32;
    let h = height.max(1) as i32;
    let raw = window.hwnd().map_err(|e| e.to_string())?;
    let hwnd = HWND(raw.0 as *mut std::ffi::c_void);
    unsafe {
        SetWindowPos(
            hwnd,
            HWND_TOP,
            0,
            0,
            w,
            h,
            SWP_SHOWWINDOW | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        )
        .map_err(|e| e.to_string())?;
        if let Ok(wry_hwnd) = FindWindowExW(hwnd, HWND::default(), w!("WRY_WEBVIEW"), None) {
            if !wry_hwnd.is_invalid() {
                let mut wry_rect = RECT::default();
                let matches = GetClientRect(wry_hwnd, &mut wry_rect).is_ok()
                    && super::window::client_size_matches(
                        (
                            wry_rect.right - wry_rect.left,
                            wry_rect.bottom - wry_rect.top,
                        ),
                        w,
                        h,
                    );
                if !matches {
                    let _ = SetWindowPos(
                        wry_hwnd,
                        HWND::default(),
                        0,
                        0,
                        w,
                        h,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
            }
        }
    }
    window
        .with_webview(move |webview| unsafe {
            let controller = webview.controller();
            let mut bounds = Default::default();
            if controller.Bounds(&mut bounds).is_ok() {
                bounds.left = 0;
                bounds.top = 0;
                bounds.right = w;
                bounds.bottom = h;
                let _ = controller.SetBounds(bounds);
            }
            let _ = controller.NotifyParentWindowPositionChanged();
        })
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Debe ejecutarse en el hilo UI.
pub fn resize_on_main_thread(app: &AppHandle, width: u32, height: u32) {
    #[cfg(windows)]
    if let Some(window) = app.get_webview_window(COMPOSITOR_LABEL) {
        let _ = apply_compositor_bounds(&window, width, height);
    }
    #[cfg(not(windows))]
    let _ = (app, width, height);
}

pub fn resize(app: &AppHandle, width: u32, height: u32) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || resize_on_main_thread(&handle, width, height));
}

/// Comprobación de solo lectura sobre el HWND en caché del compositor.
/// No consulta `WebviewWindow::hwnd()` para no despachar al hilo UI mientras
/// el monitor mantiene el mutex de estado (evita interbloqueo AB-BA).
pub fn needs_resize_hwnd(compositor_hwnd: isize, width: u32, height: u32) -> bool {
    #[cfg(windows)]
    {
        use windows::{
            core::w,
            Win32::{
                Foundation::{HWND, RECT},
                UI::WindowsAndMessaging::{FindWindowExW, GetClientRect, IsWindow},
            },
        };
        if compositor_hwnd == 0 {
            return false;
        }
        let _dpi = super::window::PerMonitorDpiGuard::enter();
        let hwnd = HWND(compositor_hwnd as *mut std::ffi::c_void);
        let w = width.max(1) as i32;
        let h = height.max(1) as i32;
        unsafe {
            if !IsWindow(hwnd).as_bool() {
                return false;
            }
            let mut rect = RECT::default();
            if GetClientRect(hwnd, &mut rect).is_err()
                || !super::window::client_size_matches(
                    (rect.right - rect.left, rect.bottom - rect.top),
                    w,
                    h,
                )
            {
                return true;
            }
            if let Ok(wry_hwnd) = FindWindowExW(hwnd, HWND::default(), w!("WRY_WEBVIEW"), None) {
                if !wry_hwnd.is_invalid() {
                    let mut wry_rect = RECT::default();
                    if GetClientRect(wry_hwnd, &mut wry_rect).is_err()
                        || !super::window::client_size_matches(
                            (
                                wry_rect.right - wry_rect.left,
                                wry_rect.bottom - wry_rect.top,
                            ),
                            w,
                            h,
                        )
                    {
                        return true;
                    }
                    if let Ok(chrome_hwnd) =
                        FindWindowExW(wry_hwnd, HWND::default(), w!("Chrome_WidgetWin_0"), None)
                    {
                        if !chrome_hwnd.is_invalid() {
                            let mut chrome_rect = RECT::default();
                            if GetClientRect(chrome_hwnd, &mut chrome_rect).is_err()
                                || !super::window::client_size_matches(
                                    (
                                        chrome_rect.right - chrome_rect.left,
                                        chrome_rect.bottom - chrome_rect.top,
                                    ),
                                    w,
                                    h,
                                )
                            {
                                return true;
                            }
                        }
                    }
                }
            }
        }
        false
    }
    #[cfg(not(windows))]
    {
        let _ = (compositor_hwnd, width, height);
        false
    }
}

// Se llama desde spawn_blocking. Crear y alojar el webview corresponde al hilo UI;
// un comando síncrono que espere ese mismo hilo produciría un interbloqueo.
#[cfg(windows)]
pub fn create(app: &AppHandle, parent: isize, width: u32, height: u32) -> Result<isize, String> {
    let handle = app.clone();
    let (sender, receiver) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        use tauri::{WebviewUrl, WebviewWindowBuilder};
        use windows::Win32::{Foundation::HWND, UI::WindowsAndMessaging::{
            GetWindowLongPtrW, SetParent, SetWindowLongPtrW, GWL_STYLE, WS_CHILD, WS_POPUP,
        }};
        let result = (|| -> Result<isize, String> {
            let _dpi = super::window::PerMonitorDpiGuard::enter();
            let window = if let Some(existing) = handle.get_webview_window(COMPOSITOR_LABEL) {
                existing
            } else {
                WebviewWindowBuilder::new(&handle, COMPOSITOR_LABEL, WebviewUrl::App("compositor.html".into()))
                    .title("Prisma · Fondos Aurora").decorations(false).transparent(true)
                    .shadow(false).resizable(false).skip_taskbar(true).focused(false)
                    .focusable(false).visible(false).build().map_err(|e| e.to_string())?
            };
            window.set_ignore_cursor_events(true).map_err(|e| e.to_string())?;
            // Los métodos Tauri actualizan estilos: ejecutarlos antes del alojamiento nativo.
            window.show().map_err(|e| e.to_string())?;
            window.as_ref().show().map_err(|e| e.to_string())?;
            let raw = window.hwnd().map_err(|e| e.to_string())?;
            let hwnd = HWND(raw.0 as *mut std::ffi::c_void);
            unsafe {
                let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
                SetWindowLongPtrW(hwnd, GWL_STYLE, (style & !(WS_POPUP.0 as isize)) | WS_CHILD.0 as isize);
                SetParent(hwnd, HWND(parent as *mut std::ffi::c_void)).map_err(|e| e.to_string())?;
                initialize_overlay_opacity(hwnd)?;
            }
            apply_compositor_bounds(&window, width, height)?;
            #[cfg(debug_assertions)]
            window.with_webview(|webview| unsafe {
                let mut visible = Default::default();
                if webview.controller().IsVisible(&mut visible).is_ok() {
                    eprintln!("[Fondos Vivos] Superficie WebView2 visible: {}", visible.as_bool());
                }
            }).map_err(|e| e.to_string())?;
            Ok(raw.0 as isize)
        })();
        if result.is_err() { destroy(&handle); }
        let _ = sender.send(result);
    }).map_err(|e| e.to_string())?;
    receiver.recv().map_err(|e| e.to_string())?
}

#[cfg(not(windows))]
pub fn create(_: &AppHandle, _: isize, _: u32, _: u32) -> Result<isize, String> {
    Err("La composición de escritorio requiere Windows".into())
}

pub fn push_config(app: &AppHandle, config: &CompositorConfig) {
    use tauri::Emitter;
    let _ = app.emit_to(COMPOSITOR_LABEL, COMPOSITOR_EVENT, config);
}

pub fn destroy(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(COMPOSITOR_LABEL) {
        let _ = window.destroy();
    }
}

pub fn request_destroy(app: &AppHandle) -> Result<Option<isize>, String> {
    if let Some(window) = app.get_webview_window(COMPOSITOR_LABEL) {
        #[cfg(windows)]
        let hwnd = window.hwnd().map_err(|e| e.to_string())?;
        window.destroy().map_err(|e| e.to_string())?;
        #[cfg(windows)]
        return Ok(Some(hwnd.0 as isize));
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(windows)]
    #[test]
    fn click_through_layer_needs_native_opacity_initialization() {
        use windows::{core::w,Win32::{Foundation::HWND,UI::WindowsAndMessaging::{
            CreateWindowExW,DestroyWindow,GetLayeredWindowAttributes,LAYERED_WINDOW_ATTRIBUTES_FLAGS,
            WS_EX_LAYERED,WS_EX_TRANSPARENT,WS_EX_NOACTIVATE,WS_CHILD,WS_VISIBLE,WS_POPUP,LWA_ALPHA,
            GetWindowLongPtrW,SetWindowLongPtrW,SetParent,GWL_STYLE,
        }}};
        let _guard=super::super::HOST_WINDOW_LOCK.lock().unwrap_or_else(|e|e.into_inner());
        let host=super::super::window::DesktopWallpaperWindow::create().unwrap();
        let _dpi=super::super::window::PerMonitorDpiGuard::enter();
        let child=unsafe{CreateWindowExW(WS_EX_LAYERED|WS_EX_TRANSPARENT|WS_EX_NOACTIVATE,w!("STATIC"),w!("Prisma overlay test"),
            WS_POPUP|WS_VISIBLE,0,0,4,4,None,None,None,None)}.unwrap();
        let result=||{
            // Mismo orden que Tauri: ventana superior, después convertir en hija.
            unsafe {
                let style=GetWindowLongPtrW(child,GWL_STYLE);
                SetWindowLongPtrW(child,GWL_STYLE,(style & !(WS_POPUP.0 as isize))|WS_CHILD.0 as isize);
                SetParent(child,HWND(host.host_handle() as *mut _)).unwrap();
            }
            let mut alpha=0u8;let mut flags=LAYERED_WINDOW_ATTRIBUTES_FLAGS(0);
            assert!(unsafe{GetLayeredWindowAttributes(child,None,Some(&mut alpha),Some(&mut flags))}.is_err());
            initialize_overlay_opacity(child).unwrap();
            unsafe{GetLayeredWindowAttributes(child,None,Some(&mut alpha),Some(&mut flags))}.unwrap();
            assert_eq!(alpha,255);assert_ne!(flags.0 & LWA_ALPHA.0,0);
        };
        let outcome=std::panic::catch_unwind(result);
        assert!(needs_resize_hwnd(child.0 as isize, 1920, 1080));
        assert!(!needs_resize_hwnd(child.0 as isize, 4, 4));
        assert!(!needs_resize_hwnd(0, 1920, 1080));
        let _=unsafe{DestroyWindow(child)};
        outcome.unwrap();
    }

    #[test]
    fn config_rejects_unknown_scenes_and_invalid_intensity() {
        let mut config = CompositorConfig::default();
        assert!(config.validate().is_ok());
        config.scenario = "../../scene".into();
        assert!(config.validate().is_err());
        config.scenario = "none".into();
        config.intensity = f32::NAN;
        assert!(config.validate().is_err());
    }
    #[test]
    fn config_uses_frontend_camel_case_contract() {
        let json = serde_json::to_value(CompositorConfig::default()).unwrap();
        assert!(json.get("audioLevel").is_some());
        assert!(json.get("audio_level").is_none());
    }

    #[test]
    fn selection_persists_without_restoring_runtime_flags() {
        use crate::features::wallpapers::WallpaperController;
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("prisma-compositor-{stamp}"));
        let controller = WallpaperController::new(root.clone());
        let mut config = CompositorConfig::default();
        config.scenario = "borealis".into();
        config.ambient = "bio".into();
        config.enabled = true;
        config.paused = true;
        config.audio_level = 0.8;
        controller.set_compositor_config(config).unwrap();
        let restored = WallpaperController::new(root).compositor_config().unwrap();
        assert_eq!(restored.scenario, "none");
        assert_eq!(restored.dynamic, "borealis");
        assert_eq!(restored.ambient, "bio");
        assert!(!restored.enabled);
        assert!(!restored.paused);
        assert_eq!(restored.audio_level, 0.0);
    }

    #[test]
    fn layer_parameters_are_validated_and_round_trip_independently() {
        let mut config = CompositorConfig::default();
        config.scenario = "gargantua".into();
        config.particle = "nebula".into();
        let mut scene = LayerControls::default();
        scene.speed = 1.8;
        let mut particles = LayerControls::default();
        particles.speed = 0.2;
        particles.paused = true;
        config.controls.insert("scene:gargantua".into(), scene);
        config.controls.insert("particles:nebula".into(), particles);
        config.parallax.enabled = true;
        assert!(config.validate().is_ok());
        let restored: CompositorConfig = serde_json::from_str(&serde_json::to_string(&config).unwrap()).unwrap();
        assert_eq!(restored.controls["scene:gargantua"].speed, 1.8);
        assert_eq!(restored.controls["particles:nebula"].speed, 0.2);
        assert!(restored.controls["particles:nebula"].paused);
        config.controls.get_mut("scene:gargantua").unwrap().zoom = f32::INFINITY;
        assert!(config.validate().is_err());
    }

    #[test]
    fn legacy_composition_loads_with_independent_layers_enabled() {
        let old = r#"{"scenario":"cybercity","ambient":"original","intensity":0.5,"audioLevel":0,"paused":false}"#;
        let config: CompositorConfig = serde_json::from_str(old).unwrap();
        assert!(config.validate().is_ok());
        assert_eq!(config.particle, "none");
        assert!(config.visibility.scenario);
        assert!(!config.parallax.enabled);
    }

    #[test]
    fn legacy_scene_moves_to_its_own_layer_with_saved_controls() {
        let mut config=CompositorConfig::default();
        config.scenario="nebula".into();
        let mut controls=LayerControls::default();controls.speed=1.7;
        config.controls.insert("scene:nebula".into(),controls);
        config.migrate_layers();
        assert_eq!(config.scenario,"none");
        assert_eq!(config.particle,"nebula");
        assert_eq!(config.controls["particles:nebula"].speed,1.7);
        config.migrate_layers();
        assert_eq!(config.particle,"nebula");
    }

    #[test]
    fn old_multi_scenario_profile_keeps_the_visible_selection_only() {
        let mut config=CompositorConfig::default();
        config.scenario="gargantua".into();config.dynamic="borealis".into();config.particle="nebula".into();
        config.migrate_layers();
        assert_eq!(config.scenario,"gargantua");assert_eq!(config.dynamic,"none");assert_eq!(config.particle,"none");
    }

    #[test]
    fn ambient_and_overlay_are_valid_without_a_scenario() {
        let mut config=CompositorConfig::default();
        assert!(!config.has_layers());
        config.ambient="solid".into();config.ambient_opacity=0.5;
        assert!(config.has_layers());assert!(config.validate().is_ok());
        config.ambient="original".into();config.overlay.enabled=true;
        assert!(config.has_layers());assert!(config.validate().is_ok());
        config.overlay.shape="invalid".into();assert!(config.validate().is_err());
        config.overlay.shape="snow".into();config.ambient_color="url(...)".into();
        assert!(config.validate().is_err());
    }
}
