use serde::Serialize;
use std::path::{Path, PathBuf};

/// Raíz del ecosistema biglexj en este equipo (carpetas de desarrollo).
const DEFAULT_ECOSYSTEM_ROOT: &str = r"D:\Proyectos\biglexj";

/// Estado local de una aplicación del ecosistema.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EcosystemAppState {
    /// Identificador estable usado por la interfaz.
    pub id: String,
    /// El ejecutable está instalado en el equipo.
    pub installed: bool,
    /// Ruta del ejecutable encontrado.
    pub path: Option<String>,
    /// El código fuente está presente en la raíz del ecosistema.
    pub has_source: bool,
    /// Ruta de la carpeta con el código fuente.
    pub source_path: Option<String>,
}

/// Definición de una app de escritorio: dónde se instala y dónde vive su código.
struct EcosystemAppEntry {
    id: &'static str,
    /// Carpetas candidatas de instalación (en %LOCALAPPDATA%\Programs y %ProgramFiles%).
    install_dirs: &'static [&'static str],
    /// Ejecutables candidatos dentro de esas carpetas.
    exes: &'static [&'static str],
    /// Carpeta del repositorio dentro de la raíz del ecosistema.
    source_dir: Option<&'static str>,
}

const ECOSYSTEM_APPS: &[EcosystemAppEntry] = &[
    EcosystemAppEntry {
        id: "aurora-synapse",
        install_dirs: &["Aurora Synapse", "AuroraSynapse"],
        exes: &["aurora-synapse.exe", "AuroraSynapse.exe"],
        source_dir: Some("Aurora-Synapse"),
    },
    EcosystemAppEntry {
        id: "ely-intelligence",
        install_dirs: &["Ely Intelligence", "ElyIntelligence"],
        exes: &["ely-intelligence.exe", "ElyIntelligence.exe"],
        source_dir: None,
    },
    EcosystemAppEntry {
        id: "davinci-flow",
        install_dirs: &["DaVinciFlow", "DaVinci Flow"],
        exes: &["DaVinciFlow.exe", "davinci-flow.exe"],
        source_dir: Some("DaVinciFlow"),
    },
    EcosystemAppEntry {
        id: "davinci-exportador",
        install_dirs: &["DaVinciExportador", "DaVinci Exportador"],
        exes: &["DaVinciExportador.exe", "DaVinci Exportador.exe"],
        source_dir: Some("DaVinci-Exportador"),
    },
    EcosystemAppEntry {
        id: "luna-fetch",
        install_dirs: &["LunaFetch", "Luna Fetch"],
        exes: &["LunaFetch.exe"],
        source_dir: Some("Luna---Fetch"),
    },
    EcosystemAppEntry {
        id: "gallery-dl-gui",
        install_dirs: &["GalleryDL-GUI", "Gallery-DL GUI"],
        exes: &["GalleryDL-GUI.exe"],
        source_dir: Some("Gallery-DL-GUI"),
    },
    EcosystemAppEntry {
        id: "prisma-upscaler",
        install_dirs: &["PrismaUpscaler", "prisma-upscaler", "PrismaUpscalerCLI"],
        exes: &["prisma-upscaler.exe", "prisma-upscaler-desktop.exe", "prisma-upscaler-cli.exe"],
        source_dir: Some("Prisma-Upscaler"),
    },
    EcosystemAppEntry {
        id: "lyraflow",
        install_dirs: &["LyraFlow"],
        exes: &["LyraFlow.exe"],
        source_dir: Some("LyraFlow"),
    },
    EcosystemAppEntry {
        id: "ely-tesia",
        install_dirs: &["Ely-Tesia", "ElyTesia"],
        exes: &["ElyTesia.exe", "Ely-Tesia.exe"],
        source_dir: Some("Ely-Tesia"),
    },
    EcosystemAppEntry {
        id: "wintts",
        install_dirs: &["WinTTS"],
        exes: &["wintts.exe", "WinTTS.exe"],
        source_dir: Some("WinTTS"),
    },
    EcosystemAppEntry {
        id: "mouziflow",
        install_dirs: &["MouziFlow"],
        exes: &["mouzi.exe", "MouziFlow.exe"],
        source_dir: Some("MouziFlow"),
    },
    EcosystemAppEntry {
        id: "nubix",
        // "NubeSync" es el nombre anterior a la marca Nubix: se sigue
        // detectando para reconocer instalaciones previas al renombrado.
        install_dirs: &["Nubix", "NubeSync"],
        exes: &["nubix.exe", "nube-sync.exe", "Nubix.exe", "NubeSync.exe"],
        source_dir: Some("Nubix"),
    },
];

