use libmpv2::Mpv;

use crate::features::playback::{
    backend::PlaybackBackend,
    model::{AudioDeviceItem, DspConfig, PlaybackCapabilities, PlaybackSnapshot, clamp_volume},
};

pub struct MpvBackend {
    mpv: Mpv,
    path: Option<String>,
    current_dsp: Option<DspConfig>,
    dsp_bypass: bool,
    current_audio_device: Option<String>,
}

impl MpvBackend {
    pub fn new() -> Result<Self, String> {
        let mpv = Mpv::with_initializer(|initializer| {
            // mpv v0.41 eliminó la salida "auto": nombrar una concreta evita el
            // fallo "Video output auto not found!" al abrir cualquier medio.
            initializer.set_property("vo", "gpu")?;
            initializer.set_property("audio-display", "no")?;
            initializer.set_property("keep-open", "yes")?;
            Ok(())
        })
        .map_err(debug_error)?;

        mpv.set_property("volume", 100.0).map_err(debug_error)?;

        Ok(Self {
            mpv,
            path: None,
            current_dsp: None,
            dsp_bypass: false,
            current_audio_device: None,
        })
    }

    fn apply_dsp(&mut self) -> Result<(), String> {
        let (af_string, replaygain_mode) = if let Some(ref config) = self.current_dsp {
            let af = if self.dsp_bypass { String::new() } else { build_af_filter_string(config) };
            let rg = if config.volume_normalization { "track" } else { "no" };
            (af, rg)
        } else {
            (String::new(), "no")
        };

        eprintln!("[Prisma DSP] Sincronizando filtros AF: '{}', ReplayGain: '{}'", af_string, replaygain_mode);
        let _ = self.mpv.set_property("replaygain", replaygain_mode);
        self.mpv
            .set_property("af", af_string.as_str())
            .map_err(|err| {
                eprintln!("[Prisma DSP Error] Fallo al aplicar af: {:?}", err);
                debug_error(err)
            })?;
        Ok(())
    }

    fn read_snapshot(&self) -> PlaybackSnapshot {
        let is_idle = self.mpv.get_property::<bool>("idle-active").unwrap_or(false);
        let has_path = self.path.is_some() && !is_idle;

        let track_title = if has_path {
            self.mpv
                .get_property::<String>("metadata/by-key/Title")
                .or_else(|_| self.mpv.get_property::<String>("metadata/by-key/TITLE"))
                .or_else(|_| self.mpv.get_property::<String>("metadata/by-key/title"))
                .or_else(|_| self.mpv.get_property::<String>("media-title"))
                .ok()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
        } else {
            None
        };

        let track_artist = if has_path {
            self.mpv
                .get_property::<String>("metadata/by-key/Artist")
                .or_else(|_| self.mpv.get_property::<String>("metadata/by-key/ARTIST"))
                .or_else(|_| self.mpv.get_property::<String>("metadata/by-key/artist"))
                .or_else(|_| self.mpv.get_property::<String>("metadata/by-key/Album_Artist"))
                .or_else(|_| self.mpv.get_property::<String>("metadata/by-key/album_artist"))
                .ok()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
        } else {
            None
        };

        let track_album = if has_path {
            self.mpv
                .get_property::<String>("metadata/by-key/Album")
                .or_else(|_| self.mpv.get_property::<String>("metadata/by-key/ALBUM"))
                .or_else(|_| self.mpv.get_property::<String>("metadata/by-key/album"))
                .ok()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
        } else {
            None
        };

        let paused = if !has_path {
            true
        } else {
            self.mpv.get_property("pause").unwrap_or(true)
        };

        PlaybackSnapshot {
            path: if has_path { self.path.clone() } else { None },
            paused,
            position_seconds: if has_path { self.mpv.get_property("time-pos").ok() } else { None },
            duration_seconds: if has_path { self.mpv.get_property("duration").ok() } else { None },
            volume: self.mpv.get_property("volume").unwrap_or(100.0),
            speed: self.mpv.get_property("speed").unwrap_or(1.0),
            session: None,
            eof_reached: if has_path { self.mpv.get_property::<bool>("eof-reached").ok() } else { None },
            track_title,
            track_artist,
            track_album,
        }
    }
}

impl PlaybackBackend for MpvBackend {
    fn capabilities(&self) -> PlaybackCapabilities {
        PlaybackCapabilities {
            backend: "libmpv".to_owned(),
            available: true,
            audio: true,
            video_output: true,
            reason: None,
        }
    }

