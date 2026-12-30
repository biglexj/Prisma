//! Puente de solo lectura con RustyFiles mediante `state_api`
//! (`\\.\pipe\rustyfiles-state-<user>-<session_id>`).

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::shell_selection::SelectionInfo;

const SETTINGS_CACHE_TTL: Duration = Duration::from_millis(1500);

#[derive(Debug, Clone)]
pub enum StateSelectionResult {
    Selected(SelectionInfo),
    Empty,
    Unavailable,
}

struct CachedFlags {
    fetched_at: Instant,
    space_quicklook: bool,
    space_seer: bool,
    directlook_enabled: bool,
}

static FLAGS_CACHE: Mutex<Option<CachedFlags>> = Mutex::new(None);

pub(crate) fn parse_rustyfiles_space_flags(toml_text: &str) -> (bool, bool, bool) {
    let mut space_quicklook = false;
    let mut space_seer = false;
    let mut directlook_enabled = false;
    for raw_line in toml_text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            break;
        }
        if let Some((key, value)) = line.split_once('=') {
            let key = key.trim();
            let val = value.split('#').next().unwrap_or("").trim();
            match key {
                "space_quicklook" => space_quicklook = val == "true",
                "space_seer" => space_seer = val == "true",
                "directlook_enabled" => directlook_enabled = val == "true",
                _ => {}
            }
        }
    }
    (space_quicklook, space_seer, directlook_enabled)
}

fn read_cached_space_flags() -> (bool, bool, bool) {
    if let Ok(guard) = FLAGS_CACHE.lock() {
        if let Some(cached) = guard.as_ref() {
            if cached.fetched_at.elapsed() < SETTINGS_CACHE_TTL {
                return (
                    cached.space_quicklook,
                    cached.space_seer,
                    cached.directlook_enabled,
                );
            }
        }
    }
    let flags = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .map(|d| d.join("rustyfiles").join("settings.toml"))
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|text| parse_rustyfiles_space_flags(&text))
        .unwrap_or((false, false, false));

    if let Ok(mut guard) = FLAGS_CACHE.lock() {
        *guard = Some(CachedFlags {
            fetched_at: Instant::now(),
            space_quicklook: flags.0,
            space_seer: flags.1,
            directlook_enabled: flags.2,
        });
    }
    flags
}

pub fn rustyfiles_handles_space_via_pipe() -> bool {
    let (space_quicklook, _, _) = read_cached_space_flags();
    space_quicklook && super::pipe_server::is_listening()
}

pub fn should_hook_rustyfiles_space() -> bool {
    let (_, space_seer, directlook_enabled) = read_cached_space_flags();
    if directlook_enabled || space_seer || rustyfiles_handles_space_via_pipe() {
        return false;
    }
    true
}

pub(crate) fn is_rustyfiles_window_class(class_name: &str, visible: bool) -> bool {
    if !visible {
        return false;
    }
    matches!(class_name, "GPUI::Window" | "GPUI::PlatformWindow")
}

#[cfg(windows)]
pub fn is_rustyfiles_window(hwnd: windows::Win32::Foundation::HWND) -> bool {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetWindowThreadProcessId, IsWindowVisible,
    };

    if hwnd.0.is_null() {
        return false;
    }
    unsafe {
        let visible = IsWindowVisible(hwnd).as_bool();
        if !visible {
            return false;
        }
        let mut class_buf = [0u16; 128];
        let len = GetClassNameW(hwnd, &mut class_buf);
        if len <= 0 {
            return false;
        }
        let class_name = String::from_utf16_lossy(&class_buf[..len as usize]);
        if !is_rustyfiles_window_class(&class_name, visible) {
            return false;
        }

        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return false;
        }
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return false;
        };
        let mut path_buf = [0u16; 1024];
        let mut size = path_buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_FORMAT(0),
            PWSTR(path_buf.as_mut_ptr()),
            &mut size,
        )
        .is_ok();
        let _ = CloseHandle(handle);
        if !ok {
            return false;
        }
        let full_path = String::from_utf16_lossy(&path_buf[..size as usize]).to_ascii_lowercase();
        full_path.ends_with(r"\rustyfiles.exe")
    }
}

