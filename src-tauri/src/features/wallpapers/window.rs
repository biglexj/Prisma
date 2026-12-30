#[cfg(windows)]
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
#[cfg(windows)]
use windows::{
    core::{w, PCWSTR},
    Win32::{
        Foundation::{BOOL, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
        Graphics::Gdi::{
            ClientToScreen, EnumDisplayMonitors, GetMonitorInfoW, HBRUSH, HDC, HMONITOR,
            MONITORINFO,
        },
        System::{
            LibraryLoader::GetModuleHandleW,
            Threading::GetCurrentThreadId,
        },
        UI::{
            HiDpi::GetDpiForWindow,
            WindowsAndMessaging::{
                CreateWindowExW, DefWindowProcW, DestroyWindow, EnumChildWindows, EnumWindows,
                FindWindowExW, FindWindowW, GetClassNameW, GetClientRect, GetParent,
                GetSystemMetrics, GetWindowRect, GetWindowThreadProcessId, IsWindow,
                RegisterClassW, SendMessageTimeoutW, SetParent, SetWindowPos, ShowWindow,
                CS_HREDRAW, CS_VREDRAW, SMTO_ABORTIFHUNG, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN,
                SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SWP_ASYNCWINDOWPOS, SWP_FRAMECHANGED,
                SWP_NOACTIVATE, SWP_NOZORDER, SWP_SHOWWINDOW, SW_HIDE, SW_SHOW, WINDOW_EX_STYLE,
                WNDCLASSW, WS_CHILD, WS_CLIPCHILDREN, WS_CLIPSIBLINGS, WS_EX_NOACTIVATE,
                WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_VISIBLE,
            },
        },
    },
};

static CLASS_REGISTERED: AtomicBool = AtomicBool::new(false);
const WALLPAPER_CLASS_NAME: PCWSTR = w!("PrismaDesktopWallpaperHost");

#[cfg(windows)]
pub(crate) struct PerMonitorDpiGuard {
    previous: windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT,
}

#[cfg(windows)]
impl PerMonitorDpiGuard {
    pub(crate) fn enter() -> Self {
        use windows::Win32::UI::HiDpi::{
            SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
        };
        let previous = unsafe {
            SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)
        };
        Self { previous }
    }
}

