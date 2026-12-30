use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use tauri::{AppHandle, Emitter};

use super::{AudioEndpointInfo, PassthruService};

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputLockConfig {
    pub locked: bool,
    pub device_id: Option<String>,
    pub device_name: Option<String>,
}

impl OutputLockConfig {
    pub fn active_locked_id(&self) -> Option<&str> {
        self.locked.then_some(self.device_id.as_deref()).flatten()
    }
}

/// Resolve the physical endpoint that should be locked.
/// Order: requested_id -> current_physical_id -> active_render_id -> default -> first physical.
pub fn resolve_lock_target(
    endpoints: &[AudioEndpointInfo],
    requested_id: Option<&str>,
    current_physical_id: Option<&str>,
    active_render_id: Option<&str>,
) -> Result<AudioEndpointInfo, String> {
    let physical: Vec<&AudioEndpointInfo> = endpoints.iter().filter(|ep| !ep.is_virtual).collect();
    if physical.is_empty() {
        return Err("No hay una salida de audio disponible para bloquear".to_string());
    }

    let chosen = requested_id
        .and_then(|id| physical.iter().find(|ep| ep.id == id))
        .or_else(|| current_physical_id.and_then(|id| physical.iter().find(|ep| ep.id == id)))
        .or_else(|| active_render_id.and_then(|id| physical.iter().find(|ep| ep.id == id)))
        .or_else(|| physical.iter().find(|ep| ep.is_default))
        .or_else(|| physical.first())
        .copied()
        .ok_or_else(|| "No hay una salida de audio disponible para bloquear".to_string())?;

    Ok(chosen.clone())
}

/// Determine whether Windows' default render endpoint should be restored due to output lock.
pub fn resolve_enforced_system_default(
    endpoints: &[AudioEndpointInfo],
    lock: &OutputLockConfig,
    route_system_default: bool,
    bridge_running: bool,
    active_capture_id: Option<&str>,
) -> Option<String> {
    let locked_id = lock.active_locked_id()?;
    let locked_endpoint = endpoints
        .iter()
        .find(|ep| !ep.is_virtual && ep.id == locked_id)?;

    if route_system_default && bridge_running {
        let capture_endpoint = active_capture_id
            .and_then(|id| endpoints.iter().find(|ep| ep.is_virtual && ep.id == id))
            .or_else(|| endpoints.iter().find(|ep| ep.is_virtual))?;
        return (!capture_endpoint.is_default).then(|| capture_endpoint.id.clone());
    }

    (!locked_endpoint.is_default).then(|| locked_endpoint.id.clone())
}

#[cfg(target_os = "windows")]
enum GuardSignal {
    DefaultChanged,
    TopologyChanged,
    Shutdown,
}

#[cfg(target_os = "windows")]
#[windows::core::implement(windows::Win32::Media::Audio::IMMNotificationClient)]
struct EndpointNotificationClient {
    tx: Sender<GuardSignal>,
}

#[cfg(target_os = "windows")]
#[allow(non_snake_case)]
impl windows::Win32::Media::Audio::IMMNotificationClient_Impl for EndpointNotificationClient_Impl {
    fn OnDeviceStateChanged(
        &self,
        _pwstrdeviceid: &windows::core::PCWSTR,
        _dwnewstate: windows::Win32::Media::Audio::DEVICE_STATE,
    ) -> windows::core::Result<()> {
        let _ = self.tx.send(GuardSignal::TopologyChanged);
        Ok(())
    }

    fn OnDeviceAdded(&self, _pwstrdeviceid: &windows::core::PCWSTR) -> windows::core::Result<()> {
        let _ = self.tx.send(GuardSignal::TopologyChanged);
        Ok(())
    }

    fn OnDeviceRemoved(&self, _pwstrdeviceid: &windows::core::PCWSTR) -> windows::core::Result<()> {
        let _ = self.tx.send(GuardSignal::TopologyChanged);
        Ok(())
    }

