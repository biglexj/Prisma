//! Esperar al escritorio sin bloquear el hilo principal ni retrasar el inicio manual.
use std::{sync::atomic::{AtomicBool, Ordering}, time::{Duration, Instant}};

const STABLE_FOR: Duration = Duration::from_secs(2);
const MAX_WAIT: Duration = Duration::from_secs(15);

#[derive(Default)]
struct Stability<T> {
    previous: Option<T>,
    since: Option<Duration>,
}

impl<T: PartialEq> Stability<T> {
    fn observe(&mut self, sample: Option<T>, elapsed: Duration) -> bool {
        if sample.is_none() || sample != self.previous {
            self.since = sample.as_ref().map(|_| elapsed);
            self.previous = sample;
        }
        self.since.is_some_and(|since| elapsed.saturating_sub(since) >= STABLE_FOR)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WaitOutcome {
    Continue,
    Ready,
    TimedOut,
}

#[derive(Default)]
struct DesktopWait<T> {
    stability: Stability<T>,
    unlocked_since: Option<Duration>,
}

impl<T: PartialEq> DesktopWait<T> {
    fn observe(&mut self, unlocked: bool, sample: Option<T>, elapsed: Duration) -> WaitOutcome {
        if !unlocked {
            self.unlocked_since = None;
            self.stability.observe(None, elapsed);
            return WaitOutcome::Continue;
        }
        let since = *self.unlocked_since.get_or_insert(elapsed);
        if self.stability.observe(sample, elapsed) {
            return WaitOutcome::Ready;
        }
        if elapsed.saturating_sub(since) >= MAX_WAIT {
            return WaitOutcome::TimedOut;
        }
        WaitOutcome::Continue
    }
}

/// Comprueba que la sesión interactiva del usuario esté desbloqueada y activa.
/// Mientras Windows muestra la pantalla de bloqueo (`Winlogon`), `Progman` puede
/// existir en segundo plano con un área provisional o sin composición visible.
pub(super) fn is_interactive_desktop_unlocked() -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::System::{
            RemoteDesktop::{
                WTSFreeMemory, WTSQuerySessionInformationW, WTSSessionInfoEx, WTSINFOEXW,
                WTS_CURRENT_SERVER_HANDLE, WTS_CURRENT_SESSION, WTS_SESSIONSTATE_LOCK,
            },
            StationsAndDesktops::{
                CloseDesktop, GetUserObjectInformationW, OpenInputDesktop, DESKTOP_CONTROL_FLAGS,
                DESKTOP_READOBJECTS, UOI_NAME,
            },
        };
        unsafe {
            let Ok(hdesk) = OpenInputDesktop(DESKTOP_CONTROL_FLAGS(0), false, DESKTOP_READOBJECTS) else {
                return false;
            };
            let mut buf = [0u16; 128];
            let mut needed = 0u32;
            let info_ok = GetUserObjectInformationW(
                windows::Win32::Foundation::HANDLE(hdesk.0),
                UOI_NAME,
                Some(buf.as_mut_ptr() as *mut _),
                std::mem::size_of_val(&buf) as u32,
                Some(&mut needed),
            )
            .is_ok();
            let _ = CloseDesktop(hdesk);
            if !info_ok {
                return false;
            }
            let units = (needed as usize / std::mem::size_of::<u16>()).min(buf.len());
            let name = String::from_utf16_lossy(&buf[..units]);
            if !name.trim_end_matches('\0').eq_ignore_ascii_case("Default") {
                return false;
            }

            let mut ptr = windows::core::PWSTR::null();
            let mut bytes = 0u32;
            if WTSQuerySessionInformationW(
                WTS_CURRENT_SERVER_HANDLE,
                WTS_CURRENT_SESSION,
                WTSSessionInfoEx,
                &mut ptr,
                &mut bytes,
            )
            .is_ok()
                && !ptr.0.is_null()
            {
                let mut unlocked = true;
                if bytes as usize >= std::mem::size_of::<WTSINFOEXW>() {
                    let info = &*(ptr.0 as *const WTSINFOEXW);
                    if info.Level == 1
                        && info.Data.WTSInfoExLevel1.SessionFlags == WTS_SESSIONSTATE_LOCK as i32
                    {
                        unlocked = false;
                    }
                }
                WTSFreeMemory(ptr.0 as *mut _);
                return unlocked;
            }

            true
        }
    }
    #[cfg(not(windows))]
    {
        true
    }
}