#[cfg(windows)]
impl Drop for PerMonitorDpiGuard {
    fn drop(&mut self) {
        use windows::Win32::UI::HiDpi::{
            SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT,
        };
        if self.previous != DPI_AWARENESS_CONTEXT::default() {
            unsafe {
                let _ = SetThreadDpiAwarenessContext(self.previous);
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenGeometry {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

pub(crate) fn union_rects(rects: &[(i32, i32, i32, i32)]) -> Option<ScreenGeometry> {
    let mut bounds: Option<(i32, i32, i32, i32)> = None;
    for &(left, top, right, bottom) in rects {
        if right <= left || bottom <= top {
            continue;
        }
        bounds = Some(match bounds {
            Some((min_x, min_y, max_x, max_y)) => (
                min_x.min(left),
                min_y.min(top),
                max_x.max(right),
                max_y.max(bottom),
            ),
            None => (left, top, right, bottom),
        });
    }
    bounds.map(|(min_x, min_y, max_x, max_y)| ScreenGeometry {
        x: min_x,
        y: min_y,
        width: max_x - min_x,
        height: max_y - min_y,
    })
}

pub(crate) fn compute_child_bounds(
    virtual_screen: ScreenGeometry,
    parent_client_origin: Option<(i32, i32)>,
) -> ScreenGeometry {
    let (ox, oy) = parent_client_origin.unwrap_or((0, 0));
    let x = if parent_client_origin.is_some() {
        virtual_screen.x - ox
    } else {
        0
    };
    let y = if parent_client_origin.is_some() {
        virtual_screen.y - oy
    } else {
        0
    };
    ScreenGeometry {
        x,
        y,
        width: virtual_screen.width.max(1),
        height: virtual_screen.height.max(1),
    }
}

pub(crate) fn rect_matches_geometry(rect: (i32, i32, i32, i32), geo: ScreenGeometry) -> bool {
    rect == (geo.x, geo.y, geo.x + geo.width, geo.y + geo.height)
}

pub(crate) fn client_size_matches(size: (i32, i32), width: i32, height: i32) -> bool {
    size == (width.max(1), height.max(1))
}

impl ScreenGeometry {
    pub fn current() -> Self {
        #[cfg(windows)]
        unsafe {
            let _dpi = PerMonitorDpiGuard::enter();
            let mut rects: Vec<(i32, i32, i32, i32)> = Vec::new();
            let _ = EnumDisplayMonitors(
                HDC::default(),
                None,
                Some(enum_monitor_rects),
                LPARAM(&mut rects as *mut _ as isize),
            );
            if let Some(geo) = union_rects(&rects) {
                return geo;
            }

            let x = GetSystemMetrics(SM_XVIRTUALSCREEN);
            let y = GetSystemMetrics(SM_YVIRTUALSCREEN);
            let width = GetSystemMetrics(SM_CXVIRTUALSCREEN);
            let height = GetSystemMetrics(SM_CYVIRTUALSCREEN);
            Self {
                x,
                y,
                width: if width > 0 { width } else { 1920 },
                height: if height > 0 { height } else { 1080 },
            }
        }
        #[cfg(not(windows))]
        Self {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        }
    }
}

#[cfg(windows)]
unsafe extern "system" fn enum_monitor_rects(
    monitor: HMONITOR,
    _hdc: HDC,
    _clip: *mut RECT,
    lparam: LPARAM,
) -> BOOL {
    unsafe {
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut info).as_bool() {
            let rects = &mut *(lparam.0 as *mut Vec<(i32, i32, i32, i32)>);
            let rc = info.rcMonitor;
            rects.push((rc.left, rc.top, rc.right, rc.bottom));
        }
        BOOL(1)
    }
}

#[allow(dead_code)]
pub struct DesktopWallpaperWindow {
    #[cfg(windows)]
    pub hwnd: HWND,
    #[cfg(windows)]
    parent_hwnd: AtomicIsize,
}

unsafe impl Send for DesktopWallpaperWindow {}
unsafe impl Sync for DesktopWallpaperWindow {}

impl DesktopWallpaperWindow {
    #[cfg(windows)]
    fn parent_hwnd(&self) -> HWND {
        HWND(self.parent_hwnd.load(Ordering::Acquire) as *mut _)
    }

    /// Se ejecuta en el hilo que crea las superficies de la aplicación.
    pub fn destroy_for_handoff(mut self) -> bool {
        #[cfg(windows)]
        unsafe {
            if self.hwnd.is_invalid() || !IsWindow(self.hwnd).as_bool() { return true; }
            if DestroyWindow(self.hwnd).is_err() { return false; }
            self.hwnd = HWND::default();
        }
        true
    }
    #[cfg(windows)]
    pub fn create() -> Result<Self, String> {
        let _dpi = PerMonitorDpiGuard::enter();
        let parent = unsafe { find_or_spawn_desktop_host() }
            .ok_or_else(|| "No se encontró el contenedor de fondo del escritorio de Windows (WorkerW / Progman)".to_string())?;

        unsafe { register_window_class()? };

        let geo = ScreenGeometry::current();
        unsafe { ensure_worker_covers_screen(parent, geo) };
        let bounds = unsafe { child_bounds_for_parent(parent, geo) };
        let hinstance = unsafe { GetModuleHandleW(None) }.map_err(|e| e.to_string())?;

        let style = WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS | WS_CLIPCHILDREN;
        let ex_style = WINDOW_EX_STYLE(
            WS_EX_NOREDIRECTIONBITMAP.0 | WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0,
        );

        let hwnd = unsafe {
            CreateWindowExW(
                ex_style,
                WALLPAPER_CLASS_NAME,
                w!("PrismaWallpaperHost"),
                style,
                bounds.x,
                bounds.y,
                bounds.width,
                bounds.height,
                parent,
                None,
                hinstance,
                None,
            )
        }
        .map_err(|e| format!("Error al crear la ventana de fondo: {e}"))?;

        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetWindowPos(
                hwnd,
                HWND::default(),
                bounds.x,
                bounds.y,
                bounds.width,
                bounds.height,
                SWP_SHOWWINDOW,
            );
            let _ = windows::Win32::UI::WindowsAndMessaging::BringWindowToTop(hwnd);
        }

        Ok(Self {
            hwnd,
            parent_hwnd: AtomicIsize::new(parent.0 as isize),
        })
    }

    #[cfg(not(windows))]
    pub fn create() -> Result<Self, String> {
        Err("Los fondos de escritorio vivos solo están soportados en Windows".to_string())
    }

    pub fn raw_handle(&self) -> i64 {
        #[cfg(windows)]
        {
            self.hwnd.0 as i64
        }
        #[cfg(not(windows))]
        0
    }

    /// Identificador del HWND del contenedor como entero opaco.
    /// Sirve para colgar ventanas hijas encima de la capa de vídeo, como la
    /// superficie web de la composición. Se devuelve como entero para no
    /// arrastrar el crate `windows` (solo disponible en Windows) a las firmas
    /// compartidas entre plataformas.
    pub fn host_handle(&self) -> isize {
        #[cfg(windows)]
        {
            self.hwnd.0 as isize
        }
        #[cfg(not(windows))]
        0
    }

    pub fn current_dpi(&self) -> u32 {
        #[cfg(windows)]
        unsafe {
            let _dpi = PerMonitorDpiGuard::enter();
            if self.hwnd.is_invalid() || !IsWindow(self.hwnd).as_bool() {
                return 0;
            }
            GetDpiForWindow(self.hwnd)
        }
        #[cfg(not(windows))]
        96
    }

    /// Comprobación ligera de solo lectura para detectar desajustes tras
    /// clonar, agregar, cambiar resolución o reconectar pantallas.
    pub fn needs_sync(&self, target: ScreenGeometry) -> bool {
        #[cfg(windows)]
        unsafe {
            let _dpi = PerMonitorDpiGuard::enter();
            if self.hwnd.is_invalid() || !IsWindow(self.hwnd).as_bool() {
                return false;
            }
            let mut host_rect = RECT::default();
            if GetWindowRect(self.hwnd, &mut host_rect).is_err()
                || !rect_matches_geometry(
                    (host_rect.left, host_rect.top, host_rect.right, host_rect.bottom),
                    target,
                )
            {
                return true;
            }
            let actual_parent = GetParent(self.hwnd).ok().unwrap_or_default();
            let stored_parent = self.parent_hwnd();
            if actual_parent.is_invalid() || actual_parent != stored_parent {
                return true;
            }
            if let Some(worker) = find_existing_desktop_host() {
                if worker != stored_parent {
                    return true;
                }
            }
            if window_class_name(stored_parent) == "WorkerW" {
                let mut parent_rect = RECT::default();
                if GetWindowRect(stored_parent, &mut parent_rect).is_err()
                    || !rect_matches_geometry(
                        (
                            parent_rect.left,
                            parent_rect.top,
                            parent_rect.right,
                            parent_rect.bottom,
                        ),
                        target,
                    )
                {
                    return true;
                }
            }
            if let Ok(mpv_hwnd) = FindWindowExW(self.hwnd, HWND::default(), w!("mpv"), None) {
                if !mpv_hwnd.is_invalid() {
                    let mut mpv_client = RECT::default();
                    if GetClientRect(mpv_hwnd, &mut mpv_client).is_err()
                        || !client_size_matches(
                            (
                                mpv_client.right - mpv_client.left,
                                mpv_client.bottom - mpv_client.top,
                            ),
                            target.width,
                            target.height,
                        )
                    {
                        return true;
                    }
                }
            }
            false
        }
        #[cfg(not(windows))]
        {
            let _ = target;
            false
        }
    }

    pub fn sync_to_desktop(&self) -> Option<ScreenGeometry> {
        #[cfg(windows)]
        unsafe {
            let _dpi = PerMonitorDpiGuard::enter();
            if self.hwnd.is_invalid() || !IsWindow(self.hwnd).as_bool() {
                return None;
            }
            let geo = ScreenGeometry::current();
            let mut parent = self.parent_hwnd();
            let actual_parent = GetParent(self.hwnd).ok().unwrap_or_default();
            let desired_worker = find_existing_desktop_host();
            let mut reparented = false;

            if parent.is_invalid()
                || !IsWindow(parent).as_bool()
                || actual_parent != parent
                || desired_worker.is_some_and(|worker| worker != parent)
            {
                if let Some(new_parent) = desired_worker.or_else(|| find_or_spawn_desktop_host()) {
                    if new_parent != actual_parent {
                        if SetParent(self.hwnd, new_parent).is_ok() {
                            reparented = true;
                        }
                    }
                    parent = new_parent;
                    self.parent_hwnd.store(parent.0 as isize, Ordering::Release);
                }
            }

            ensure_worker_covers_screen(parent, geo);
            let bounds = child_bounds_for_parent(parent, geo);

            let mut host_rect = RECT::default();
            let host_matches = GetWindowRect(self.hwnd, &mut host_rect).is_ok()
                && rect_matches_geometry(
                    (host_rect.left, host_rect.top, host_rect.right, host_rect.bottom),
                    geo,
                );
            if reparented || !host_matches {
                let mut flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED;
                if GetWindowThreadProcessId(self.hwnd, None) != GetCurrentThreadId() {
                    flags |= SWP_ASYNCWINDOWPOS;
                }
                let _ = SetWindowPos(
                    self.hwnd,
                    HWND::default(),
                    bounds.x,
                    bounds.y,
                    bounds.width,
                    bounds.height,
                    flags,
                );
            }

            if let Ok(mpv_hwnd) = FindWindowExW(self.hwnd, HWND::default(), w!("mpv"), None) {
                if !mpv_hwnd.is_invalid() {
                    let mut mpv_client = RECT::default();
                    let mpv_matches = GetClientRect(mpv_hwnd, &mut mpv_client).is_ok()
                        && client_size_matches(
                            (
                                mpv_client.right - mpv_client.left,
                                mpv_client.bottom - mpv_client.top,
                            ),
                            bounds.width,
                            bounds.height,
                        );
                    if !mpv_matches {
                        let _ = SetWindowPos(
                            mpv_hwnd,
                            HWND::default(),
                            0,
                            0,
                            bounds.width,
                            bounds.height,
                            SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED | SWP_ASYNCWINDOWPOS,
                        );
                    }
                }
            }

            Some(geo)
        }
        #[cfg(not(windows))]
        {
            Some(ScreenGeometry::current())
        }
    }

    #[allow(dead_code)]
    pub fn resize_to_desktop(&self) {
        let _ = self.sync_to_desktop();
    }

    #[allow(dead_code)]
    pub fn hide(&self) {
        #[cfg(windows)]
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    #[allow(dead_code)]
    pub fn show(&self) {
        #[cfg(windows)]
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_SHOW);
        }
    }
}

/// Detecta anfitriones de versiones anteriores que no usan el protocolo.
pub fn has_foreign_wallpaper_host() -> bool {
    #[cfg(windows)]
    unsafe {
        unsafe extern "system" fn inspect(hwnd: HWND, data: LPARAM) -> BOOL {
            let mut name = [0u16; 128];
            let len = unsafe { GetClassNameW(hwnd, &mut name) };
            if String::from_utf16_lossy(&name[..len.max(0) as usize]) == "PrismaDesktopWallpaperHost" {
                let mut pid = 0;
                unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)); }
                if pid != std::process::id() { unsafe { *(data.0 as *mut bool) = true; } }
            }
            BOOL(1)
        }
        unsafe extern "system" fn top(hwnd: HWND, data: LPARAM) -> BOOL {
            unsafe { let _ = inspect(hwnd, data); let _ = EnumChildWindows(hwnd, Some(inspect), data); }
            BOOL(1)
        }
        let mut found = false;
        let _ = EnumWindows(Some(top), LPARAM((&mut found as *mut bool) as isize));
        return found;
    }
    #[cfg(not(windows))]
    false
}

