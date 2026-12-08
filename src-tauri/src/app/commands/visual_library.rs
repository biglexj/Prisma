use std::{collections::HashSet, path::Path};

use tauri::State;

use crate::{
    app::state::VisualLibraryState,
    features::{
        folder_session::classify_path,
        visual_library::{
            VisualFolderSource, VisualLibraryItem, VisualMediaKind,
            scan_visual_folder, scan_visual_folder_source,
        },
    },
    infrastructure::media_preview::{
        load_image_data_url, load_image_full_render_data_url, load_video_thumbnail_data_url,
    },
};

#[tauri::command]
pub fn visual_library_list_folders(
    kind: VisualMediaKind,
    state: State<'_, VisualLibraryState>,
) -> Result<Vec<VisualFolderSource>, String> {
    state.list(kind)
}

#[tauri::command]
pub fn visual_library_list_excluded_folders(
    kind: VisualMediaKind,
    state: State<'_, VisualLibraryState>,
) -> Result<Vec<VisualFolderSource>, String> {
    state.list_excluded(kind)
}

#[tauri::command]
pub async fn visual_library_add_folder(
    path: String,
    kind: VisualMediaKind,
    state: State<'_, VisualLibraryState>,
) -> Result<VisualFolderSource, String> {
    let owned_state = state.inner().clone();
    let excluded_paths = owned_state.excluded_paths(kind)?;
    let source = scan_source_in_background(path, kind, excluded_paths).await?;
    owned_state.upsert(source)
}

#[tauri::command]
pub async fn visual_library_add_excluded_folder(
    path: String,
    kind: VisualMediaKind,
    state: State<'_, VisualLibraryState>,
) -> Result<VisualFolderSource, String> {
    let owned_state = state.inner().clone();
    let source = scan_source_in_background(path, kind, vec![]).await?;
    owned_state.upsert_excluded(source)
}

#[tauri::command]
pub async fn visual_library_rescan_folder(
    path: String,
    kind: VisualMediaKind,
    state: State<'_, VisualLibraryState>,
) -> Result<VisualFolderSource, String> {
    let owned_state = state.inner().clone();
    let excluded_paths = owned_state.excluded_paths(kind)?;
    let source = scan_source_in_background(path, kind, excluded_paths).await?;
    owned_state.upsert(source)
}

#[tauri::command]
pub fn visual_library_remove_folder(
    path: String,
    kind: VisualMediaKind,
    state: State<'_, VisualLibraryState>,
) -> Result<Vec<VisualFolderSource>, String> {
    state.remove(&path, kind)
}

#[tauri::command]
pub fn visual_library_remove_excluded_folder(
    path: String,
    kind: VisualMediaKind,
    state: State<'_, VisualLibraryState>,
) -> Result<Vec<VisualFolderSource>, String> {
    state.remove_excluded(&path, kind)
}

#[tauri::command]
pub async fn visual_library_list_items(
    kind: VisualMediaKind,
    state: State<'_, VisualLibraryState>,
) -> Result<Vec<VisualLibraryItem>, String> {
    let paths = state.paths(kind)?;
    let excluded_paths = state.excluded_paths(kind)?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut seen = HashSet::new();
        let mut items = Vec::new();
        for path in paths {
            if let Ok(scan) = scan_visual_folder(Path::new(&path), kind, &excluded_paths) {
                for item in scan.items {
                    if seen.insert(item.path.clone()) {
                        items.push(item);
                    }
                }
            }
        }
        items.sort_by(|left, right| right.modified_at_millis.cmp(&left.modified_at_millis));
        items
    })
    .await
    .map_err(|error| format!("No se pudo completar el escaneo visual: {error}"))
}

