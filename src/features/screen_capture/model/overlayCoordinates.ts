import type { CaptureSessionInit, RectSelection } from "./types";

export interface OverlayViewport {
  width: number;
  height: number;
  devicePixelRatio?: number;
}

export interface OverlayScale {
  scaleX: number;
  scaleY: number;
}

/**
 * Calcula el factor real entre los píxeles físicos del escritorio virtual
 * (que usa Rust para capturar, recortar y detectar ventanas) y el viewport CSS
 * del WebView2 (que usa el DOM y `clientX`/`clientY`).
 */
export function overlayScale(
  session: Pick<CaptureSessionInit, "virtualWidth" | "virtualHeight"> | null,
  viewport: OverlayViewport,
): OverlayScale {
  const fallback = viewport.devicePixelRatio && viewport.devicePixelRatio > 0 ? viewport.devicePixelRatio : 1;
  if (!session || session.virtualWidth <= 0 || session.virtualHeight <= 0) {
    return { scaleX: fallback, scaleY: fallback };
  }
  const scaleX = viewport.width > 0 ? session.virtualWidth / viewport.width : fallback;
  const scaleY = viewport.height > 0 ? session.virtualHeight / viewport.height : fallback;
  return {
    scaleX: Number.isFinite(scaleX) && scaleX > 0 ? scaleX : fallback,
    scaleY: Number.isFinite(scaleY) && scaleY > 0 ? scaleY : fallback,
  };
}

/** Convierte coordenadas CSS relativas al overlay (`clientX`, `clientY`) a píxeles físicos del escritorio virtual. */
export function clientToPhysical(
  clientX: number,
  clientY: number,
  session: Pick<CaptureSessionInit, "virtualX" | "virtualY" | "virtualWidth" | "virtualHeight"> | null,
  viewport: OverlayViewport,
): { x: number; y: number } {
  const { scaleX, scaleY } = overlayScale(session, viewport);
  const virtX = session?.virtualX ?? 0;
  const virtY = session?.virtualY ?? 0;
  return {
    x: Math.round(virtX + clientX * scaleX),
    y: Math.round(virtY + clientY * scaleY),
  };
}

/** Convierte un punto físico del escritorio virtual a coordenadas CSS relativas al overlay. */
export function physicalPointToCss(
  x: number,
  y: number,
  session: Pick<CaptureSessionInit, "virtualX" | "virtualY" | "virtualWidth" | "virtualHeight"> | null,
  viewport: OverlayViewport,
): { x: number; y: number } {
  const { scaleX, scaleY } = overlayScale(session, viewport);
  const virtX = session?.virtualX ?? 0;
  const virtY = session?.virtualY ?? 0;
  return {
    x: (x - virtX) / scaleX,
    y: (y - virtY) / scaleY,
  };
}

/** Convierte un rectángulo en píxeles físicos del escritorio virtual a coordenadas CSS del overlay. */
export function physicalRectToCss(
  rect: RectSelection,
  session: Pick<CaptureSessionInit, "virtualX" | "virtualY" | "virtualWidth" | "virtualHeight"> | null,
  viewport: OverlayViewport,
): { left: number; top: number; width: number; height: number } {
  const { scaleX, scaleY } = overlayScale(session, viewport);
  const virtX = session?.virtualX ?? 0;
  const virtY = session?.virtualY ?? 0;
  return {
    left: (rect.x - virtX) / scaleX,
    top: (rect.y - virtY) / scaleY,
    width: rect.width / scaleX,
    height: rect.height / scaleY,
  };
}

/** Escala un rectángulo físico al espacio CSS del escritorio virtual (útil para ubicar barras flotantes). */
export function physicalRectToCssSpace(rect: RectSelection, scale: OverlayScale): RectSelection {
  return {
    x: rect.x / scale.scaleX,
    y: rect.y / scale.scaleY,
    width: rect.width / scale.scaleX,
    height: rect.height / scale.scaleY,
  };
}
