import { useEffect, useRef } from "react";
import { Icon } from "../../../shared/ui/Icon";
import { useDsp } from "../DspContext";
import type { AudioEndpointInfo } from "../model/types";
import { OUTPUT_LOCK_GLOBAL_SHORTCUT, OUTPUT_LOCK_LOCAL_SHORTCUT } from "../outputLockShortcut";
import "./audio-output-selector.css";

interface AudioOutputSelectorProps {
  displayEndpoints: AudioEndpointInfo[];
  activeEndpoint?: AudioEndpointInfo;
  isOpen: boolean;
  onToggleOpen: () => void;
  onClose: () => void;
}

export function AudioOutputSelector({
  displayEndpoints,
  activeEndpoint,
  isOpen,
  onToggleOpen,
  onClose,
}: AudioOutputSelectorProps) {
  const dsp = useDsp();
  const containerRef = useRef<HTMLDivElement>(null);
  const triggerRef = useRef<HTMLButtonElement>(null);
  const { outputLock, outputLockShortcutError, outputLockError } = dsp;
  const locked = outputLock.locked;

  const isLockedEndpointOffline =
    locked &&
    Boolean(outputLock.deviceId) &&
    !displayEndpoints.some((ep) => ep.id === outputLock.deviceId);

  useEffect(() => {
    if (!isOpen) return;
    const onPointerDown = (event: PointerEvent) => {
      if (!containerRef.current?.contains(event.target as Node)) {
        onClose();
      }
    };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        onClose();
        triggerRef.current?.focus();
      }
    };
    document.addEventListener("pointerdown", onPointerDown);
    document.addEventListener("keydown", onKeyDown);
    return () => {
      document.removeEventListener("pointerdown", onPointerDown);
      document.removeEventListener("keydown", onKeyDown);
    };
  }, [isOpen, onClose]);

  return (
    <div className="dsp-dropdown-container" ref={containerRef}>
      <div className="dsp-output-control-group">
        <button
          ref={triggerRef}
          className={`dsp-dropdown-trigger dsp-device-trigger ${locked ? "is-locked" : ""}`}
          onClick={onToggleOpen}
          type="button"
        >
          <Icon name="volume" />
          <span className="dsp-dropdown-label dsp-device-label">
            {activeEndpoint ? activeEndpoint.name : "Dispositivo de salida"}
          </span>
          <Icon name="chevronDown" />
        </button>

        <button
          type="button"
          className={`dsp-output-lock-btn ${locked ? "is-locked" : ""}`}
          aria-pressed={locked}
          aria-label={locked ? "Desbloquear salida de audio" : "Bloquear salida de audio"}
          data-tooltip={locked ? "Desbloquear salida" : "Bloquear salida"}
          onClick={() => void dsp.toggleOutputLock()}
        >
          <Icon name={locked ? "lock" : "unlock"} />
        </button>
      </div>

      {isOpen && (
        <div className="dsp-dropdown-menu dsp-device-menu">
          <div className="dsp-dropdown-header">Escuchar por (Salida)</div>
          <div className="dsp-dropdown-list">
            {displayEndpoints.map((ep) => {
              const isSelected = ep.name === activeEndpoint?.name || ep.id === activeEndpoint?.id;
              const isLockedItem = locked && ep.id === outputLock.deviceId;
              return (
                <button
                  className={`dsp-dropdown-item ${isSelected ? "active" : ""}`}
                  key={ep.id}
                  onClick={() => {
                    void dsp.selectAudioDevice(ep.name, ep.id);
                    onClose();
                  }}
                  type="button"
                >
                  <span className="dsp-device-item-name">{ep.name}</span>
                  <span className="dsp-device-item-badges">
                    {isLockedItem && <Icon name="lock" />}
                    {isSelected && <span className="dsp-check-badge">✓</span>}
                  </span>
                </button>
              );
            })}
          </div>

          {isLockedEndpointOffline && (
            <p className="dsp-output-offline-notice" role="status">
              Salida bloqueada desconectada: {outputLock.deviceName ?? "Dispositivo anterior"}
            </p>
          )}

          <div className="dsp-dropdown-footer dsp-output-lock-footer">
            <div className="dsp-output-lock-footer-row">
              <button
                type="button"
                className={`dsp-output-lock-toggle ${locked ? "is-locked" : ""}`}
                aria-pressed={locked}
                onClick={() => void dsp.toggleOutputLock()}
              >
                <Icon name={locked ? "lock" : "unlock"} />
                <span>{locked ? "Desbloquear salida" : "Bloquear salida"}</span>
              </button>
            </div>
            <div className="dsp-output-lock-shortcuts">
              Prisma: {OUTPUT_LOCK_LOCAL_SHORTCUT}
              <br />
              <span>
                Global: {OUTPUT_LOCK_GLOBAL_SHORTCUT}
                {outputLockShortcutError ? " (no disponible)" : ""}
              </span>
            </div>
            {outputLockError && (
              <p className="dsp-output-lock-error" role="alert">
                {outputLockError}
              </p>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