#[tauri::command]
pub async fn visual_library_image_preview(path: String) -> Result<Option<String>, String> {
    let _permit = crate::infrastructure::media_preview::VISUAL_PREVIEW_SEMAPHORE
        .acquire()
        .await
        .map_err(|error| format!("Error en semáforo de previsualizaciones: {error}"))?;

    tauri::async_runtime::spawn_blocking(move || {
        let canonical_path = Path::new(&path)
            .canonicalize()
            .map_err(|error| format!("No se pudo abrir el elemento visual: {error}"))?;
        if !canonical_path.is_file() {
            return Err("La ruta indicada no corresponde a un archivo compatible.".to_owned());
        }
        let family = classify_path(&canonical_path);
        if family == Some(VisualMediaKind::Image.family()) {
            Ok(load_image_data_url(&canonical_path))
        } else if family == Some(VisualMediaKind::Video.family()) {
            Ok(load_video_thumbnail_data_url(&canonical_path))
        } else {
            Err("La ruta indicada no corresponde a una imagen o vídeo compatible.".to_owned())
        }
    })
    .await
    .map_err(|error| format!("No se pudo preparar la vista previa: {error}"))?
}

#[tauri::command]
pub async fn visual_library_image_render(path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let canonical_path = Path::new(&path)
            .canonicalize()
            .map_err(|error| format!("No se pudo abrir la imagen: {error}"))?;
        if !canonical_path.is_file() {
            return Err("La ruta indicada no corresponde a un archivo válido.".to_owned());
        }
        load_image_full_render_data_url(&canonical_path)
    })
    .await
    .map_err(|error| format!("Error en tarea de decodificación: {error}"))?
}

async fn scan_source_in_background(
    path: String,
    kind: VisualMediaKind,
    excluded_paths: Vec<String>,
) -> Result<VisualFolderSource, String> {
    tauri::async_runtime::spawn_blocking(move || {
        scan_visual_folder_source(Path::new(&path), kind, &excluded_paths)
    })
    .await
    .map_err(|error| format!("No se pudo completar el escaneo visual: {error}"))?
}

#[tauri::command]
pub async fn show_in_file_manager(path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let clean_path = path.trim_start_matches(r"\\?\").trim_start_matches(r"\\?\UNC\").to_string();
        #[cfg(target_os = "windows")]
        {
            use std::process::Command;
            let win_path = clean_path.replace('/', "\\");
            let target = Path::new(&win_path);
            if target.is_file() {
                let _ = Command::new("explorer")
                    .arg("/select,")
                    .arg(&win_path)
                    .spawn();
            } else if target.is_dir() {
                let _ = Command::new("explorer")
                    .arg(&win_path)
                    .spawn();
            } else if let Some(parent) = target.parent() {
                let parent_str = parent.to_string_lossy().to_string();
                let _ = Command::new("explorer")
                    .arg(&parent_str)
                    .spawn();
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let target = Path::new(&clean_path);
            let _ = target;
        }
        Ok(())
    })
    .await
    .map_err(|e| format!("Error al abrir explorador de archivos: {e}"))?
}

#[tauri::command]
pub async fn open_in_file_manager(path: String) -> Result<(), String> {
    show_in_file_manager(path).await
}

#[tauri::command]
pub async fn open_path_with_default_app(path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let clean_path = path.trim_start_matches(r"\\?\").trim_start_matches(r"\\?\UNC\").to_string();
        #[cfg(target_os = "windows")]
        {
            use std::process::Command;
            let win_path = clean_path.replace('/', "\\");
            Command::new("cmd")
                .args(["/C", "start", "", &win_path])
                .spawn()
                .map_err(|e| format!("Error al abrir archivo con la aplicación predeterminada: {e}"))?;
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = clean_path;
        }
        Ok(())
    })
    .await
    .map_err(|e| format!("Error en runtime al abrir archivo: {e}"))?
}

#[tauri::command]
pub async fn open_external_url(url: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let clean_url = url.trim().to_string();
        if !clean_url.starts_with("http://") && !clean_url.starts_with("https://") && !clean_url.starts_with("mailto:") {
            return Err("URL no válida o protocolo no permitido".to_string());
        }

        #[cfg(target_os = "windows")]
        {
            use std::process::Command;
            Command::new("rundll32")
                .args(["url.dll,FileProtocolHandler", &clean_url])
                .spawn()
                .map_err(|e| format!("Error al abrir URL externa: {e}"))?;
        }

        #[cfg(not(target_os = "windows"))]
        {
            let _ = &clean_url;
        }

        Ok(())
    })
    .await
    .map_err(|e| format!("Error en runtime al abrir URL: {e}"))?
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SubtitleTrackMeta {
    pub label: String,
    pub path: String,
    pub format: String,
    pub language: Option<String>,
}

