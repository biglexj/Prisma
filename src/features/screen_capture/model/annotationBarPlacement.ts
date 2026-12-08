import type { RectSelection } from "./types";

/** Coloca las herramientas en el borde opuesto a la mayor parte de la captura. */
export function annotationBarPlacement(
  selection: RectSelection,
  monitors: readonly RectSelection[],
  desktop: RectSelection,
) {
  const overlapArea = (monitor: RectSelection) =>
    Math.max(0, Math.min(selection.x + selection.width, monitor.x + monitor.width) - Math.max(selection.x, monitor.x)) *
    Math.max(0, Math.min(selection.y + selection.height, monitor.y + monitor.height) - Math.max(selection.y, monitor.y));
  const monitor = monitors.reduce<RectSelection>(
    (best, candidate) => overlapArea(candidate) > overlapArea(best) ? candidate : best,
    monitors[0] ?? desktop,
  );
  const placeBelow = selection.y + selection.height / 2 < monitor.y + monitor.height / 2;
  return {
    left: monitor.x - desktop.x + monitor.width / 2,
    top: placeBelow ? "auto" : monitor.y - desktop.y + 24,
    bottom: placeBelow ? desktop.y + desktop.height - monitor.y - monitor.height + 24 : "auto",
  };
}