/// Solo se usa al restaurar automáticamente: no retiene mutexes ni HWND propios.
pub(super) fn wait_for_desktop(running: &AtomicBool) -> bool {
    let started = Instant::now();
    let mut wait = DesktopWait::default();
    while running.load(Ordering::SeqCst) {
        let unlocked = is_interactive_desktop_unlocked();
        let sample = if unlocked { desktop_sample() } else { None };
        match wait.observe(unlocked, sample, started.elapsed()) {
            WaitOutcome::Ready => return true,
            WaitOutcome::TimedOut => {
                eprintln!("[Fondos Vivos] El escritorio no confirmó estabilidad en 15 s tras el desbloqueo; se intentará iniciar el fondo.");
                return true;
            }
            WaitOutcome::Continue => {}
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    false
}

#[cfg(windows)]
fn desktop_sample() -> Option<(isize, i32, i32, i32, i32, i32, i32)> {
    use windows::Win32::{Foundation::RECT, UI::WindowsAndMessaging::{
        GetShellWindow, GetClientRect, GetSystemMetrics, IsWindowVisible, SM_CXSCREEN, SM_CYSCREEN,
    }};
    if !is_interactive_desktop_unlocked() {
        return None;
    }
    // Durante el inicio de sesión puede existir Progman con un área provisional.
    // Comparar el escritorio principal y el virtual permite detectar cambios de
    // resolución, monitores y el reemplazo del contenedor del shell.
    unsafe {
        let _dpi = super::window::PerMonitorDpiGuard::enter();
        let shell = GetShellWindow();
        if shell.is_invalid() || !IsWindowVisible(shell).as_bool() { return None; }
        let mut rect = RECT::default();
        GetClientRect(shell, &mut rect).ok()?;
        let (width, height) = (rect.right - rect.left, rect.bottom - rect.top);
        let screen = super::window::ScreenGeometry::current();
        if width <= 0
            || height <= 0
            || width < GetSystemMetrics(SM_CXSCREEN)
            || height < GetSystemMetrics(SM_CYSCREEN)
            || width < screen.width
            || height < screen.height
        {
            return None;
        }
        Some((shell.0 as isize, width, height, screen.x, screen.y, screen.width, screen.height))
    }
}

#[cfg(not(windows))]
fn desktop_sample() -> Option<(isize, i32, i32, i32, i32, i32, i32)> { None }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn waits_for_valid_stable_geometry() {
        let mut state = Stability::default();
        assert!(!state.observe(None, Duration::ZERO));
        assert!(!state.observe(Some(1920), Duration::from_secs(1)));
        assert!(!state.observe(Some(1920), Duration::from_secs(2)));
        assert!(!state.observe(Some(2560), Duration::from_secs(3)));
        assert!(!state.observe(Some(2560), Duration::from_secs(4)));
        assert!(state.observe(Some(2560), Duration::from_secs(5)));
    }
    #[test]
    fn losing_the_shell_resets_stability() {
        let mut state = Stability::default();
        state.observe(Some(1920), Duration::ZERO);
        assert!(!state.observe(None, Duration::from_secs(2)));
        assert!(!state.observe(Some(1920), Duration::from_secs(3)));
        assert!(!state.observe(Some(1920), Duration::from_secs(4)));
        assert!(state.observe(Some(1920), Duration::from_secs(5)));
    }
    #[test]
    fn shutdown_cancels_wait_without_delay() {
        assert!(!wait_for_desktop(&AtomicBool::new(false)));
    }
    #[test]
    fn locked_session_never_times_out_and_starts_after_unlock() {
        let mut wait = DesktopWait::default();
        assert_eq!(wait.observe(false, Some(1920), Duration::ZERO), WaitOutcome::Continue);
        assert_eq!(wait.observe(false, Some(1920), Duration::from_secs(600)), WaitOutcome::Continue);
        assert_eq!(wait.observe(true, Some(1920), Duration::from_secs(600)), WaitOutcome::Continue);
        assert_eq!(wait.observe(true, Some(1920), Duration::from_secs(601)), WaitOutcome::Continue);
        assert_eq!(wait.observe(true, Some(1920), Duration::from_secs(602)), WaitOutcome::Ready);
    }
    #[test]
    fn relocking_resets_unlocked_timeout_and_stability() {
        let mut wait = DesktopWait::default();
        assert_eq!(wait.observe(true, None, Duration::ZERO), WaitOutcome::Continue);
        assert_eq!(wait.observe(true, None, Duration::from_secs(10)), WaitOutcome::Continue);
        assert_eq!(wait.observe(false, Some(1920), Duration::from_secs(12)), WaitOutcome::Continue);
        assert_eq!(wait.observe(true, None, Duration::from_secs(20)), WaitOutcome::Continue);
        assert_eq!(wait.observe(true, None, Duration::from_secs(34)), WaitOutcome::Continue);
        assert_eq!(wait.observe(true, None, Duration::from_secs(35)), WaitOutcome::TimedOut);
    }
    #[cfg(windows)]
    #[test]
    fn unlocked_desktop_check_runs_safely() {
        let _ = is_interactive_desktop_unlocked();
    }
}