/// Busca archivos de subtítulos externos (.srt, .vtt, .ass, .ssa) en la misma carpeta del vídeo.
#[tauri::command]
pub async fn video_get_subtitles(video_path: String) -> Result<Vec<SubtitleTrackMeta>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let clean = video_path.trim_start_matches(r"\\?\");
        let video_p = Path::new(clean);
        let parent = match video_p.parent() {
            Some(p) => p,
            None => return Ok(Vec::new()),
        };

        let stem = match video_p.file_stem().and_then(|s| s.to_str()) {
            Some(s) => s.to_lowercase(),
            None => return Ok(Vec::new()),
        };

        let mut tracks = Vec::new();
        let sub_exts = ["srt", "vtt", "ass", "ssa", "sub"];

        if let Ok(entries) = std::fs::read_dir(parent) {
            for entry in entries.flatten() {
                let p = entry.path();
                if !p.is_file() {
                    continue;
                }
                if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
                    let ext_lower = ext.to_lowercase();
                    if sub_exts.contains(&ext_lower.as_str()) {
                        if let Some(file_name) = p.file_name().and_then(|f| f.to_str()) {
                            let name_lower = file_name.to_lowercase();
                            if name_lower.starts_with(&stem) {
                                let label = p
                                    .file_stem()
                                    .and_then(|s| s.to_str())
                                    .unwrap_or("Subtítulo")
                                    .to_string();

                                let lang = if name_lower.contains(".es.")
                                    || name_lower.contains("spanish")
                                    || name_lower.contains("español")
                                {
                                    Some("Español".to_string())
                                } else if name_lower.contains(".en.")
                                    || name_lower.contains("english")
                                    || name_lower.contains("inglés")
                                {
                                    Some("Inglés".to_string())
                                } else {
                                    None
                                };

                                tracks.push(SubtitleTrackMeta {
                                    label: lang.clone().unwrap_or(label),
                                    path: p.to_string_lossy().into_owned(),
                                    format: ext_lower,
                                    language: lang,
                                });
                            }
                        }
                    }
                }
            }
        }

        Ok(tracks)
    })
    .await
    .map_err(|e| format!("Error en tarea de subtítulos: {e}"))?
}

/// Lee un archivo SRT/VTT externo y lo devuelve como contenido WebVTT compatible con <track>.
#[tauri::command]
pub async fn video_read_subtitle_vtt(subtitle_path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let clean = subtitle_path.trim_start_matches(r"\\?\");
        let bytes = std::fs::read(clean)
            .map_err(|e| format!("No se pudo leer el archivo de subtítulos: {e}"))?;

        let text = String::from_utf8_lossy(&bytes);

        if text.trim_start().starts_with("WEBVTT") {
            return Ok(text.into_owned());
        }

        let mut vtt = String::from("WEBVTT\n\n");
        for line in text.lines() {
            if line.contains("-->") {
                let converted = line.replace(',', ".");
                vtt.push_str(&converted);
            } else {
                vtt.push_str(line);
            }
            vtt.push('\n');
        }

        Ok(vtt)
    })
    .await
    .map_err(|e| format!("Error al leer subtítulos: {e}"))?
}

/// Metadatos de una pista de audio detectada por ffprobe.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct AudioTrackMeta {
    pub index: usize,
    pub label: String,
    pub language: Option<String>,
    pub codec: Option<String>,
    pub channels: Option<u32>,
}