    fn OnDefaultDeviceChanged(
        &self,
        flow: windows::Win32::Media::Audio::EDataFlow,
        role: windows::Win32::Media::Audio::ERole,
        _pwstrdefaultdeviceid: &windows::core::PCWSTR,
    ) -> windows::core::Result<()> {
        use windows::Win32::Media::Audio::{eConsole, eMultimedia, eRender};
        if flow == eRender && (role == eConsole || role == eMultimedia) {
            let _ = self.tx.send(GuardSignal::DefaultChanged);
        }
        Ok(())
    }

    fn OnPropertyValueChanged(
        &self,
        _pwstrdeviceid: &windows::core::PCWSTR,
        _key: &windows::Win32::UI::Shell::PropertiesSystem::PROPERTYKEY,
    ) -> windows::core::Result<()> {
        Ok(())
    }
}

#[cfg(target_os = "windows")]
pub struct OutputLockGuard {
    tx: Sender<GuardSignal>,
    worker: Option<JoinHandle<()>>,
}

#[cfg(target_os = "windows")]
impl OutputLockGuard {
    pub fn start(service: Arc<PassthruService>, app: AppHandle) -> Result<Self, String> {
        let (tx, rx) = mpsc::channel::<GuardSignal>();
        let callback_tx = tx.clone();

        let worker = thread::Builder::new()
            .name("prisma-output-lock-guard".to_string())
            .spawn(move || {
                use windows::Win32::Media::Audio::{
                    IMMDeviceEnumerator, IMMNotificationClient, MMDeviceEnumerator,
                };
                use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

                let Ok(_com) = crate::infrastructure::windows_com::ComApartment::multithreaded()
                else {
                    eprintln!("[Prisma OutputLock] No se pudo inicializar COM MTA");
                    return;
                };

                let enumerator: IMMDeviceEnumerator = unsafe {
                    match CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) {
                        Ok(instance) => instance,
                        Err(err) => {
                            eprintln!("[Prisma OutputLock] CoCreateInstance falló: {err}");
                            return;
                        }
                    }
                };

                let client: IMMNotificationClient =
                    EndpointNotificationClient { tx: callback_tx }.into();
                if let Err(err) = unsafe { enumerator.RegisterEndpointNotificationCallback(&client) } {
                    eprintln!("[Prisma OutputLock] RegisterEndpointNotificationCallback falló: {err}");
                    return;
                }

                while let Ok(signal) = rx.recv() {
                    let mut topology_changed = match signal {
                        GuardSignal::Shutdown => break,
                        GuardSignal::TopologyChanged => true,
                        GuardSignal::DefaultChanged => false,
                    };

                    // Coalesce burst notifications across eConsole/eMultimedia/eCommunications roles.
                    let mut should_shutdown = false;
                    let deadline = std::time::Instant::now() + Duration::from_millis(45);
                    loop {
                        let remaining = deadline.saturating_duration_since(std::time::Instant::now());
                        if remaining.is_zero() {
                            break;
                        }
                        match rx.recv_timeout(remaining) {
                            Ok(GuardSignal::Shutdown) => {
                                should_shutdown = true;
                                break;
                            }
                            Ok(GuardSignal::TopologyChanged) => topology_changed = true,
                            Ok(GuardSignal::DefaultChanged) => {}
                            Err(RecvTimeoutError::Timeout) => break,
                            Err(RecvTimeoutError::Disconnected) => {
                                should_shutdown = true;
                                break;
                            }
                        }
                    }

                    if should_shutdown {
                        break;
                    }

                    if let Err(err) = service.enforce_output_lock() {
                        eprintln!("[Prisma OutputLock] No se pudo restaurar la salida bloqueada: {err}");
                    }
                    if topology_changed {
                        let _ = app.emit("prisma://audio-endpoints-changed", ());
                    }
                }

                unsafe {
                    let _ = enumerator.UnregisterEndpointNotificationCallback(&client);
                }
            })
            .map_err(|e| format!("No se pudo iniciar el guardián de salida de audio: {e}"))?;

