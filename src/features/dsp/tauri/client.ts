import { invoke } from "@tauri-apps/api/core";
import type { AudioDeviceItem, AudioEndpointInfo, DspConfig, GlobalPassthruStatus, MultiOutputConfig, MultiOutputDevice, OutputLockConfig } from "../model/types";

export const dspClient = {
  setDspConfig: (config: DspConfig) =>
    invoke<void>("playback_set_dsp_config", { config }),
  getAudioDevices: () =>
    invoke<AudioDeviceItem[]>("playback_get_audio_devices"),
  setAudioDevice: (deviceName: string, throughGlobalDsp = false) =>
    invoke<void>("playback_set_audio_device", { deviceName, throughGlobalDsp }),
  globalPassthruGetStatus: () =>
    invoke<GlobalPassthruStatus>("global_passthru_get_status"),
  globalPassthruToggle: (enabled: boolean, captureDeviceId?: string | null, renderDeviceId?: string | null, routeSystemDefault = true) =>
    invoke<GlobalPassthruStatus>("global_passthru_toggle", {
      enabled,
      captureDeviceId: captureDeviceId ?? null,
      renderDeviceId: renderDeviceId ?? null,
      routeSystemDefault,
    }),
  globalPassthruListEndpoints: () =>
    invoke<AudioEndpointInfo[]>("global_passthru_list_endpoints"),
  globalPassthruSetVolume: (volume: number) =>
    invoke<void>("global_passthru_set_volume", { volume }),
  getMultiOutput: () => invoke<MultiOutputConfig>("playback_get_multi_output"),
  getGlobalMultiOutputShortcutError: () => invoke<string | null>("playback_get_global_multi_output_shortcut_error"),
  setMultiOutputDevices: (devices: MultiOutputDevice[]) =>
    invoke<MultiOutputConfig>("playback_set_multi_output_devices", { devices }),
  toggleMultiOutput: (enabled: boolean) =>
    invoke<MultiOutputConfig>("playback_toggle_multi_output", { enabled }),
  getOutputLock: () =>
    invoke<OutputLockConfig>("playback_get_output_lock"),
  setOutputLock: (locked: boolean, deviceId?: string | null, deviceName?: string | null, allowOffline = false) =>
    invoke<OutputLockConfig>("playback_set_output_lock", {
      locked,
      deviceId: deviceId ?? null,
      deviceName: deviceName ?? null,
      allowOffline,
    }),
  toggleOutputLock: () =>
    invoke<OutputLockConfig>("playback_toggle_output_lock"),
  setCurrentOutput: (deviceId: string | null) =>
    invoke<void>("playback_set_current_output", { deviceId }),
  getGlobalOutputLockShortcutError: () =>
    invoke<string | null>("playback_get_global_output_lock_shortcut_error"),
  setSystemDefaultDevice: (deviceId: string) =>
    invoke<void>("playback_set_system_default_device", { deviceId }),
};