/// Lee las pistas de audio del archivo de vídeo usando ffprobe.
/// Devuelve la lista de pistas encontradas, o un error descriptivo si ffprobe no está disponible.
#[tauri::command]
pub async fn video_get_audio_tracks(path: String) -> Result<Vec<AudioTrackMeta>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let clean = path.trim_start_matches(r"\\?\");

        // Intentar localizar ffprobe en PATH o en ubicaciones conocidas de Windows
        let ffprobe_candidates: Vec<String> = crate::infrastructure::converter::find_ffprobe_binary().into_iter().map(|p| p.to_string_lossy().into_owned()).collect();


        let mut output = None;
        for candidate in &ffprobe_candidates {
            if candidate.is_empty() {
                continue;
            }

            let mut cmd = std::process::Command::new(candidate);
            cmd.args([
                "-v", "quiet",
                "-print_format", "json",
                "-show_streams",
                "-select_streams", "a",
                clean,
            ]);

            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
            }

            if let Ok(out) = cmd.output() {
                if out.status.success() {
                    output = Some(out.stdout);
                    break;
                }
            }
        }

        let raw = output.ok_or_else(|| {
            "ffprobe no encontrado. Instala ffmpeg para detectar pistas de audio.".to_string()
        })?;

        let json: serde_json::Value = serde_json::from_slice(&raw)
            .map_err(|e| format!("Error al parsear salida de ffprobe: {e}"))?;

        let streams = json["streams"]
            .as_array()
            .ok_or_else(|| "ffprobe no devolvió streams".to_string())?;

        let mut tracks: Vec<AudioTrackMeta> = Vec::new();
        for (i, stream) in streams.iter().enumerate() {
            let lang = stream["tags"]["language"]
                .as_str()
                .or_else(|| stream["tags"]["LANGUAGE"].as_str())
                .map(|s| s.to_string());

            let title = stream["tags"]["title"]
                .as_str()
                .or_else(|| stream["tags"]["TITLE"].as_str())
                .map(|s| s.to_string());

            let codec = stream["codec_name"].as_str().map(|s| s.to_uppercase());

            let channels = stream["channels"].as_u64().map(|c| c as u32);

            // Construir etiqueta legible
            let label = if let Some(t) = &title {
                t.clone()
            } else {
                let mut parts = vec![format!("Pista {}", i + 1)];
                if let Some(ref l) = lang {
                    if l != "und" {
                        parts.push(l.to_uppercase());
                    }
                }
                if let Some(ref c) = codec {
                    parts.push(c.clone());
                }
                if let Some(ch) = channels {
                    let ch_label = match ch {
                        1 => "Mono".to_string(),
                        2 => "Estéreo".to_string(),
                        6 => "5.1".to_string(),
                        8 => "7.1".to_string(),
                        n => format!("{n} ch"),
                    };
                    parts.push(ch_label);
                }
                parts.join(" · ")
            };

            tracks.push(AudioTrackMeta {
                index: i,
                label,
                language: lang,
                codec,
                channels,
            });
        }

        Ok(tracks)
    })
    .await
    .map_err(|e| format!("Error al consultar pistas de audio: {e}"))?
}

/// Extrae una pista de audio específica del vídeo a un archivo temporal rápido (.m4a / .mp3) para reproducirla en sincronía.
#[tauri::command]
pub async fn video_extract_audio_track(path: String, track_index: usize) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let clean = path.trim_start_matches(r"\\?\");

        let ffprobe_candidates: Vec<String> = crate::infrastructure::converter::find_ffmpeg_binary().into_iter().map(|p| p.to_string_lossy().into_owned()).collect();


        let temp_dir = std::env::temp_dir().join("prisma_audio_tracks");
        let _ = std::fs::create_dir_all(&temp_dir);

        use std::hash::{DefaultHasher, Hasher};
        let mut hasher = DefaultHasher::new();
        hasher.write(clean.as_bytes());
        hasher.write_usize(track_index);
        let hash = hasher.finish();

        let out_file = temp_dir.join(format!("track_{}_{}.m4a", hash, track_index));

        // Si ya existe y no está vacío, reutilizarlo inmediatamente
        if out_file.exists() && out_file.metadata().map(|m| m.len() > 0).unwrap_or(false) {
            return Ok(out_file.to_string_lossy().into_owned());
        }

        let mut success = false;
        for candidate in &ffprobe_candidates {
            if candidate.is_empty() {
                continue;
            }

            // Intento: Copia directa o extracción a AAC rápido
            let mut cmd = std::process::Command::new(candidate);
            cmd.args([
                "-y",
                "-i", clean,
                "-map", &format!("0:a:{}", track_index),
                "-c:a", "aac",
                "-b:a", "192k",
                &out_file.to_string_lossy(),
            ]);

            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
            }

            if let Ok(status) = cmd.status() {
                if status.success() && out_file.exists() {
                    success = true;
                    break;
                }
            }
        }

        if success {
            Ok(out_file.to_string_lossy().into_owned())
        } else {
            Err("No se pudo extraer la pista de audio con ffmpeg".to_string())
        }
    })
    .await
    .map_err(|e| format!("Error al extraer pista de audio: {e}"))?
}