    fn load(&mut self, path: &str) -> Result<PlaybackSnapshot, String> {
        self.mpv
            .command("loadfile", &[path, "replace"])
            .map_err(debug_error)?;
        let _ = self.mpv.set_property("pause", false);
        self.path = Some(path.to_owned());
        let _ = self.apply_dsp();
        Ok(self.read_snapshot())
    }

    fn toggle_pause(&mut self) -> Result<PlaybackSnapshot, String> {
        let paused = self.mpv.get_property::<bool>("pause").unwrap_or(false);
        self.mpv
            .set_property("pause", !paused)
            .map_err(debug_error)?;
        Ok(self.read_snapshot())
    }

    fn pause(&mut self) -> Result<PlaybackSnapshot, String> {
        let _ = self.mpv.set_property("pause", true);
        Ok(self.read_snapshot())
    }

    fn resume(&mut self) -> Result<PlaybackSnapshot, String> {
        let _ = self.mpv.set_property("pause", false);
        Ok(self.read_snapshot())
    }

    fn seek(&mut self, seconds: f64) -> Result<PlaybackSnapshot, String> {
        self.mpv
            .set_property("time-pos", seconds.max(0.0))
            .map_err(debug_error)?;
        Ok(self.read_snapshot())
    }

    fn set_volume(&mut self, volume: f64) -> Result<PlaybackSnapshot, String> {
        self.mpv
            .set_property("volume", clamp_volume(volume))
            .map_err(debug_error)?;
        Ok(self.read_snapshot())
    }

    fn set_speed(&mut self, speed: f64) -> Result<PlaybackSnapshot, String> {
        self.mpv
            .set_property("speed", speed.clamp(0.25, 4.0))
            .map_err(debug_error)?;
        Ok(self.read_snapshot())
    }

    fn snapshot(&mut self) -> Result<PlaybackSnapshot, String> {
        Ok(self.read_snapshot())
    }

    fn set_dsp_config(&mut self, config: &DspConfig) -> Result<(), String> {
        self.current_dsp = Some(config.clone());
        self.apply_dsp()
    }

    fn get_audio_devices(&self) -> Result<Vec<AudioDeviceItem>, String> {
        let current_device = self
            .mpv
            .get_property::<String>("audio-device")
            .unwrap_or_else(|_| "auto".to_string());

        let mut items = Vec::new();
        items.push(AudioDeviceItem {
            name: "auto".to_string(),
            description: "Predeterminado del sistema (Auto)".to_string(),
            is_active: current_device == "auto",
        });

        #[cfg(windows)]
        {
            let win_devices = enumerate_windows_audio_endpoints();
            for (wasapi_name, desc) in win_devices {
                let is_active = current_device == wasapi_name || current_device == desc;
                items.push(AudioDeviceItem {
                    name: wasapi_name,
                    description: desc,
                    is_active,
                });
            }
        }

        Ok(items)
    }

    fn set_audio_device(&mut self, device_name: &str) -> Result<(), String> {
        if self.current_audio_device.as_deref() == Some(device_name) {
            return Ok(());
        }
        self.mpv
            .set_property("audio-device", device_name)
            .map_err(debug_error)?;
        self.current_audio_device = Some(device_name.to_owned());
        Ok(())
    }

    fn set_dsp_bypass(&mut self, bypass: bool) -> Result<(), String> {
        if self.dsp_bypass == bypass {
            return Ok(());
        }
        self.dsp_bypass = bypass;
        self.apply_dsp()
    }
}

