//! Servidor opcional del protocolo estándar `\\.\pipe\QuickLook.App.Pipe.<SID>`.
//! Permite que RustyFiles (cuando el usuario activa `space_quicklook = true`) envíe
//! mensajes `Toggle` y `Switch` directamente al QuickLook integrado de Prisma.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

const MSG_TOGGLE: &str = "QuickLook.App.PipeMessages.Toggle";
const MSG_SWITCH: &str = "QuickLook.App.PipeMessages.Switch";

static LISTENING: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PipeCommand {
    Toggle(PathBuf),
    Switch(PathBuf),
}

pub fn is_listening() -> bool {
    LISTENING.load(Ordering::Acquire)
}

pub(crate) fn parse_pipe_message(line: &str) -> Option<PipeCommand> {
    let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
    let mut parts = trimmed.splitn(3, '|');
    let msg = parts.next()?.trim();
    let raw_path = parts.next()?.trim();
    if raw_path.is_empty() {
        return None;
    }
    let clean_path = raw_path.strip_prefix(r"\\?\").unwrap_or(raw_path);
    if clean_path.is_empty() {
        return None;
    }
    match msg {
        MSG_TOGGLE => Some(PipeCommand::Toggle(PathBuf::from(clean_path))),
        MSG_SWITCH => Some(PipeCommand::Switch(PathBuf::from(clean_path))),
        _ => None,
    }
}

pub fn start(callback: Arc<dyn Fn(PipeCommand) + Send + Sync + 'static>) {
    #[cfg(windows)]
    {
        if LISTENING.load(Ordering::Acquire) {
            return;
        }
        let Some(sid) = current_user_sid() else {
            return;
        };
        let pipe_name = format!(r"\\.\pipe\QuickLook.App.Pipe.{sid}");
        let sddl = format!("D:P(A;;GA;;;{sid})(A;;GA;;;SY)(A;;GA;;;BA)");
        let _ = std::thread::Builder::new()
            .name("prisma-quicklook-pipe".to_string())
            .spawn(move || serve_loop(&pipe_name, &sddl, callback, true));
    }
    #[cfg(not(windows))]
    {
        let _ = callback;
    }
}

#[cfg(windows)]
fn current_user_sid() -> Option<String> {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{CloseHandle, LocalFree, HANDLE, HLOCAL};
    use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows::Win32::Security::{GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER};
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return None;
        }
        let mut needed = 0u32;
        let _ = GetTokenInformation(token, TokenUser, None, 0, &mut needed);
        if needed == 0 {
            let _ = CloseHandle(token);
            return None;
        }
        let mut buf = vec![0u8; needed as usize];
        let ok = GetTokenInformation(
            token,
            TokenUser,
            Some(buf.as_mut_ptr() as *mut _),
            needed,
            &mut needed,
        )
        .is_ok();
        let _ = CloseHandle(token);
        if !ok {
            return None;
        }
        let user = &*(buf.as_ptr() as *const TOKEN_USER);
        let mut sid_str = PWSTR::null();
        if ConvertSidToStringSidW(user.User.Sid, &mut sid_str).is_err() || sid_str.0.is_null() {
            return None;
        }
        let len = (0..).take_while(|&i| *sid_str.0.add(i) != 0).count();
        let slice = std::slice::from_raw_parts(sid_str.0, len);
        let result = String::from_utf16_lossy(slice);
        let _ = LocalFree(HLOCAL(sid_str.0 as *mut _));
        Some(result)
    }
}