fn ecosystem_root() -> PathBuf {
    std::env::var("PRISMA_ECOSYSTEM_ROOT")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_ECOSYSTEM_ROOT))
}

fn install_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        roots.push(PathBuf::from(&local_app_data).join("Programs"));
        roots.push(PathBuf::from(local_app_data));
    }
    if let Ok(program_files) = std::env::var("ProgramFiles") {
        roots.push(PathBuf::from(&program_files));
    }
    if let Ok(program_files_x86) = std::env::var("ProgramFiles(x86)") {
        roots.push(PathBuf::from(program_files_x86));
    }
    roots
}

fn find_installed_executable(app: &EcosystemAppEntry) -> Option<PathBuf> {
    for root in install_roots() {
        for dir in app.install_dirs {
            for exe in app.exes {
                let candidate = root.join(dir).join(exe);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    None
}

fn find_source_folder(app: &EcosystemAppEntry) -> Option<PathBuf> {
    let source_dir = app.source_dir?;
    let candidate = ecosystem_root().join(source_dir);
    if candidate.is_dir() {
        Some(candidate)
    } else {
        None
    }
}

fn state_for(app: &EcosystemAppEntry) -> EcosystemAppState {
    let installed_path = find_installed_executable(app);
    let source_path = find_source_folder(app);
    EcosystemAppState {
        id: app.id.to_string(),
        installed: installed_path.is_some(),
        path: installed_path.map(|p| p.to_string_lossy().to_string()),
        has_source: source_path.is_some(),
        source_path: source_path.map(|p| p.to_string_lossy().to_string()),
    }
}

/// Devuelve el estado de instalación de todas las apps de escritorio del ecosistema.
#[tauri::command]
pub async fn ecosystem_apps_state() -> Result<Vec<EcosystemAppState>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        ECOSYSTEM_APPS.iter().map(state_for).collect::<Vec<_>>()
    })
    .await
    .map_err(|e| format!("Error al consultar el estado del ecosistema: {e}"))
}

fn percent_encode_query(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            _ => {
                out.push_str(&format!("%{byte:02X}"));
            }
        }
    }
    out
}

/// Envía una URL al servidor local de Luna Fetch (127.0.0.1:51234) para descargar en segundo plano sin abrir la ventana.
fn try_luna_background_download(url: &str, format: &str) -> bool {
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpStream};
    use std::time::Duration;

    let addr: SocketAddr = ([127, 0, 0, 1], 51234).into();
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(600)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(4)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));

    let body = serde_json::json!({
        "url": url,
        "format": format,
    })
    .to_string();
    let request = format!(
        "POST /download HTTP/1.1\r\nHost: 127.0.0.1:51234\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    if stream.write_all(request.as_bytes()).is_err() {
        return false;
    }
    let mut response = String::new();
    let _ = stream.read_to_string(&mut response);
    response.starts_with("HTTP/1.1 200") || response.starts_with("HTTP/1.0 200")
}

/// Envía una URL al servidor local de Gallery-DL GUI (18274 prod / 18284 dev) para descargar en segundo plano sin abrir la ventana.
fn try_gallery_dl_background_download(url: &str) -> bool {
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpStream};
    use std::time::Duration;

    for port in [18274u16, 18284u16] {
        let addr: SocketAddr = ([127, 0, 0, 1], port).into();
        let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(500)) else {
            continue;
        };
        let _ = stream.set_read_timeout(Some(Duration::from_secs(4)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));

        let body = serde_json::json!({
            "url": url,
            "autoStart": true,
            "silent": true,
        })
        .to_string();
        let request = format!(
            "POST /download HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        if stream.write_all(request.as_bytes()).is_err() {
            continue;
        }
        let mut response = String::new();
        let _ = stream.read_to_string(&mut response);
        if response.starts_with("HTTP/1.1 200") || response.starts_with("HTTP/1.0 200") {
            return true;
        }
    }
    false
}