        Ok(Self {
            tx,
            worker: Some(worker),
        })
    }

    pub fn stop(&mut self) {
        let _ = self.tx.send(GuardSignal::Shutdown);
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

#[cfg(target_os = "windows")]
impl Drop for OutputLockGuard {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(not(target_os = "windows"))]
pub struct OutputLockGuard;

#[cfg(not(target_os = "windows"))]
impl OutputLockGuard {
    pub fn start(_service: Arc<PassthruService>, _app: AppHandle) -> Result<Self, String> {
        Ok(Self)
    }

    pub fn stop(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ep(id: &str, is_default: bool, is_virtual: bool) -> AudioEndpointInfo {
        AudioEndpointInfo {
            id: id.into(),
            name: id.into(),
            is_default,
            is_virtual,
        }
    }

    fn lock(id: &str) -> OutputLockConfig {
        OutputLockConfig {
            locked: true,
            device_id: Some(id.into()),
            device_name: Some(id.into()),
        }
    }

    #[test]
    fn resolve_lock_target_follows_priority_and_excludes_virtual() {
        let list = vec![
            ep("virt", true, true),
            ep("spk", false, false),
            ep("hp", true, false),
            ep("usb", false, false),
        ];

        assert_eq!(
            resolve_lock_target(&list, Some("usb"), Some("spk"), Some("hp"))
                .unwrap()
                .id,
            "usb"
        );
        assert_eq!(
            resolve_lock_target(&list, Some("virt"), Some("spk"), Some("hp"))
                .unwrap()
                .id,
            "spk"
        );
        assert_eq!(
            resolve_lock_target(&list, None, Some("missing"), Some("usb"))
                .unwrap()
                .id,
            "usb"
        );
        assert_eq!(
            resolve_lock_target(&list, None, None, None).unwrap().id,
            "hp"
        );
        assert!(resolve_lock_target(&[ep("virt", true, true)], None, None, None).is_err());
    }

    #[test]
    fn enforce_system_default_respects_global_dsp_and_solo_modes() {
        let virt_not_default = vec![
            ep("virt", false, true),
            ep("spk", false, false),
            ep("new-usb", true, false),
        ];
        // Global DSP running -> enforce virtual endpoint
        assert_eq!(
            resolve_enforced_system_default(
                &virt_not_default,
                &lock("spk"),
                true,
                true,
                Some("virt")
            ),
            Some("virt".into())
        );

        let virt_already_default = vec![
            ep("virt", true, true),
            ep("spk", false, false),
            ep("new-usb", false, false),
        ];
        assert_eq!(
            resolve_enforced_system_default(
                &virt_already_default,
                &lock("spk"),
                true,
                true,
                Some("virt")
            ),
            None
        );

        // Solo Prisma -> enforce locked physical endpoint
        assert_eq!(
            resolve_enforced_system_default(
                &virt_not_default,
                &lock("spk"),
                false,
                false,
                None
            ),
            Some("spk".into())
        );

        // Locked output already Windows default -> no-op
        let spk_default = vec![ep("spk", true, false), ep("new-usb", false, false)];
        assert_eq!(
            resolve_enforced_system_default(&spk_default, &lock("spk"), false, false, None),
            None
        );
    }

    #[test]
    fn enforce_system_default_skips_when_unlocked_or_disconnected() {
        let list = vec![ep("new-usb", true, false)];
        assert_eq!(
            resolve_enforced_system_default(&list, &OutputLockConfig::default(), false, false, None),
            None
        );
        assert_eq!(
            resolve_enforced_system_default(&list, &lock("unplugged"), false, false, None),
            None
        );
        assert_eq!(
            resolve_enforced_system_default(&list, &lock("unplugged"), true, true, Some("virt")),
            None
        );
    }
}