#[cfg(windows)]
fn serve_loop(
    pipe_name: &str,
    sddl: &str,
    callback: Arc<dyn Fn(PipeCommand) + Send + Sync + 'static>,
    track_listening: bool,
) {
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::Foundation::{
        CloseHandle, GetLastError, LocalFree, ERROR_PIPE_CONNECTED, HLOCAL,
    };
    use windows::Win32::Security::Authorization::{
        ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
    };
    use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
    use windows::Win32::Storage::FileSystem::{
        ReadFile, FILE_FLAGS_AND_ATTRIBUTES, FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_INBOUND,
    };
    use windows::Win32::System::Pipes::{
        ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE,
        PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
    };

    let pipe_wide = HSTRING::from(pipe_name);
    let sddl_wide = HSTRING::from(sddl);
    let mut sd = PSECURITY_DESCRIPTOR::default();

    unsafe {
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(sddl_wide.as_ptr()),
            SDDL_REVISION_1,
            &mut sd,
            None,
        )
        .is_err()
        {
            return;
        }
    }

    let mut first = true;
    loop {
        let open_mode = if first {
            FILE_FLAGS_AND_ATTRIBUTES(PIPE_ACCESS_INBOUND.0 | FILE_FLAG_FIRST_PIPE_INSTANCE.0)
        } else {
            PIPE_ACCESS_INBOUND
        };
        let attrs = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: sd.0,
            bInheritHandle: false.into(),
        };
        let pipe = unsafe {
            CreateNamedPipeW(
                PCWSTR(pipe_wide.as_ptr()),
                open_mode,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                PIPE_UNLIMITED_INSTANCES,
                0,
                16 * 1024,
                0,
                Some(&attrs),
            )
        };
        if pipe.is_invalid() {
            // Si ya existe otro servidor (ej. QuickLook.exe clásico), salir limpiamente.
            break;
        }
        if first {
            first = false;
            if track_listening {
                LISTENING.store(true, Ordering::Release);
            }
        }

        let connected = unsafe { ConnectNamedPipe(pipe, None) }.is_ok()
            || unsafe { GetLastError() } == ERROR_PIPE_CONNECTED;

        if connected {
            let mut buf = vec![0u8; 16 * 1024];
            let mut total = 0usize;
            while total < buf.len() {
                let mut read = 0u32;
                let res = unsafe {
                    ReadFile(
                        pipe,
                        Some(&mut buf[total..]),
                        Some(&mut read),
                        None,
                    )
                };
                if res.is_err() || read == 0 {
                    break;
                }
                total += read as usize;
                if buf[..total].contains(&b'\n') {
                    break;
                }
            }
            if total > 0 {
                let text = String::from_utf8_lossy(&buf[..total]);
                if let Some(first_line) = text.lines().next() {
                    if let Some(cmd) = parse_pipe_message(first_line) {
                        let cb = Arc::clone(&callback);
                        std::thread::spawn(move || cb(cmd));
                    }
                }
            }
            unsafe {
                let _ = DisconnectNamedPipe(pipe);
            }
        }

        unsafe {
            let _ = CloseHandle(pipe);
        }
    }

    if track_listening {
        LISTENING.store(false, Ordering::Release);
    }
    unsafe {
        if !sd.0.is_null() {
            let _ = LocalFree(HLOCAL(sd.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_pipe_message_parses_toggle_and_switch() {
        assert_eq!(
            parse_pipe_message("QuickLook.App.PipeMessages.Toggle|D:\\Fotos\\uno.png|\r\n"),
            Some(PipeCommand::Toggle(PathBuf::from(r"D:\Fotos\uno.png")))
        );
        assert_eq!(
            parse_pipe_message("QuickLook.App.PipeMessages.Switch|\\\\?\\D:\\Fotos\\dos.jpg|\n"),
            Some(PipeCommand::Switch(PathBuf::from(r"D:\Fotos\dos.jpg")))
        );
    }

    #[test]
    fn parse_pipe_message_rejects_unknown_or_empty() {
        assert_eq!(parse_pipe_message("QuickLook.App.PipeMessages.Unknown|D:\\a.png|"), None);
        assert_eq!(parse_pipe_message("QuickLook.App.PipeMessages.Toggle||"), None);
        assert_eq!(parse_pipe_message("QuickLook.App.PipeMessages.Toggle"), None);
        assert_eq!(parse_pipe_message("QuickLook.App.PipeMessages.Switch|\\\\?\\|"), None);
    }

    #[cfg(windows)]
    #[test]
    fn pipe_server_round_trips_toggle_and_switch_with_real_windows_pipe() {
        use std::io::Write;
        use std::sync::mpsc;
        use std::time::{Duration, Instant};

        let sid = current_user_sid().expect("debe resolver el SID del usuario actual");
        assert!(sid.starts_with("S-1-5-"), "SID inesperado: {sid}");

        let pipe_name = format!(r"\\.\pipe\Prisma.QuickLook.Test.{}", std::process::id());
        let sddl = format!("D:P(A;;GA;;;{sid})(A;;GA;;;SY)(A;;GA;;;BA)");
        let (tx, rx) = mpsc::channel::<PipeCommand>();
        let server_pipe = pipe_name.clone();
        std::thread::spawn(move || {
            serve_loop(
                &server_pipe,
                &sddl,
                Arc::new(move |cmd| {
                    let _ = tx.send(cmd);
                }),
                false,
            );
        });

        let send = |line: &str| {
            let until = Instant::now() + Duration::from_secs(2);
            loop {
                match std::fs::OpenOptions::new().write(true).open(&pipe_name) {
                    Ok(mut f) => {
                        f.write_all(line.as_bytes()).unwrap();
                        f.flush().unwrap();
                        return;
                    }
                    Err(_) if Instant::now() < until => {
                        std::thread::sleep(Duration::from_millis(15));
                    }
                    Err(e) => panic!("no se pudo conectar al pipe de prueba {pipe_name}: {e}"),
                }
            }
        };

        send("QuickLook.App.PipeMessages.Toggle|D:\\Fotos\\prueba.png|\r\n");
        let first = rx
            .recv_timeout(Duration::from_secs(2))
            .expect("debe recibir Toggle desde el pipe");
        assert_eq!(first, PipeCommand::Toggle(PathBuf::from(r"D:\Fotos\prueba.png")));

        send("QuickLook.App.PipeMessages.Switch|\\\\?\\D:\\Fotos\\siguiente.jpg|\r\n");
        let second = rx
            .recv_timeout(Duration::from_secs(2))
            .expect("debe recibir Switch desde el pipe");
        assert_eq!(second, PipeCommand::Switch(PathBuf::from(r"D:\Fotos\siguiente.jpg")));
    }
}