/// Lanza una app del ecosistema ya instalada en este equipo, opcionalmente con un enlace o ruta inicial.
#[tauri::command]
pub async fn ecosystem_app_launch(
    id: String,
    arg: Option<String>,
    format: Option<String>,
) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let trimmed_id = id.trim();
        let trimmed_arg = arg
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let luna_format = match format.as_deref().map(str::trim) {
            Some("mp3") | Some("audio") => "mp3",
            _ => "mp4",
        };

        // Sinergia silenciosa con Luna Fetch y Gallery-DL: si reciben una URL, la encolan
        // directamente en segundo plano vía su servidor local sin abrir la ventana.
        if let Some(url) = trimmed_arg.filter(|s| {
            let lower = s.to_ascii_lowercase();
            lower.starts_with("http://") || lower.starts_with("https://")
        }) {
            if trimmed_id == "luna-fetch" && try_luna_background_download(url, luna_format) {
                return Ok(true);
            }
            if trimmed_id == "gallery-dl-gui" && try_gallery_dl_background_download(url) {
                return Ok(true);
            }
        }

        let app = ECOSYSTEM_APPS.iter().find(|entry| entry.id == trimmed_id);
        let Some(app) = app else {
            return Ok(false);
        };
        let Some(executable) = find_installed_executable(app) else {
            return Ok(false);
        };

        #[cfg(target_os = "windows")]
        {
            use std::process::Command;
            let mut cmd = Command::new(&executable);
            if let Some(value) = trimmed_arg {
                if trimmed_id == "luna-fetch"
                    && (value.to_ascii_lowercase().starts_with("http://")
                        || value.to_ascii_lowercase().starts_with("https://"))
                {
                    // Si Luna estaba cerrada, arranca silenciosamente en la bandeja y descarga en el formato elegido.
                    let media_type = if luna_format == "mp3" { "audio" } else { "video" };
                    let uri = format!(
                        "luna://download?url={}&type={media_type}&silent=true",
                        percent_encode_query(value)
                    );
                    cmd.arg("--autostart").arg(uri);
                } else if trimmed_id == "gallery-dl-gui"
                    && (value.to_ascii_lowercase().starts_with("http://")
                        || value.to_ascii_lowercase().starts_with("https://"))
                {
                    // Si Gallery-DL estaba cerrada, ejecuta la descarga en segundo plano sin abrir ventana.
                    cmd.arg("--background").arg(value);
                } else {
                    cmd.arg(value);
                }
            }
            cmd.spawn()
                .map(|_| true)
                .map_err(|e| format!("No se pudo iniciar {}: {e}", executable.display()))
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (executable, trimmed_arg, luna_format);
            Ok(false)
        }
    })
    .await
    .map_err(|e| format!("Error al iniciar la aplicación: {e}"))?
}