#[tauri::command]
pub fn visual_library_sync_pip_icon(app: tauri::AppHandle) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use tauri::Manager;
        use windows::Win32::Foundation::{BOOL, HWND, LPARAM, WPARAM};
        use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND};
        use windows::Win32::UI::WindowsAndMessaging::{
            EnumWindows, GetClassNameW, GetWindowTextW, GetWindowThreadProcessId, SendMessageTimeoutW,
            ICON_BIG, ICON_SMALL, SMTO_ABORTIFHUNG, WM_GETICON, WM_SETICON,
        };

        // PiP belongs to our WebView2 browser process, not to every Chrome window.
        let (browser_sender, browser_receiver) = std::sync::mpsc::channel();
        if let Some(main) = app.get_webview_window("main") {
            let _ = main.with_webview(move |webview| unsafe {
                let mut pid = 0;
                if let Ok(core) = webview.controller().CoreWebView2() {
                    let _ = core.BrowserProcessId(&mut pid);
                }
                let _ = browser_sender.send(pid);
            });
        }
        std::thread::spawn(move || {
            let browser_pid = browser_receiver.recv_timeout(std::time::Duration::from_secs(2)).unwrap_or(0);
            if browser_pid == 0 { return; }
            // Se espera 120ms para que Chromium instancie la ventana flotante PiP
            std::thread::sleep(std::time::Duration::from_millis(120));

            unsafe {
                let mut hicon_big: usize = 0;
                let mut hicon_small: usize = 0;

                if let Some(main_win) = app.get_webview_window("main") {
                    if let Ok(hwnd) = main_win.hwnd() {
                        let h = HWND(hwnd.0 as _);
                        let mut res = 0;
                        let _ = SendMessageTimeoutW(
                            h,
                            WM_GETICON,
                            WPARAM(ICON_BIG as usize),
                            LPARAM(0),
                            SMTO_ABORTIFHUNG,
                            500,
                            Some(&mut res),
                        );
                        hicon_big = res;
                        let _ = SendMessageTimeoutW(
                            h,
                            WM_GETICON,
                            WPARAM(ICON_SMALL as usize),
                            LPARAM(0),
                            SMTO_ABORTIFHUNG,
                            500,
                            Some(&mut res),
                        );
                        hicon_small = res;
                    }
                }

                if hicon_big == 0 && hicon_small == 0 {
                    return;
                }

                struct EnumData {
                    icon_big: usize,
                    icon_small: usize,
                    browser_pid: u32,
                }

                let mut data = EnumData {
                    icon_big: hicon_big,
                    icon_small: if hicon_small != 0 { hicon_small } else { hicon_big },
                    browser_pid,
                };

                unsafe extern "system" fn enum_windows_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
                    unsafe {
                        let data = &*(lparam.0 as *const EnumData);
                        let mut pid = 0;
                        GetWindowThreadProcessId(hwnd, Some(&mut pid));
                        if pid != data.browser_pid { return BOOL(1); }

                        let mut class_buf = [0u16; 256];
                        let len_c = GetClassNameW(hwnd, &mut class_buf);
                        let class_name = String::from_utf16_lossy(&class_buf[..len_c as usize]);

                        let mut text_buf = [0u16; 256];
                        let len_t = GetWindowTextW(hwnd, &mut text_buf);
                        let title = String::from_utf16_lossy(&text_buf[..len_t as usize]).to_lowercase();

                        if class_name.contains("Chrome_WidgetWin") && (
                            title.contains("imagen en imagen")
                            || title.contains("picture in picture")
                            || title.contains("picture-in-picture")) {
                            // Keep native rounding attached to the HWND through Chromium's
                            // closing transition, rather than relying only on its content mask.
                            let preference = DWMWCP_ROUND;
                            let _ = DwmSetWindowAttribute(
                                hwnd, DWMWA_WINDOW_CORNER_PREFERENCE,
                                &preference as *const _ as *const std::ffi::c_void,
                                std::mem::size_of_val(&preference) as u32,
                            );
                            let mut res = 0;
                            let _ = SendMessageTimeoutW(
                                hwnd,
                                WM_SETICON,
                                WPARAM(ICON_BIG as usize),
                                LPARAM(data.icon_big as isize),
                                SMTO_ABORTIFHUNG,
                                500,
                                Some(&mut res),
                            );
                            let _ = SendMessageTimeoutW(
                                hwnd,
                                WM_SETICON,
                                WPARAM(ICON_SMALL as usize),
                                LPARAM(data.icon_small as isize),
                                SMTO_ABORTIFHUNG,
                                500,
                                Some(&mut res),
                            );
                        }

                        BOOL(1)
                    }
                }

                let _ = EnumWindows(Some(enum_windows_proc), LPARAM(&mut data as *mut _ as isize));
            }
        });
    }
    Ok(())
}