pub(crate) fn parse_state_api_selection_with<F: Fn(&Path) -> bool>(
    json: &str,
    target_hwnd: Option<isize>,
    exists_fn: F,
) -> StateSelectionResult {
    let Ok(root) = serde_json::from_str::<serde_json::Value>(json) else {
        return StateSelectionResult::Unavailable;
    };
    if root.get("enabled").and_then(|v| v.as_bool()) == Some(false) {
        return StateSelectionResult::Unavailable;
    }
    if root.get("error").is_some() {
        return StateSelectionResult::Unavailable;
    }
    let Some(windows) = root.get("windows").and_then(|v| v.as_array()) else {
        return StateSelectionResult::Unavailable;
    };
    if windows.is_empty() {
        return StateSelectionResult::Empty;
    }

    let matched = target_hwnd
        .and_then(|target| {
            let target_str = (target as usize).to_string();
            windows.iter().find(|w| {
                w.get("hwnd")
                    .and_then(|v| v.as_str())
                    .is_some_and(|s| s == target_str)
            })
        })
        .or_else(|| {
            windows
                .iter()
                .find(|w| w.get("active").and_then(|v| v.as_bool()) == Some(true))
        })
        .or_else(|| (windows.len() == 1).then(|| &windows[0]));

    let Some(win) = matched else {
        return StateSelectionResult::Empty;
    };

    let active_tab = win
        .get("active_tab")
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as usize;
    let Some(tabs) = win.get("tabs").and_then(|v| v.as_array()) else {
        return StateSelectionResult::Empty;
    };
    let Some(tab) = tabs.get(active_tab) else {
        return StateSelectionResult::Empty;
    };

    let kind = tab.get("kind").and_then(|v| v.as_str()).unwrap_or("");
    if matches!(kind, "home" | "settings") {
        return StateSelectionResult::Empty;
    }

    let mut paths: Vec<PathBuf> = Vec::new();
    if let Some(sel) = tab.get("selection").and_then(|v| v.as_array()) {
        for item in sel {
            if let Some(s) = item.as_str() {
                let clean = s.strip_prefix(r"\\?\").unwrap_or(s);
                if !clean.is_empty() {
                    let p = PathBuf::from(clean);
                    if exists_fn(&p) {
                        paths.push(p);
                    }
                }
            }
        }
    }

    if paths.is_empty() {
        if let Some(cursor) = tab.get("cursor").and_then(|v| v.as_str()) {
            let clean = cursor.strip_prefix(r"\\?\").unwrap_or(cursor);
            if !clean.is_empty() {
                let p = PathBuf::from(clean);
                if exists_fn(&p) {
                    paths.push(p);
                }
            }
        }
    }

    if paths.is_empty() {
        return StateSelectionResult::Empty;
    }

    let primary_path = paths[0].clone();
    let total = paths.len();
    StateSelectionResult::Selected(SelectionInfo {
        primary_path,
        index: 1,
        total,
        all_paths: paths,
    })
}

#[cfg(windows)]
pub fn query_selection(target_hwnd: Option<windows::Win32::Foundation::HWND>) -> StateSelectionResult {
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, ReadFile, FILE_FLAGS_AND_ATTRIBUTES, FILE_GENERIC_READ, FILE_SHARE_NONE,
        OPEN_EXISTING,
    };
    use windows::Win32::System::Pipes::{PeekNamedPipe, WaitNamedPipeW};
    use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
    use windows::Win32::System::Threading::GetCurrentProcessId;
    use windows::Win32::UI::WindowsAndMessaging::{GetAncestor, GA_ROOT};

    let effective_target = target_hwnd.map(|h| {
        if h.0.is_null() {
            return 0isize;
        }
        let root = unsafe { GetAncestor(h, GA_ROOT) };
        if !root.0.is_null() {
            root.0 as isize
        } else {
            h.0 as isize
        }
    });

    let user = std::env::var("USERNAME").unwrap_or_default().to_lowercase();
    let mut session_id = 0u32;
    let _ = unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut session_id) };
    let pipe_name = format!(r"\\.\pipe\rustyfiles-state-{user}-{session_id}");
    let pipe_wide = HSTRING::from(pipe_name);

    let text = unsafe {
        let _ = WaitNamedPipeW(PCWSTR(pipe_wide.as_ptr()), 80);
        let Ok(handle): Result<HANDLE, _> = CreateFileW(
            PCWSTR(pipe_wide.as_ptr()),
            FILE_GENERIC_READ.0,
            FILE_SHARE_NONE,
            None,
            OPEN_EXISTING,
            FILE_FLAGS_AND_ATTRIBUTES(0),
            None,
        ) else {
            return StateSelectionResult::Unavailable;
        };
        let deadline = Instant::now() + Duration::from_millis(400);
        let mut out = Vec::new();
        let mut buf = vec![0u8; 64 * 1024];
        let ended = loop {
            let mut ready = 0u32;
            if PeekNamedPipe(handle, None, 0, None, Some(&mut ready), None).is_err() {
                break true;
            }
            if ready == 0 {
                if Instant::now() >= deadline {
                    break false;
                }
                std::thread::sleep(Duration::from_millis(5));
                continue;
            }
            let to_read = (ready as usize).min(buf.len());
            let mut read = 0u32;
            if ReadFile(handle, Some(&mut buf[..to_read]), Some(&mut read), None).is_err()
                || read == 0
            {
                break true;
            }
            out.extend_from_slice(&buf[..read as usize]);
        };
        let _ = CloseHandle(handle);
        if !ended || out.is_empty() {
            return StateSelectionResult::Unavailable;
        }
        match String::from_utf8(out) {
            Ok(s) => s,
            Err(_) => return StateSelectionResult::Unavailable,
        }
    };

    parse_state_api_selection_with(&text, effective_target, |p| p.exists())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_state_api_matches_target_hwnd_and_selection() {
        let json = r#"{
            "version": 1,
            "windows": [
                {
                    "hwnd": "100",
                    "active": false,
                    "active_tab": 0,
                    "tabs": [{"kind": "folder", "selection": ["D:\\a.png", "D:\\b.png"], "cursor": "D:\\c.png"}]
                },
                {
                    "hwnd": "200",
                    "active": true,
                    "active_tab": 0,
                    "tabs": [{"kind": "folder", "selection": ["D:\\active.png"], "cursor": null}]
                }
            ]
        }"#;
        match parse_state_api_selection_with(json, Some(100), |_| true) {
            StateSelectionResult::Selected(info) => {
                assert_eq!(info.primary_path, PathBuf::from(r"D:\a.png"));
                assert_eq!(info.total, 2);
                assert_eq!(info.index, 1);
            }
            other => panic!("esperaba Selected, obtuve {other:?}"),
        }
        match parse_state_api_selection_with(json, Some(999), |_| true) {
            StateSelectionResult::Selected(info) => {
                assert_eq!(info.primary_path, PathBuf::from(r"D:\active.png"));
                assert_eq!(info.total, 1);
            }
            other => panic!("esperaba Selected (fallback activo), obtuve {other:?}"),
        }
    }

    #[test]
    fn parse_state_api_falls_back_to_cursor_when_selection_empty() {
        let json = r#"{
            "version": 1,
            "windows": [{
                "hwnd": "42",
                "active": true,
                "active_tab": 0,
                "tabs": [{"kind": "folder", "selection": [], "cursor": "D:\\cursor.mp4"}]
            }]
        }"#;
        match parse_state_api_selection_with(json, Some(42), |_| true) {
            StateSelectionResult::Selected(info) => {
                assert_eq!(info.primary_path, PathBuf::from(r"D:\cursor.mp4"));
                assert_eq!(info.total, 1);
            }
            other => panic!("esperaba Selected desde cursor, obtuve {other:?}"),
        }
    }

    #[test]
    fn parse_state_api_ignores_home_and_settings_tabs() {
        for kind in ["home", "settings"] {
            let json = format!(
                r#"{{"version":1,"windows":[{{"hwnd":"1","active":true,"active_tab":0,"tabs":[{{"kind":"{kind}","selection":["D:\\x.png"],"cursor":"D:\\y.png"}}]}}]}}"#
            );
            assert!(matches!(
                parse_state_api_selection_with(&json, Some(1), |_| true),
                StateSelectionResult::Empty
            ));
        }
    }

    #[test]
    fn parse_state_api_reports_unavailable_on_disabled_or_error() {
        assert!(matches!(
            parse_state_api_selection_with(r#"{"version":1,"enabled":false}"#, None, |_| true),
            StateSelectionResult::Unavailable
        ));
        assert!(matches!(
            parse_state_api_selection_with(r#"{"version":1,"error":"boom"}"#, None, |_| true),
            StateSelectionResult::Unavailable
        ));
        assert!(matches!(
            parse_state_api_selection_with(r#"{"version":1,"windows":[]}"#, None, |_| true),
            StateSelectionResult::Empty
        ));
    }

    #[test]
    fn parse_rustyfiles_space_flags_reads_root_booleans() {
        let toml = r#"
# comentario
directlook_enabled = true
space_quicklook = false
space_seer = false

[section]
space_quicklook = true
space_seer = true
directlook_enabled = false
"#;
        assert_eq!(parse_rustyfiles_space_flags(toml), (false, false, true));
        let toml2 = "space_quicklook = true\nspace_seer = false\ndirectlook_enabled = false\n";
        assert_eq!(parse_rustyfiles_space_flags(toml2), (true, false, false));
        let toml3 = "space_seer = true\n";
        assert_eq!(parse_rustyfiles_space_flags(toml3), (false, true, false));
    }

    #[test]
    fn is_rustyfiles_window_class_accepts_gpui_window_and_rejects_hidden_or_helpers() {
        assert!(is_rustyfiles_window_class("GPUI::Window", true));
        assert!(is_rustyfiles_window_class("GPUI::PlatformWindow", true));
        assert!(!is_rustyfiles_window_class("GPUI::Window", false));
        assert!(!is_rustyfiles_window_class("GPUI::PlatformWindow", false));
        assert!(!is_rustyfiles_window_class("rustyfiles.Tray", true));
        assert!(!is_rustyfiles_window_class("CabinetWClass", true));
    }

    #[test]
    fn parse_state_api_falls_back_to_single_window_when_inactive() {
        let json = r#"{
            "version": 1,
            "windows": [{
                "hwnd": "395288",
                "active": false,
                "active_tab": 0,
                "tabs": [{"kind": "folder", "selection": ["D:\\img.jpg"], "cursor": "D:\\img.jpg"}]
            }]
        }"#;
        match parse_state_api_selection_with(json, None, |_| true) {
            StateSelectionResult::Selected(info) => {
                assert_eq!(info.primary_path, PathBuf::from(r"D:\img.jpg"));
                assert_eq!(info.total, 1);
            }
            other => panic!("esperaba Selected desde única ventana inactiva, obtuve {other:?}"),
        }
    }
}