/// Localiza `prisma-upscaler-cli.exe` en las instalaciones del ecosistema o en `PATH`.
fn find_upscaler_cli() -> Option<PathBuf> {
    let cli_entry = EcosystemAppEntry {
        id: "prisma-upscaler-cli",
        install_dirs: &["PrismaUpscalerCLI", "PrismaUpscaler", "prisma-upscaler"],
        exes: &["prisma-upscaler-cli.exe"],
        source_dir: Some("Prisma-Upscaler"),
    };
    if let Some(found) = find_installed_executable(&cli_entry) {
        return Some(found);
    }
    let repo = ecosystem_root().join("Prisma-Upscaler").join("target");
    for profile in ["release", "debug"] {
        let candidate = repo.join(profile).join("prisma-upscaler-cli.exe");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Busca el binario `realesrgan-ncnn-vulkan.exe` y la carpeta `models` junto al CLI o la app instalada.
fn find_ncnn_assets(cli_path: &Path) -> Option<(PathBuf, PathBuf)> {
    let mut dirs = Vec::new();
    if let Some(parent) = cli_path.parent() {
        dirs.push(parent.to_path_buf());
        if let Some(grand) = parent.parent() {
            dirs.push(grand.to_path_buf());
        }
    }
    for root in install_roots() {
        for dir in ["PrismaUpscaler", "PrismaUpscalerCLI", "prisma-upscaler"] {
            dirs.push(root.join(dir));
        }
    }
    let repo = ecosystem_root().join("Prisma-Upscaler");
    dirs.push(repo.clone());
    dirs.push(repo.join("engine"));

    for base in dirs {
        let bin = base.join("realesrgan-ncnn-vulkan.exe");
        let models = base.join("models");
        if bin.is_file() && models.is_dir() {
            return Some((bin, models));
        }
        let nested_bin = base.join("bin").join("realesrgan-ncnn-vulkan.exe");
        if nested_bin.is_file() && models.is_dir() {
            return Some((nested_bin, models));
        }
    }
    None
}

/// Genera una ruta de salida única junto a la imagen original (`nombre_upscaled_4x.png`).
fn unique_upscaled_output_path(input: &Path, scale: u32) -> PathBuf {
    let parent = input.parent().unwrap_or_else(|| Path::new("."));
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("imagen");
    let first = parent.join(format!("{stem}_upscaled_{scale}x.png"));
    if !first.exists() {
        return first;
    }
    for n in 2..=999 {
        let candidate = parent.join(format!("{stem}_upscaled_{scale}x ({n}).png"));
        if !candidate.exists() {
            return candidate;
        }
    }
    parent.join(format!("{stem}_upscaled_{scale}x_new.png"))
}

/// Reescalado silencioso de una imagen mediante `prisma-upscaler-cli --local` sin abrir interfaz gráfica.
#[tauri::command]
pub async fn ecosystem_upscale_image(path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let input = PathBuf::from(path.trim());
        if !input.is_file() {
            return Err("No se encontró la imagen seleccionada.".into());
        }
        let Some(cli) = find_upscaler_cli() else {
            return Err("No se encontró prisma-upscaler-cli instalado en el ecosistema.".into());
        };
        let output = unique_upscaled_output_path(&input, 4);

        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            use std::process::Command;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;

            let mut cmd = Command::new(&cli);
            cmd.creation_flags(CREATE_NO_WINDOW);
            cmd.arg("--local");
            if let Some((bin, models)) = find_ncnn_assets(&cli) {
                cmd.args(["--engine", "ncnn"])
                    .arg("--binary")
                    .arg(bin)
                    .arg("--models-dir")
                    .arg(models);
            } else {
                cmd.args(["--engine", "fsr1"]);
            }
            cmd.args(["--scale", "4"])
                .arg("-o")
                .arg(&output)
                .arg(&input);

            let out = cmd
                .output()
                .map_err(|e| format!("No se pudo ejecutar prisma-upscaler-cli: {e}"))?;
            if !out.status.success() {
                let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
                let detail = if !stderr.is_empty() { stderr } else { stdout };
                return Err(if detail.is_empty() {
                    "Error al reescalar la imagen.".into()
                } else {
                    detail
                });
            }
            if !output.is_file() {
                return Err("El reescalado terminó sin generar archivo de salida.".into());
            }
            Ok(output.to_string_lossy().to_string())
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (cli, output);
            Err("Reescalado CLI disponible solo en Windows.".into())
        }
    })
    .await
    .map_err(|e| format!("Error al reescalar la imagen: {e}"))?
}

/// Ruta de la raíz del ecosistema (para diagnóstico y apertura en el explorador).
#[tauri::command]
pub async fn ecosystem_root_path() -> Result<String, String> {
    let root = ecosystem_root();
    if root.is_dir() {
        Ok(root.to_string_lossy().to_string())
    } else {
        Err(format!(
            "No se encontró la raíz del ecosistema en {}",
            root.display()
        ))
    }
}