#[tauri::command]
pub async fn visual_library_scan_duplicates(
    kind: VisualMediaKind,
    options: crate::features::visual_library::DuplicateScanOptions,
    library_state: State<'_, VisualLibraryState>,
) -> Result<Vec<crate::features::visual_library::DuplicateGroup>, String> {
    let scan_paths = {
        let mut p = Vec::new();
        if let Some(ref b) = options.base_folder {
            p.push(b.clone());
        }
        if let Some(ref t) = options.target_folder {
            p.push(t.clone());
        }
        if !p.is_empty() {
            p
        } else if !options.paths.is_empty() {
            options.paths.clone()
        } else {
            library_state.paths(kind)?
        }
    };
    let excluded_paths = library_state.excluded_paths(kind)?;

    tauri::async_runtime::spawn_blocking(move || {
        let mut seen = HashSet::new();
        let mut items = Vec::new();
        for path in scan_paths {
            if let Ok(scan) = scan_visual_folder(Path::new(&path), kind, &excluded_paths) {
                for item in scan.items {
                    if seen.insert(item.path.clone()) {
                        items.push(item);
                    }
                }
            }
        }
        Ok(crate::features::visual_library::scan_duplicates(items, options, None))
    })
    .await
    .map_err(|e| format!("Error en runtime al escanear duplicados: {e}"))?
}

fn move_file_cross_volume(src: &Path, dest: &Path) -> std::io::Result<()> {
    if std::fs::rename(src, dest).is_ok() {
        return Ok(());
    }
    std::fs::copy(src, dest)?;
    std::fs::remove_file(src)?;
    Ok(())
}