impl Drop for DesktopWallpaperWindow {
    fn drop(&mut self) {
        #[cfg(windows)]
        unsafe {
            if !self.hwnd.is_invalid() {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
                let _ = DestroyWindow(self.hwnd);
            }
        }
    }
}

#[cfg(windows)]
unsafe fn register_window_class() -> Result<(), String> {
    if CLASS_REGISTERED.load(Ordering::Acquire) {
        return Ok(());
    }

    let hinstance = unsafe { GetModuleHandleW(None) }.map_err(|e| e.to_string())?;

    let wnd_class = WNDCLASSW {
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(wallpaper_wnd_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinstance.into(),
        hIcon: windows::Win32::UI::WindowsAndMessaging::HICON::default(),
        hCursor: windows::Win32::UI::WindowsAndMessaging::HCURSOR::default(),
        hbrBackground: HBRUSH(std::ptr::null_mut()),
        lpszMenuName: PCWSTR::null(),
        lpszClassName: WALLPAPER_CLASS_NAME,
    };

    let atom = unsafe { RegisterClassW(&wnd_class) };
    if atom == 0 {
        let err = std::io::Error::last_os_error();
        if err.raw_os_error() != Some(1410) {
            return Err(format!("No se pudo registrar la clase de ventana: {err}"));
        }
    }

    CLASS_REGISTERED.store(true, Ordering::Release);
    Ok(())
}

#[cfg(windows)]
unsafe extern "system" fn wallpaper_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        0x00FF => {
            super::interaction::raw_input(hwnd,lparam);
            // Win32 necesita DefWindowProc para limpiar WM_INPUT; no consumir el clic normal.
            unsafe { DefWindowProcW(hwnd,msg,wparam,lparam) }
        },
        0x0014 => LRESULT(1),
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

#[cfg(windows)]
unsafe fn window_class_name(hwnd: HWND) -> String {
    unsafe {
        let mut class_name = [0u16; 256];
        let len = GetClassNameW(hwnd, &mut class_name);
        if len > 0 {
            String::from_utf16_lossy(&class_name[..len as usize])
        } else {
            String::new()
        }
    }
}

#[cfg(windows)]
unsafe fn child_bounds_for_parent(parent: HWND, geo: ScreenGeometry) -> ScreenGeometry {
    let mut origin = POINT { x: 0, y: 0 };
    let mapped = unsafe { ClientToScreen(parent, &mut origin) }.as_bool();
    compute_child_bounds(geo, mapped.then_some((origin.x, origin.y)))
}

#[cfg(windows)]
unsafe fn ensure_worker_covers_screen(parent: HWND, geo: ScreenGeometry) {
    if unsafe { window_class_name(parent) } != "WorkerW" {
        return;
    }
    let mut parent_rect = RECT::default();
    if unsafe { GetWindowRect(parent, &mut parent_rect) }.is_ok()
        && rect_matches_geometry(
            (
                parent_rect.left,
                parent_rect.top,
                parent_rect.right,
                parent_rect.bottom,
            ),
            geo,
        )
    {
        return;
    }
    let container = unsafe { GetParent(parent) }.ok().unwrap_or_default();
    if !container.is_invalid() && unsafe { window_class_name(container) } == "Progman" {
        let mut container_rect = RECT::default();
        if unsafe { GetWindowRect(container, &mut container_rect) }.is_ok()
            && container_rect.left <= geo.x
            && container_rect.top <= geo.y
            && container_rect.right >= geo.x + geo.width
            && container_rect.bottom >= geo.y + geo.height
        {
            let bounds = unsafe { child_bounds_for_parent(container, geo) };
            let _ = unsafe {
                SetWindowPos(
                    parent,
                    HWND::default(),
                    bounds.x,
                    bounds.y,
                    bounds.width,
                    bounds.height,
                    SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS,
                )
            };
        }
    } else if container.is_invalid() {
        let _ = unsafe {
            SetWindowPos(
                parent,
                HWND::default(),
                geo.x,
                geo.y,
                geo.width,
                geo.height,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS,
            )
        };
    }
}

#[cfg(windows)]
unsafe fn find_existing_desktop_host() -> Option<HWND> {
    let progman = unsafe { FindWindowW(w!("Progman"), None) }.ok()?;
    if progman.is_invalid() {
        return None;
    }

    // 1. Verificar si Progman tiene directamente un hijo WorkerW
    let mut found_worker: Option<HWND> = None;
    unsafe {
        let _ = EnumChildWindows(
            progman,
            Some(enum_progman_children),
            LPARAM(&mut found_worker as *mut _ as isize),
        );
    }

    if let Some(worker) = found_worker {
        return Some(worker);
    }

    // 2. Si no, buscar la ventana que alberga SHELLDLL_DefView y su siguiente WorkerW
    let mut target_worker: Option<HWND> = None;
    unsafe {
        let _ = EnumWindows(
            Some(enum_desktop_windows),
            LPARAM(&mut target_worker as *mut _ as isize),
        );
    }

    target_worker
}

#[cfg(windows)]
unsafe fn find_or_spawn_desktop_host() -> Option<HWND> {
    let progman = unsafe { FindWindowW(w!("Progman"), None) }.ok()?;
    if progman.is_invalid() {
        return None;
    }

    let mut res: usize = 0;
    unsafe {
        let _ = SendMessageTimeoutW(
            progman,
            0x052C,
            WPARAM(0xD),
            LPARAM(0),
            SMTO_ABORTIFHUNG,
            1000,
            Some(&mut res),
        );
        let _ = SendMessageTimeoutW(
            progman,
            0x052C,
            WPARAM(0xD),
            LPARAM(1),
            SMTO_ABORTIFHUNG,
            1000,
            Some(&mut res),
        );
    }

    unsafe { find_existing_desktop_host() }.or(Some(progman))
}

#[cfg(windows)]
unsafe extern "system" fn enum_progman_children(child: HWND, lparam: LPARAM) -> BOOL {
    unsafe {
        let target = &mut *(lparam.0 as *mut Option<HWND>);
        let mut class_name = [0u16; 256];
        let len = GetClassNameW(child, &mut class_name);
        if len > 0 {
            let name = String::from_utf16_lossy(&class_name[..len as usize]);
            if name == "WorkerW" {
                *target = Some(child);
                return BOOL(0);
            }
        }
        BOOL(1)
    }
}

#[cfg(windows)]
unsafe extern "system" fn enum_desktop_windows(hwnd: HWND, lparam: LPARAM) -> BOOL {
    unsafe {
        let target = &mut *(lparam.0 as *mut Option<HWND>);
        let shelldll = FindWindowExW(hwnd, HWND::default(), w!("SHELLDLL_DefView"), None);
        if let Ok(sd) = shelldll {
            if !sd.is_invalid() {
                let next_worker = FindWindowExW(HWND::default(), hwnd, w!("WorkerW"), None);
                if let Ok(worker) = next_worker {
                    if !worker.is_invalid() {
                        *target = Some(worker);
                        return BOOL(0);
                    }
                }
            }
        }
        BOOL(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn union_rects_combines_multi_monitor_layouts() {
        assert_eq!(union_rects(&[]), None);
        assert_eq!(union_rects(&[(10, 10, 10, 50), (0, 20, 100, 20)]), None);
        assert_eq!(
            union_rects(&[(0, 0, 1920, 1080), (-2560, -120, 0, 1320)]),
            Some(ScreenGeometry {
                x: -2560,
                y: -120,
                width: 4480,
                height: 1440,
            })
        );
        assert_eq!(
            union_rects(&[(0, 0, 1920, 1080), (1920, 0, 4480, 1440)]),
            Some(ScreenGeometry {
                x: 0,
                y: 0,
                width: 4480,
                height: 1440,
            })
        );
    }

    #[test]
    fn compute_child_bounds_converts_virtual_origin_to_parent_client_space() {
        let virtual_screen = ScreenGeometry {
            x: -1920,
            y: -100,
            width: 4480,
            height: 1280,
        };
        assert_eq!(
            compute_child_bounds(virtual_screen, Some((-1920, -100))),
            ScreenGeometry {
                x: 0,
                y: 0,
                width: 4480,
                height: 1280,
            }
        );
        assert_eq!(
            compute_child_bounds(virtual_screen, Some((0, 0))),
            ScreenGeometry {
                x: -1920,
                y: -100,
                width: 4480,
                height: 1280,
            }
        );
        assert_eq!(
            compute_child_bounds(virtual_screen, None),
            ScreenGeometry {
                x: 0,
                y: 0,
                width: 4480,
                height: 1280,
            }
        );
    }

    #[test]
    fn rect_matches_geometry_detects_size_and_origin_drift() {
        let geo = ScreenGeometry {
            x: 0,
            y: 0,
            width: 2560,
            height: 1152,
        };
        assert!(rect_matches_geometry((0, 0, 2560, 1152), geo));
        assert!(!rect_matches_geometry((0, 0, 1792, 921), geo));
        assert!(!rect_matches_geometry((-100, 0, 2460, 1152), geo));
        assert!(client_size_matches((2560, 1152), 2560, 1152));
        assert!(!client_size_matches((1792, 921), 2560, 1152));
    }

    #[cfg(windows)]
    #[test]
    fn desktop_window_resyncs_when_size_drifts_from_screen_geometry() {
        let _guard = super::super::HOST_WINDOW_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let win = DesktopWallpaperWindow::create().expect("crear ventana de fondo");
        let geo = ScreenGeometry::current();
        let shrunk_w = (geo.width * 70 / 100).max(1);
        let shrunk_h = (geo.height * 80 / 100).max(1);
        {
            let _dpi = PerMonitorDpiGuard::enter();
            unsafe {
                SetWindowPos(
                    win.hwnd,
                    HWND::default(),
                    0,
                    0,
                    shrunk_w,
                    shrunk_h,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                )
                .expect("encoger ventana de prueba");
            }
        }
        assert!(win.needs_sync(geo));
        let synced = win.sync_to_desktop().expect("resincronizar ventana");
        assert_eq!(synced, geo);
        assert!(!win.needs_sync(geo));
        let mut rect = RECT::default();
        {
            let _dpi = PerMonitorDpiGuard::enter();
            unsafe {
                GetWindowRect(win.hwnd, &mut rect).expect("leer rect final");
            }
        }
        assert!(rect_matches_geometry(
            (rect.left, rect.top, rect.right, rect.bottom),
            geo,
        ));
    }
}
