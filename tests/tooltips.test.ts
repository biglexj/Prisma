import { expect, test } from "bun:test";
import { tooltipPosition, tooltipText } from "../src/shared/ui/tooltipModel";

test("tooltips flip below controls at the top and stay inside viewport edges", () => {
  expect(tooltipPosition({ left: 0, top: 2, width: 20, bottom: 22 }, { width: 100, height: 30 }, { width: 300, height: 200 }))
    .toEqual({ left: 8, top: 28 });
  expect(tooltipPosition({ left: 280, top: 160, width: 20, bottom: 180 }, { width: 100, height: 30 }, { width: 300, height: 200 }))
    .toEqual({ left: 192, top: 124 });
});

test("visible labels suppress tooltips even when the old description differs", () => {
  expect(tooltipText("Ecualizador", "Ecualizador", false)).toBe("");
  expect(tooltipText("Herramientas y opciones de vídeo", "Herramientas", false)).toBe("");
  expect(tooltipText("Herramientas y opciones de imagen", "Herramientas", false)).toBe("");
  expect(tooltipText("Velocidad de reproducción", "1x", false)).toBe("");
});

test("truncated names keep their full content", () => {
  expect(tooltipText("Nombre completo.ext", "Nombre completo.ext", true)).toBe("Nombre completo.ext");
  expect(tooltipText("Una canción con un nombre largo.mp3", "Una canción…", true))
    .toBe("Una canción con un nombre largo.mp3");
});

test("icon actions show concise labels without shortcut instructions", () => {
  expect(tooltipText("Pausar", "", false)).toBe("Pausar");
  expect(tooltipText("Reproducir", "", false)).toBe("Reproducir");
  expect(tooltipText("Abrir Ecualizador & Procesador DSP de Audio", "", false)).toBe("Abrir el ecualizador");
  expect(tooltipText("Picture-in-Picture (Ventana flotante) (U)", "", false)).toBe("Ventana flotante");
  expect(tooltipText("Añadir a favoritos (D)", "", false)).toBe("Añadir a favoritos");
  expect(tooltipText("Quitar de favoritos (D)", "", false)).toBe("Quitar de favoritos");
  expect(tooltipText("Barajar cola aleatoriamente (S)", "", false)).toBe("Barajar cola");
  expect(tooltipText("Mover a la papelera (Supr)", "", false)).toBe("Eliminar");
  expect(tooltipText("Pistas de audio y canales (B)", "", false)).toBe("Pistas de audio");
  expect(tooltipText("Bloquear / Fijar ventana (aislar e ignorar clics fuera)", "", false)).toBe("Fijar ventana");
  expect(tooltipText("Copiar imagen al portapapeles (Ctrl+C)", "", false)).toBe("Copiar");
  expect(tooltipText("   ", "", false)).toBe("");
});
