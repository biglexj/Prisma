pub mod capture;
pub mod diagnostics;
pub mod preferences;
pub mod recorder;
pub mod session;
#[cfg(windows)]
pub mod system_audio;
pub mod windows;

pub use preferences::*;
pub use recorder::*;
pub use session::*;
pub use windows::*;

use tauri::{Manager, UriSchemeContext, UriSchemeResponder, Wry, http};

/// Sirve el fotograma de la sesión vigente solo a la vista del capturador.
pub fn serve_snapshot(
    context: UriSchemeContext<'_, Wry>,
    request: http::Request<Vec<u8>>,
    responder: UriSchemeResponder,
) {
    let path = request.uri().path().trim_start_matches('/');
    let session_id = path.strip_suffix(".png").and_then(|id| id.parse::<u64>().ok());
    let snapshot = session_id
        .filter(|_| context.webview_label() == "screen_capture_overlay")
        .and_then(|id| {
            let state = context.app_handle().try_state::<SharedCaptureState>()?;
            session::get_image_snapshot(&state, id)
        });

    let response = http::Response::builder().header(http::header::CACHE_CONTROL, "no-store");
    let Some(snapshot) = snapshot else {
        responder.respond(response.status(http::StatusCode::NOT_FOUND).body(Vec::<u8>::new()).unwrap());
        return;
    };

    tauri::async_runtime::spawn_blocking(move || {
        let response = match snapshot.encode_preview() {
            Ok(bytes) => response.header(http::header::CONTENT_TYPE, "image/png").body(bytes),
            Err(error) => response.status(http::StatusCode::INTERNAL_SERVER_ERROR)
                .body(error.to_string().into_bytes()),
        };
        responder.respond(response.expect("Respuesta de captura válida"));
    });
}
