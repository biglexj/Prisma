use std::path::Path;

/// Un HTML necesita el documento completo: recortarlo puede dejar scripts sin
/// cerrar y mostrar una página vacía aunque su estructura visual siga intacta.
pub fn read_html_document(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn with_file(bytes: &[u8], check: impl FnOnce(&Path)) {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "prisma-html-{}-{}.html",
            std::process::id(),
            NEXT_ID.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&path, bytes).unwrap();
        check(&path);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn keeps_initialization_script_beyond_32_kib() {
        let html = format!(
            "<!doctype html><html><body>{}<script>window.catalogReady=true;</script></body></html>",
            " ".repeat(40 * 1024)
        );
        with_file(html.as_bytes(), |path| {
            assert_eq!(read_html_document(path).as_deref(), Some(html.as_str()));
        });
    }

    #[test]
    fn keeps_multibyte_text_across_old_preview_boundary() {
        let html = format!("{}ñ<script>iniciar();</script>", " ".repeat(32767));
        with_file(html.as_bytes(), |path| {
            assert_eq!(read_html_document(path).as_deref(), Some(html.as_str()));
        });
    }

    #[test]
    fn rejects_invalid_utf8() {
        with_file(&[0xff, 0xfe], |path| {
            assert!(read_html_document(path).is_none());
        });
    }
}