/// Reemplaza la copia de menor calidad en la carpeta base con la versión HD/4K de la carpeta a depurar.
/// La versión base anterior se envía de forma segura a la Papelera de Reciclaje.
/// La versión duplicada se elimina/recicla de la carpeta origen.
#[tauri::command]
pub async fn visual_library_replace_duplicate(
    base_path: String,
    high_res_path: String,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let clean_base = crate::features::folder_session::clean_path_str(&base_path);
        let clean_high_res = crate::features::folder_session::clean_path_str(&high_res_path);

        let base_p = Path::new(&clean_base);
        let high_res_p = Path::new(&clean_high_res);

        let base_canonical = base_p
            .canonicalize()
            .map_err(|e| format!("No se pudo encontrar el archivo base: {e}"))?;
        let high_res_canonical = high_res_p
            .canonicalize()
            .map_err(|e| format!("No se pudo encontrar el archivo de mayor resolución: {e}"))?;

        if !base_canonical.is_file() || !high_res_canonical.is_file() {
            return Err("Una de las rutas no es un archivo válido.".to_string());
        }

        let base_parent = base_canonical
            .parent()
            .ok_or_else(|| "Directorio base no encontrado.".to_string())?;

        let base_stem = base_canonical
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("image");

        let high_res_ext = high_res_canonical
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("jpg");

        // Nombre final en la carpeta base (preserva stem base con extensión de alta resolución)
        let target_dest = base_parent.join(format!("{base_stem}.{high_res_ext}"));
        let temp_dest = base_parent.join(format!("{base_stem}.upgrade_tmp"));

        // 1. Copiar primero al archivo temporal en la carpeta base
        std::fs::copy(&high_res_canonical, &temp_dest)
            .map_err(|e| format!("Error al copiar versión de alta resolución: {e}"))?;

        // 2. Enviar versión base previa a la Papelera de Reciclaje de Windows
        if let Err(e) = trash::delete(&base_canonical) {
            let _ = std::fs::remove_file(&temp_dest);
            return Err(format!("No se pudo enviar el archivo base a la papelera: {e}"));
        }

        // 3. Renombrar temporal al destino final
        if let Err(e) = std::fs::rename(&temp_dest, &target_dest) {
            let _ = std::fs::remove_file(&temp_dest);
            return Err(format!("Error al finalizar reemplazo en base: {e}"));
        }

        // 4. Enviar duplicado origen a la papelera (o eliminar directamente si es volumen extraíble sin papelera)
        let _ = trash::delete(&high_res_canonical).or_else(|_| std::fs::remove_file(&high_res_canonical));

        Ok(())
    })
    .await
    .map_err(|e| format!("Error interno al reemplazar duplicado: {e}"))?
}

/// Mueve archivos duplicados a una carpeta de destino especificada (ej. cuarentena o respaldo).
#[tauri::command]
pub async fn visual_library_move_duplicates(
    paths: Vec<String>,
    destination_dir: String,
) -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let clean_dest = crate::features::folder_session::clean_path_str(&destination_dir);
        let dest_p = Path::new(&clean_dest);

        if !dest_p.exists() {
            std::fs::create_dir_all(dest_p)
                .map_err(|e| format!("No se pudo crear la carpeta destino: {e}"))?;
        }

        let mut moved_count = 0usize;
        for raw in paths {
            let clean = crate::features::folder_session::clean_path_str(&raw);
            let src = Path::new(&clean);
            let Ok(canonical) = src.canonicalize() else {
                continue;
            };

            if !canonical.is_file() {
                continue;
            }

            let file_name = match canonical.file_name().and_then(|s| s.to_str()) {
                Some(name) => name.to_string(),
                None => continue,
            };

            let mut target_file = dest_p.join(&file_name);
            if target_file.exists() {
                let stem = Path::new(&file_name)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("file");
                let ext = Path::new(&file_name)
                    .extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or("");
                let mut counter = 1;
                while target_file.exists() {
                    let new_name = if ext.is_empty() {
                        format!("{stem}_{counter}")
                    } else {
                        format!("{stem}_{counter}.{ext}")
                    };
                    target_file = dest_p.join(new_name);
                    counter += 1;
                }
            }

            if move_file_cross_volume(&canonical, &target_file).is_ok() {
                moved_count += 1;
            }
        }

        Ok(moved_count)
    })
    .await
    .map_err(|e| format!("Error al mover duplicados: {e}"))?
}

#[tauri::command]
pub async fn video_get_playback_source(
    path: String,
) -> Result<crate::features::visual_library::VideoPlaybackSource, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let clean = path.trim_start_matches(r"\\?\");
        crate::features::visual_library::resolve_video_playback_source(Path::new(clean))
    })
    .await
    .map_err(|e| format!("Fallo en hilo de resolución de vídeo: {e}"))?
}

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderVisualItemsResult {
    pub folder_name: String,
    pub target_index: usize,
    pub items: Vec<VisualLibraryItem>,
}