#[cfg(windows)]
fn enumerate_windows_audio_endpoints() -> Vec<(String, String)> {
    use windows::Win32::Media::Audio::{
        eRender, DEVICE_STATE_ACTIVE, IMMDeviceEnumerator, MMDeviceEnumerator,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CLSCTX_ALL, STGM_READ,
    };
    use windows::Win32::UI::Shell::PropertiesSystem::PROPERTYKEY;

    let mut list = Vec::new();

    unsafe {
        let Ok(_com) = crate::infrastructure::windows_com::ComApartment::multithreaded() else { return list; };
        if let Ok(enumerator) = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL) {
            if let Ok(collection) = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) {
                if let Ok(count) = collection.GetCount() {
                    let pkey = PROPERTYKEY {
                        fmtid: windows::core::GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),
                        pid: 14,
                    };
                    for i in 0..count {
                        if let Ok(device) = collection.Item(i) {
                            if let Ok(props) = device.OpenPropertyStore(STGM_READ) {
                                if let Ok(val) = props.GetValue(&pkey) {
                                    let desc = val.to_string();
                                    // Virtual inputs are required for internal playback to enter
                                    // the global bridge. Physical output filtering lives in the UI.
                                    if !desc.is_empty() && !desc.starts_with('{') {
                                        let Ok(id) = device.GetId() else { continue; };
                                        let endpoint_id = id.to_string().ok();
                                        windows::Win32::System::Com::CoTaskMemFree(Some(id.0.cast()));
                                        let Some(endpoint_id) = endpoint_id else { continue; };
                                        let wasapi_name = format!("wasapi/{}", endpoint_id);
                                        list.push((wasapi_name, desc));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    list
}

fn build_af_filter_string(config: &DspConfig) -> String {
    if !config.enabled {
        return "".to_string();
    }

    let mut filters: Vec<String> = Vec::new();

    // 0. Normalización de Volumen Acústica y Dinámica (EBU R128 / ReplayGain)
    if config.volume_normalization {
        filters.push("dynaudnorm=f=150:g=15:p=0.95:m=10.0:r=0.9:b=1".to_string());
    }

    // 1. Ganancia Maestro / Preamp Limpio (Ajuste de ganancia base sin sobrecargar etapas)
    let p_db = config.preamp_db.clamp(-12.0, 12.0);
    if p_db.abs() > 0.05 {
        let p_linear = 10f64.powf(p_db / 20.0);
        filters.push(format!("volume={:.3}", p_linear));
    }

    // 2. Ecualizador Paramétrico (10 Bandas con factor Q = 1.527)
    for band in &config.bands {
        if band.gain_db.abs() > 0.05 {
            filters.push(format!(
                "equalizer=f={:.1}:t=q:w=1.527:g={:.2}",
                band.freq, band.gain_db
            ));
        }
    }

    // 3. Claridad / Fidelidad Armónica (FxSound Aural Enhancer style)
    // Proporciona aire y brillo en agudos sin provocar sibilancias ni distorsión áspera.
    if config.effects.clarity > 0.01 {
        let clarity_val = config.effects.clarity.clamp(0.0, 10.0);
        let air_gain = clarity_val * 0.45;
        let presence_gain = clarity_val * 0.30;
        filters.push(format!("highshelf=f=7500:t=q:w=0.707:g={:.2}", air_gain));
        filters.push(format!("equalizer=f=3500:t=q:w=1.2:g={:.2}", presence_gain));
    }

    // 4. Espacialidad y Ambiente (FxSound Lex/Dly)
    // Difusión ambiental sutil previa al procesamiento de graves para que no retrase los bombos.
    if config.effects.ambience > 0.01 {
        let amb_val = config.effects.ambience.clamp(0.0, 10.0);
        let delay_ms = 8.0 + (amb_val * 1.4);
        let feedback_val = (0.04 + (amb_val * 0.015)).clamp(0.0, 0.20);
        let crossfeed_val = (0.04 + (amb_val * 0.015)).clamp(0.0, 0.20);
        filters.push(format!(
            "stereowiden=delay={:.1}:feedback={:.2}:crossfeed={:.2}:drymix=0.92",
            delay_ms, feedback_val, crossfeed_val
        ));
    }

    // 5. Sonido Envolvente 3D (FxSound Wide32 Mid-Side Expansion)
    // Expansión estéreo aplicada antes de los graves para que el ensanchamiento no toque el sub-bajo.
    if config.effects.surround > 0.01 {
        let surround_val = config.effects.surround.clamp(0.0, 10.0);
        let stereo_coeff = 1.0 + (surround_val * 0.08);
        filters.push(format!("extrastereo=m={:.2}", stereo_coeff));
    }

    // 6. HyperBass / Refuerzo de Graves (FxSound Play32 exact architecture)
    // CRÍTICO: En FxSound (Play32.c), el Bass Boost se ejecuta DESPUÉS del Surround y del Ambiente.
    // Esto garantiza que los graves permanezcan 100% centrados y enfocados en fase (Dual-Mono),
    // con la frecuencia central exacta de FxSound (90.0 Hz, Q = 2.5) y pegada sub-grave en 55 Hz (Q = 2.2).
    // Jamás se dispersa hacia los laterales ni ensucia la escena estéreo.
    if config.effects.bass_boost > 0.01 {
        let bass_val = config.effects.bass_boost.clamp(0.0, 10.0);
        let bass_gain = bass_val * 0.90;
        let sub_gain = bass_val * 0.65;
        filters.push(format!("equalizer=f=90:t=q:w=2.5:g={:.2}", bass_gain));
        filters.push(format!("equalizer=f=55:t=q:w=2.2:g={:.2}", sub_gain));
    }

    // 7. Dynamic Boost & Maximizer (FxSound Maxi32 architecture al final de la cadena)
    // Fase A: Compresor ascendente suave de codo ancho (soft-knee RMS) para densificar
    // pasajes tenues y aumentar la sonoridad aparente sin bombeo brusco.
    let dyn_val = config.effects.dynamic_boost.clamp(0.0, 10.0);
    if dyn_val > 0.01 {
        let thresh_db = -8.0 - (dyn_val * 0.8);
        let thresh_linear = 10f64.powf(thresh_db / 20.0);
        let ratio = 1.3 + (dyn_val * 0.10);
        let makeup_linear = 1.1 + (dyn_val * 0.09);

        filters.push(format!(
            "acompressor=threshold={:.4}:ratio={:.2}:attack=8:release=70:makeup={:.2}:knee=2.8",
            thresh_linear, ratio, makeup_linear
        ));
    }

    // Fase B: Limitador de picos predictivo con ventana lookahead (FxSound 33-sample lookahead)
    // limit=0.98 (-0.17 dBFS): asegura que NINGÚN pico toque 1.0 (clipping digital)
    // attack=7 ms: ventana lookahead para anticipar picos y suavizar transitorios
    // release=50 ms: caída rápida y natural
    // asc=0: sin compresión automática adicional
    filters.push("alimiter=limit=0.98:attack=7:release=50:asc=0".to_string());

    format!("lavfi=[{}]", filters.join(","))
}

fn debug_error(error: impl std::fmt::Debug) -> String {
    format!("Error de libmpv: {error:?}")
}

#[cfg(all(test, windows))]
mod routing_tests {
    use super::*;
    use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}};
    use std::time::{Duration, Instant};
    use crate::features::audio_relay::capture;
    use crate::infrastructure::media::passthru::PassthruService;

    #[test]
    #[ignore = "plays the provided WAV into an available virtual Windows endpoint"]
    fn internal_music_enters_virtual_loopback_without_double_dsp() {
        let file = std::env::var("PRISMA_AUDIO_PROBE_INTERNAL_FILE").expect("Provide an owned WAV test clip");
        let endpoint = PassthruService::list_endpoints().unwrap().into_iter()
            .find(|ep| ep.is_virtual).expect("Virtual endpoint unavailable");
        let mut player = MpvBackend::new().unwrap();
        let config: DspConfig = serde_json::from_value(serde_json::json!({
            "enabled":true,"preampDb":2,"bands":[],"volumeNormalization":false,
            "effects":{"clarity":0,"ambience":0,"surround":0,"dynamicBoost":0,"bassBoost":0}
        })).unwrap();
        player.set_dsp_config(&config).unwrap();
        assert!(!player.mpv.get_property::<String>("af").unwrap().is_empty());
        player.set_dsp_bypass(true).unwrap();
        player.set_dsp_config(&config).unwrap();
        assert!(player.mpv.get_property::<String>("af").unwrap().is_empty());
        player.set_dsp_bypass(false).unwrap();
        assert!(!player.mpv.get_property::<String>("af").unwrap().is_empty());
        player.set_audio_device(&format!("wasapi/{}", endpoint.id)).unwrap();
        player.set_volume(20.0).unwrap();
        let (sender, receiver) = std::sync::mpsc::sync_channel(8);
        capture::set_tap(Some(sender));
        let running = Arc::new(AtomicBool::new(true));
        let worker_running = running.clone();
        let capture_error = Arc::new(Mutex::new(None));
        let worker_error = capture_error.clone();
        let worker = std::thread::spawn(move || capture::standalone(worker_running,
            Arc::new(PassthruService::new()), Some(endpoint.id), worker_error));
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            player.load(&file).unwrap();
            let started = Instant::now();
            let mut nonzero = 0;
            while started.elapsed() < Duration::from_secs(8) {
                if let Ok(block) = receiver.recv_timeout(Duration::from_millis(30)) {
                    nonzero += block.samples.iter().filter(|sample| sample.abs() > 0.0001).count();
                }
            }
            assert!(nonzero > 48000, "Internal MPV audio did not reach the captured endpoint");
            assert!(capture_error.lock().unwrap().is_none());
            eprintln!("Internal MPV loopback: {nonzero} nonzero samples; DSP bypass/restore verified.");
        }));
        let _ = player.pause();
        running.store(false, Ordering::SeqCst);
        capture::set_tap(None);
        worker.join().unwrap();
        if let Err(error) = result { std::panic::resume_unwind(error); }
    }
}
