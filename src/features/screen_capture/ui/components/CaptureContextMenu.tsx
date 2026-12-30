import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { Icon, type IconName } from "../../../../shared/ui/Icon";
import type { CaptureIntent, CaptureMode } from "../../model/types";

const CAPTURE_MODES: { id: CaptureMode; label: string; icon: IconName; shortcut: string }[] = [
  { id: "rect", label: "Rectángulo", icon: "crop", shortcut: "R" },
  { id: "window", label: "Ventana", icon: "columns", shortcut: "V" },
  { id: "fullscreen", label: "Pantalla completa", icon: "fullscreen", shortcut: "F" },
  { id: "freeform", label: "Forma libre", icon: "lasso", shortcut: "Q" },
];

export interface CaptureContextMenuProps {
  x: number;
  y: number;
  phase: "selecting" | "annotating";
  intent: CaptureIntent;
  mode: CaptureMode;
  disabled: boolean;
  canUndo: boolean;
  canRedo: boolean;
  canClear: boolean;
  onIntentChange: (intent: CaptureIntent) => void;
  onModeChange: (mode: CaptureMode) => void;
  onCopy: () => void;
  onSaveAs: () => void;
  onUndo: () => void;
  onRedo: () => void;
  onClear: () => void;
  onRetrySelection: () => void;
  onCancel: () => void;
  onClose: () => void;
}

export function CaptureContextMenu({
  x,
  y,
  phase,
  intent,
  mode,
  disabled,
  canUndo,
  canRedo,
  canClear,
  onIntentChange,
  onModeChange,
  onCopy,
  onSaveAs,
  onUndo,
  onRedo,
  onClear,
  onRetrySelection,
  onCancel,
  onClose,
}: CaptureContextMenuProps) {
  const menuRef = useRef<HTMLDivElement>(null);
  const [pos, setPos] = useState({ left: x, top: y });

  useLayoutEffect(() => {
    const el = menuRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const pad = 10;
    const left = Math.max(pad, Math.min(x, window.innerWidth - rect.width - pad));
    const top = Math.max(pad, Math.min(y, window.innerHeight - rect.height - pad));
    setPos({ left, top });
  }, [x, y, phase, intent]);

  useEffect(() => {
    const handleKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        onClose();
      }
    };
    window.addEventListener("keydown", handleKey, true);
    return () => window.removeEventListener("keydown", handleKey, true);
  }, [onClose]);

  const run = (action: () => void) => {
    onClose();
    action();
  };

  return (
    <div
      ref={menuRef}
      className="capture-context-menu"
      role="menu"
      aria-label="Opciones del capturador"
      style={{ left: pos.left, top: pos.top }}
      onPointerDown={(e) => e.stopPropagation()}
      onPointerUp={(e) => e.stopPropagation()}
      onClick={(e) => e.stopPropagation()}
      onContextMenu={(e) => {
        e.preventDefault();
        e.stopPropagation();
      }}
    >
      {phase === "selecting" ? (
        <>
          <div className="capture-context-group-label">Tipo de captura</div>
          <button
            type="button"
            role="menuitemradio"
            aria-checked={intent === "image"}
            className={`capture-context-item${intent === "image" ? " is-active" : ""}`}
            disabled={disabled}
            onClick={() => run(() => onIntentChange("image"))}
          >
            <Icon name="camera" width={16} height={16} />
            <span>Capturar imagen</span>
          </button>
          <button
            type="button"
            role="menuitemradio"
            aria-checked={intent === "video"}
            className={`capture-context-item${intent === "video" ? " is-active" : ""}`}
            disabled={disabled}
            onClick={() => run(() => onIntentChange("video"))}
          >
            <Icon name="video" width={16} height={16} />
            <span>Grabar vídeo</span>
          </button>

          <div className="capture-context-sep" role="separator" />
          <div className="capture-context-group-label">Modo de recorte</div>
          {CAPTURE_MODES.filter((opt) => intent !== "video" || opt.id !== "freeform").map((opt) => (
            <button
              key={opt.id}
              type="button"
              role="menuitemradio"
              aria-checked={mode === opt.id}
              className={`capture-context-item${mode === opt.id ? " is-active" : ""}`}
              disabled={disabled}
              onClick={() => run(() => onModeChange(opt.id))}
            >
              <Icon name={opt.icon} width={16} height={16} />
              <span>{opt.label}</span>
              <kbd>{opt.shortcut}</kbd>
            </button>
          ))}
          {intent === "image" && (
            <button
              type="button"
              role="menuitemradio"
              aria-checked={mode === "eyedropper"}
              className={`capture-context-item${mode === "eyedropper" ? " is-active" : ""}`}
              disabled={disabled}
              onClick={() => run(() => onModeChange("eyedropper"))}
            >
              <Icon name="pipette" width={16} height={16} />
              <span>Selector de color</span>
              <kbd>C</kbd>
            </button>
          )}
        </>
      ) : (
        <>
          <button
            type="button"
            role="menuitem"
            className="capture-context-item is-primary"
            onClick={() => run(onCopy)}
          >
            <Icon name="copy" width={16} height={16} />
            <span>Copiar captura</span>
            <kbd>Ctrl+C</kbd>
          </button>
          <button
            type="button"
            role="menuitem"
            className="capture-context-item"
            onClick={() => run(onSaveAs)}
          >
            <Icon name="save" width={16} height={16} />
            <span>Guardar captura</span>
            <kbd>Ctrl+S</kbd>
          </button>

          <div className="capture-context-sep" role="separator" />
          <button
            type="button"
            role="menuitem"
            className="capture-context-item"
            disabled={!canUndo}
            onClick={() => run(onUndo)}
          >
            <Icon name="undo" width={16} height={16} />
            <span>Deshacer</span>
            <kbd>Ctrl+Z</kbd>
          </button>
          <button
            type="button"
            role="menuitem"
            className="capture-context-item"
            disabled={!canRedo}
            onClick={() => run(onRedo)}
          >
            <Icon name="rotate-cw" width={16} height={16} />
            <span>Rehacer</span>
            <kbd>Ctrl+Y</kbd>
          </button>
          <button
            type="button"
            role="menuitem"
            className="capture-context-item"
            disabled={!canClear}
            onClick={() => run(onClear)}
          >
            <Icon name="trash" width={16} height={16} />
            <span>Limpiar anotaciones</span>
          </button>
          <button
            type="button"
            role="menuitem"
            className="capture-context-item"
            onClick={() => run(onRetrySelection)}
          >
            <Icon name="crop" width={16} height={16} />
            <span>Nueva selección</span>
          </button>
        </>
      )}

      <div className="capture-context-sep" role="separator" />
      <button
        type="button"
        role="menuitem"
        className="capture-context-item is-danger"
        onClick={() => run(onCancel)}
      >
        <Icon name="close" width={16} height={16} />
        <span>Cancelar captura</span>
        <kbd>Esc</kbd>
      </button>
    </div>
  );
}