#[tauri::command]
pub async fn visual_library_scan_folder_items(
    file_path: String,
    kind: VisualMediaKind,
) -> Result<FolderVisualItemsResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let clean_target = crate::features::folder_session::clean_path_str(&file_path);
        let path = Path::new(&clean_target);
        let canonical_file = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let parent = match canonical_file.parent() {
            Some(p) if p.is_dir() => p,
            _ => {
                let stem = canonical_file
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Elemento")
                    .to_string();
                return Ok(FolderVisualItemsResult {
                    folder_name: kind.label().to_string(),
                    target_index: 0,
                    items: vec![VisualLibraryItem {
                        title: stem,
                        path: clean_target,
                        source_path: String::new(),
                        relative_folder: kind.label().to_string(),
                        kind,
                        modified_at_millis: 0,
                        created_at_millis: 0,
                        size_bytes: 0,
                        is_excluded: false,
                    }],
                });
            }
        };

        let folder_name = parent
            .file_name()
            .and_then(|n| n.to_str())
            .filter(|n| !n.is_empty())
            .unwrap_or(kind.label())
            .to_string();

        let entries = match std::fs::read_dir(parent) {
            Ok(e) => e,
            Err(_) => {
                let stem = canonical_file
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Elemento")
                    .to_string();
                return Ok(FolderVisualItemsResult {
                    folder_name: folder_name.clone(),
                    target_index: 0,
                    items: vec![VisualLibraryItem {
                        title: stem,
                        path: clean_target,
                        source_path: String::new(),
                        relative_folder: folder_name,
                        kind,
                        modified_at_millis: 0,
                        created_at_millis: 0,
                        size_bytes: 0,
                        is_excluded: false,
                    }],
                });
            }
        };

        let mut collected: Vec<(std::path::PathBuf, String, u128, u128, u64)> = Vec::new();
        for entry in entries.flatten() {
            let p = entry.path();
            if !p.is_file() {
                continue;
            }
            if crate::features::folder_session::classify_path(&p) != Some(kind.family()) {
                continue;
            }
            let file_name = match p.file_name().and_then(|n| n.to_str()) {
                Some(n) => n,
                None => continue,
            };
            if file_name.starts_with('.') || file_name.starts_with('~') || file_name.starts_with('$') {
                continue;
            }
            let stem = p
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(file_name)
                .to_string();
            let meta = entry.metadata().ok();
            let mod_time = meta
                .as_ref()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_millis())
                .unwrap_or(0);
            let created_time = meta
                .as_ref()
                .and_then(|m| m.created().ok())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |duration| duration.as_millis());
            let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
            collected.push((p, stem, mod_time, created_time, size));
        }

        // Orden natural canónico correlativo
        collected.sort_by(|a, b| {
            let name_a = a.0.file_name().map(|n| n.to_string_lossy()).unwrap_or_default();
            let name_b = b.0.file_name().map(|n| n.to_string_lossy()).unwrap_or_default();
            crate::features::folder_session::compare_naturally(&name_a, &name_b)
        });

        let target_name_lower = canonical_file
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();

        let pos = collected.iter().position(|(p, _, _, _, _)| {
            p == &canonical_file
                || p.file_name().map(|n| n.to_string_lossy().to_lowercase()) == Some(target_name_lower.clone())
                || p.canonicalize().ok() == Some(canonical_file.clone())
        });

        let target_index = pos.unwrap_or(0);

        let parent_str = crate::features::folder_session::clean_path(parent);
        let items: Vec<VisualLibraryItem> = collected
            .into_iter()
            .map(|(p, stem, mod_time, created_time, size)| VisualLibraryItem {
                path: crate::features::folder_session::clean_path(&p),
                title: stem,
                source_path: parent_str.clone(),
                relative_folder: folder_name.clone(),
                kind,
                modified_at_millis: mod_time,
                created_at_millis: created_time,
                size_bytes: size,
                is_excluded: false,
            })
            .collect();

        Ok(FolderVisualItemsResult {
            folder_name,
            target_index,
            items,
        })
    })
    .await
    .map_err(|e| format!("Fallo en escaneo de elementos de carpeta visual: {e}"))?
}


