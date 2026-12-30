import { useCallback, useEffect, useRef, useState, type CSSProperties } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Icon } from "../../shared/ui/Icon";
import { sendBrowserFileDrop } from "./synapse-notch/useBrowserFileDrag";
import { useNativeDragSurfaces } from "./synapse-notch/useNativeDragSurfaces";
import { listen } from "@tauri-apps/api/event";
import { handleNativeDragPointerDown } from "../../shared/useNativeFileDrag";
import { quickLookClient } from "../../features/quick_look/tauri/client";
import { loadDropZonePreferences } from "../useSystemSettings";
import { resolveCaptureFolder } from "../../shared/captureFolders";
import { PhoneTransfer } from "./synapse-notch/PhoneTransfer";
import { SynapseImage } from "./synapse-notch/SynapseImage";
import { useNotch } from "./synapse-notch/useNotch";
import { useClipboardPaste } from "./synapse-notch/useClipboardPaste";
import { SLOT_COUNT, ORBIT_DESTINATIONS, ORBIT_STAGE_HEIGHT, itemAtSlot, textFromTransfer, orbitNodePosition, orbitalActionAt, type EcosystemDropAction, type VaultItem } from "./synapse-notch/model";
import "./file-drop-zone.css";

export { SYSTEM_DROP_EVENT, VAULT_SEND_EVENT, VAULT_OPEN_EVENT } from "./synapse-notch/model";
export type { VaultItem } from "./synapse-notch/model";

const ECOSYSTEM_LAUNCHERS: { id: EcosystemDropAction; label: string; hint: string; icon: "download" | "layers" | "expand"; accepts: "link" | "image" }[] = [
  { id: "luna-fetch", label: "Luna Fetch", hint: "Abrir o enviar enlace a Luna Fetch", icon: "download", accepts: "link" },
  { id: "gallery-dl-gui", label: "Gallery-DL", hint: "Abrir o enviar galería a Gallery-DL", icon: "layers", accepts: "link" },
  { id: "prisma-upscaler", label: "Upscaler IA", hint: "Abrir o enviar imagen a Prisma Upscaler", icon: "expand", accepts: "image" },
];

/** Ventana independiente: notch de 100×3 px, cinco espacios y envío directo LAN. */
export function SystemDropZone() {
  const [musicStripEnabled, setMusicStripEnabled] = useState(() => loadDropZonePreferences().musicStripEffect);
  const [isPrismaAudioPlaying, setIsPrismaAudioPlaying] = useState(() => {
    try { return localStorage.getItem("prisma_audio_playing") === "1"; }
    catch { return false; }
  });
  const [isExternalAudioPlaying, setIsExternalAudioPlaying] = useState(false);
  const showMusicStrip = musicStripEnabled && (isPrismaAudioPlaying || isExternalAudioPlaying);
  const vault = useNotch(showMusicStrip, musicStripEnabled && isPrismaAudioPlaying);
  const [hoverHint, setHoverHint] = useState("");
  const [savingId, setSavingId] = useState<string | null>(null);
  const [lunaPickerUrl, setLunaPickerUrl] = useState<string | null>(null);
  const [hasCopiedUrl, setHasCopiedUrl] = useState(false);
  const savingRef = useRef(false);
  useEffect(() => {
    if (!vault.open) {
      setLunaPickerUrl(null);
      return;
    }
    let cancelled = false;
    const hasVaultLink = vault.items.some((entry) => entry.kind === "link");
    if (hasVaultLink) {
      setHasCopiedUrl(true);
      return;
    }
    void navigator.clipboard.readText()
      .then((text) => {
        if (!cancelled) setHasCopiedUrl(/^https?:\/\//i.test(text.trim()));
      })
      .catch(() => {
        if (!cancelled) setHasCopiedUrl(false);
      });
    return () => { cancelled = true; };
  }, [vault.open, vault.items]);
  const copiedTimer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => clearTimeout(copiedTimer.current), []);
  useEffect(() => {
    const syncPrefs = () => setMusicStripEnabled(loadDropZonePreferences().musicStripEffect);
    const subAudio = listen<boolean>("prisma:audio-playing", ({ payload }) => setIsPrismaAudioPlaying(Boolean(payload)));
    const subSettings = listen("prisma:settings-sync", syncPrefs);
    const onStorage = (event: StorageEvent) => {
      if (event.key === "prisma_audio_playing") setIsPrismaAudioPlaying(event.newValue === "1");
      if (event.key === "prisma.system-settings.v1") syncPrefs();
    };
    window.addEventListener("storage", onStorage);
    return () => {
      window.removeEventListener("storage", onStorage);
      void subAudio.then((unlisten) => unlisten());
      void subSettings.then((unlisten) => unlisten());
    };
  }, []);
  useEffect(() => {
    if (!musicStripEnabled || isPrismaAudioPlaying) {
      setIsExternalAudioPlaying(false);
      return;
    }
    let cancelled = false;
    const poll = () => {
      void invoke<boolean>("system_external_media_playing")
        .then((playing) => { if (!cancelled) setIsExternalAudioPlaying(Boolean(playing)); })
        .catch(() => { if (!cancelled) setIsExternalAudioPlaying(false); });
    };
    poll();
    const timer = setInterval(poll, 2000);
    return () => { cancelled = true; clearInterval(timer); };
  }, [musicStripEnabled, isPrismaAudioPlaying]);
  const { setError, setMessage, setItems } = vault;
  const browserDrag = useNativeDragSurfaces(vault.items, vault.expanded && vault.revealed && !vault.dragging && !vault.pendingPaths.length, vault.panelRef, setError, vault.setOutgoing);
  const hoveredSlot = useRef<number | null>(null);
  const getPasteSlot = useCallback(() => (hoveredSlot.current !== null ? hoveredSlot.current : undefined), []);
  useClipboardPaste(vault.importContent, setError, getPasteSlot, vault.open);
  const preview = async (item: VaultItem) => {
    if ((item.kind === "text" || item.kind === "link") && item.path) {
      try {
        const text = await invoke<string>("vault_read_text", { id: item.id });
        await navigator.clipboard.writeText(text);
        setError(""); setMessage("Copiado"); setHoverHint("Copiado");
        clearTimeout(copiedTimer.current);
        copiedTimer.current = setTimeout(() => { setMessage(""); setHoverHint(value => value === "Copiado" ? "" : value); }, 1600);
      }
      catch (err) { setError(String(err)); }
      return;
    }
    if (item.kind !== "image" || !item.path) return;
    try {
      if (!await quickLookClient.showFile(item.path)) throw new Error("No se pudo abrir esta imagen en Quick Look");
      setError("");
      vault.hide();
    } catch (err) { setError(String(err)); }
  };
  const previewRef = useRef(preview);
  previewRef.current = preview;
  useEffect(() => {
    const handler = listen<string>("prisma:synapse-native-preview", ({payload}) => {
      const item = vault.items.find(item => item.id === payload);
      if (item) void previewRef.current(item);
    });
    return () => { void handler.then(unlisten => unlisten()); };
  }, [vault.items]);
  const save = useCallback(async (item: VaultItem) => {
    if (savingRef.current) return;
    if (item.locationPath) {
      try {
        await invoke("show_in_file_manager", { path: item.locationPath });
        setError(""); setMessage(item.locationPath);
      } catch (err) { setError(String(err)); }
      return;
    }
    if (!item.path) return;
    savingRef.current = true;
    setSavingId(item.id);
    try {
    const folder = loadDropZonePreferences().folder || (!["image", "video"].includes(item.kind)
        ? await invoke<string>("drop_zone_default_folder")
        : await resolveCaptureFolder(item.kind === "video" ? "video" : "image"));
      const items = await invoke<VaultItem[]>("vault_save_item", { id: item.id, folder });
      setItems(items);
      const location = items.find((entry) => entry.id === item.id)?.locationPath;
      setError(""); setMessage(location ? `Guardado en ${location}` : "Archivo guardado");
      setHoverHint(location || "Archivo guardado");
    } catch (err) { setError(String(err)); }
    finally { savingRef.current = false; setSavingId(null); }
  }, [setError, setMessage, setItems]);

  const mutate = async (command: string, id: string) => {
    try { setItems(await invoke<VaultItem[]>(command, { id })); setError(""); }
    catch (err) { setError(String(err)); }
  };

  const resolveLinkUrl = useCallback(async (item: VaultItem): Promise<string | undefined> => {
    if (item.path) {
      try {
        const full = (await invoke<string>("vault_read_text", { id: item.id })).trim();
        if (full) return full;
      } catch {
        // Fallback to inline preview text
      }
    }
    const fallback = item.text?.trim();
    return fallback || undefined;
  }, []);

  const launchEcosystem = useCallback(async (appId: EcosystemDropAction, label: string, arg?: string | null, format?: "mp3" | "mp4") => {
    try {
      const launched = await invoke<boolean>("ecosystem_app_launch", { id: appId, arg: arg ?? null, format: format ?? null });
      if (!launched) {
        setError(`${label} no está instalada en el ecosistema`);
        return;
      }
      setError("");
      setLunaPickerUrl(null);
      const statusText = appId === "luna-fetch" && arg
        ? (format === "mp3" ? "Descargando música en Luna Fetch" : "Descargando vídeo en Luna Fetch")
        : (arg ? `Enviado a ${label}` : `Abriendo ${label}`);
      setMessage(statusText);
      setHoverHint(statusText);
      vault.hide();
    } catch (err) {
      setError(String(err));
    }
  }, [setError, setMessage, vault]);

  const resolveActiveLinkUrl = useCallback(async (): Promise<string | undefined> => {
    try {
      const clip = (await navigator.clipboard.readText()).trim();
      if (/^https?:\/\//i.test(clip)) return clip;
    } catch {
      // Clipboard unavailable; fallback to vault item
    }
    const linkItem = vault.items.find((entry) => entry.kind === "link");
    return linkItem ? await resolveLinkUrl(linkItem) : undefined;
  }, [resolveLinkUrl, vault.items]);

  const openLunaChoice = useCallback(async (explicitUrl?: string) => {
    const url = explicitUrl ?? await resolveActiveLinkUrl();
    if (!url) {
      setHasCopiedUrl(false);
      setError("");
      setMessage("Primero copia una URL");
      setHoverHint("Primero copia una URL");
      return;
    }
    setHasCopiedUrl(true);
    setLunaPickerUrl(url);
    setHoverHint("Elige Música o Vídeo para descargar en Luna Fetch");
  }, [resolveActiveLinkUrl, setError, setMessage]);

  const launchFromDock = useCallback(async (launcher: (typeof ECOSYSTEM_LAUNCHERS)[number]) => {
    if (launcher.id === "luna-fetch") {
      await openLunaChoice();
      return;
    }
    if (launcher.accepts === "link") {
      const url = await resolveActiveLinkUrl();
      await launchEcosystem(launcher.id, launcher.label, url);
      return;
    }
    const imageItem = vault.items.find((entry) => entry.kind === "image" && entry.path);
    if (imageItem?.path) {
      await vault.upscaleImage(imageItem.path);
      return;
    }
    await launchEcosystem(launcher.id, launcher.label);
  }, [launchEcosystem, openLunaChoice, resolveActiveLinkUrl, vault]);

  // Etiqueta del destino señalado: se anuncia en el núcleo de la órbita mientras arrastras.
  const targetLabel = ORBIT_DESTINATIONS.find((item) => item.action === vault.action)?.label ?? "Temporal";

  return <div className={`vault-shelf ${vault.open ? "is-open" : ""} ${vault.revealed ? "is-revealed" : ""} ${vault.busy || savingId !== null ? "is-busy" : ""} ${vault.dragging ? "is-drag-over" : ""}`}
    onPointerEnter={vault.show}
    onPointerLeave={() => { hoveredSlot.current = null; }}
    onKeyDown={(event) => { if (event.key === "Escape" && !vault.pendingPaths.length && !vault.busy) vault.hide(); }}
    onDragOver={(event) => {
      event.preventDefault();
      if (browserDrag.isOwn()) { event.dataTransfer.dropEffect = "none"; return; }
      event.dataTransfer.dropEffect = "copy";
      vault.setDrag(true);
      const bounds = event.currentTarget.getBoundingClientRect();
      vault.setAction(orbitalActionAt(event.clientX - bounds.left, event.clientY - bounds.top, vault.width, 1));
    }}
    onDragLeave={(event) => { if (!event.currentTarget.contains(event.relatedTarget as Node | null)) vault.setDrag(false); }}
    onDrop={async (event) => {
      event.preventDefault(); vault.setDrag(false);
      if (browserDrag.isOwn()) return;
      const bounds = event.currentTarget.getBoundingClientRect();
      const action = orbitalActionAt(event.clientX - bounds.left, event.clientY - bounds.top, vault.width, 1);
      if (event.dataTransfer.files.length) {
        try {
          // Capturar File y texto durante drop, antes de cualquier await.
          const images = await sendBrowserFileDrop(Array.from(event.dataTransfer.files), action, textFromTransfer(event.dataTransfer));
          if (images) await vault.importContent([], undefined, action, {imageDataUrls: images});
        }
        catch (error) { setError(String(error)); }
        return;
      }
      const text = textFromTransfer(event.dataTransfer);
      if (text) void vault.importContent([], text, action);
    }}
  >
    <button type="button" className={`vault-strip ${showMusicStrip ? "is-music-playing" : ""}`} onClick={vault.show} onFocus={vault.show}
      aria-label="Abrir barra Synapse" aria-expanded={vault.open}>
      {showMusicStrip && Array.from({ length: 14 }, (_, idx) => (
        <i key={idx} className="vault-strip-dot" style={{ "--dot": idx } as CSSProperties} />
      ))}
    </button>
    {vault.expanded && <div className="vault-panel" ref={vault.panelRef} style={{ width: vault.width }} aria-label="Barra superior Synapse" aria-busy={vault.busy || savingId !== null}>
      {vault.dragging && (
        <div className="vault-orbit-stage" style={{ height: ORBIT_STAGE_HEIGHT }} aria-label="Destinos orbitales al soltar">
          <div className="vault-orbit-ring" aria-hidden="true" />
          <div className="vault-orbit-hub" aria-live="polite">
            <span className="vault-orbit-hub-dot" aria-hidden="true" />
            <span>Suelta para <strong>{targetLabel}</strong></span>
          </div>
          {ORBIT_DESTINATIONS.map((dest) => {
            const pos = orbitNodePosition(dest.angleDeg, vault.width);
            const isTarget = vault.action === dest.action;
            return (
              <button
                key={dest.action}
                type="button"
                className={`vault-orbit-node ${isTarget ? "is-target" : ""}`}
                style={{ left: `${pos.x}px`, top: `${pos.y}px` }}
                onDragEnter={() => vault.setAction(dest.action)}
                onClick={() => { vault.setAction(dest.action); setMessage(`Arrastra aquí para ${dest.label}`); }}
                aria-label={dest.label}
              >
                <Icon name={dest.icon} width={20} height={20} />
                <span>{dest.shortLabel}</span>
              </button>
            );
          })}
        </div>
      )}
      {vault.upscaling ? (
        <div className="vault-upscaling" role="status" aria-live="polite">
          <div className="vault-upscaling-head">
            <Icon name="expand" width={16} height={16} />
            <strong>Reescalando…</strong>
            <span>{vault.upscaling}</span>
          </div>
          <div className="vault-upscaling-bar" aria-hidden="true">
            <div className="vault-upscaling-bar-fill" />
          </div>
          <small>Procesando con Prisma Upscaler CLI · Se abrirá al terminar</small>
        </div>
      ) : vault.pendingPaths.length ? <PhoneTransfer paths={vault.pendingPaths} onClose={() => vault.setPendingPaths([])} /> : <div className="vault-items">
        {Array.from({ length: SLOT_COUNT }, (_, index) => {
          const item = itemAtSlot(vault.items, index);
          const temporaryOnly = index === SLOT_COUNT - 1;
          if (!item) return <div key={`empty-${index}`} className="vault-card vault-empty" aria-label={temporaryOnly ? "Espacio temporal reservado vacío" : `Espacio ${index + 1} vacío`}
            onPointerEnter={() => { hoveredSlot.current = index; setHoverHint(temporaryOnly ? "Casilla reservada para temporales · Ctrl+V para pegar" : "Ctrl+V para pegar en esta casilla"); }}
            onPointerLeave={() => { hoveredSlot.current = null; setHoverHint(""); }}><Icon name="plus" width={24} height={24} /><span>{temporaryOnly ? "Temporal" : "Ctrl+V"}</span></div>;
          return <div key={item.id} data-vault-id={item.id} className={`vault-card ${item.pinned ? "is-pinned" : ""} ${browserDrag.hoveredId === item.id ? "is-native-hover" : ""}`}
            onDoubleClick={(event) => {
              if (event.defaultPrevented || event.button !== 0 || (event.target instanceof Element && event.target.closest("button"))) return;
              void preview(item);
            }}
            draggable={false}
            onPointerDown={(event) => {
              if (item.path && event.pointerType !== "pen") handleNativeDragPointerDown(event, item.path, {mode: "copy", previewShape: item.kind === "image" ? "square" : "auto", onError: setError, onActiveChange: vault.setOutgoing});
            }}
            onDragStart={(event) => event.preventDefault()}
            onPointerEnter={() => { hoveredSlot.current = index; setHoverHint(item.text || item.name); }}
            onPointerLeave={() => { hoveredSlot.current = null; setHoverHint(""); }}
            onBlur={(event) => { if (!event.currentTarget.contains(event.relatedTarget as Node | null)) setHoverHint(""); }}
            aria-label={item.name}>
            <div className="vault-card-preview">
              {item.kind === "text" || item.kind === "link" ? <div className="vault-text-preview"><Icon name={item.kind === "link" ? "link" : "file-text"} width={16} height={16} /><span>{item.text}</span></div>
                : item.kind === "image" && item.path ? <SynapseImage path={item.path} /> : <Icon name={item.kind === "video" ? "film" : "file"} width={28} height={28} />}
              {item.pinned && <span className="vault-card-pin" aria-label="Fijado"><Icon name="pin" width={12} height={12} /></span>}
            </div>
            <span className="vault-card-name">{item.name}</span>
            <div className="vault-card-actions" onMouseLeave={() => setHoverHint(item.name)}>
              {item.kind === "link" && <>
                <button type="button" onClick={() => void resolveLinkUrl(item).then((url) => openLunaChoice(url))} onMouseEnter={() => setHoverHint("Descargar con Luna Fetch (Música o Vídeo)")} onFocus={() => setHoverHint("Descargar con Luna Fetch (Música o Vídeo)")} aria-label={`Enviar ${item.name} a Luna Fetch`}><Icon name="download" width={15} height={15} /></button>
                <button type="button" onClick={() => void resolveLinkUrl(item).then((url) => launchEcosystem("gallery-dl-gui", "Gallery-DL", url))} onMouseEnter={() => setHoverHint("Enviar galería a Gallery-DL")} onFocus={() => setHoverHint("Enviar galería a Gallery-DL")} aria-label={`Enviar ${item.name} a Gallery-DL`}><Icon name="layers" width={15} height={15} /></button>
              </>}
              {item.kind === "image" && item.path && (
                <button type="button" onClick={() => void vault.upscaleImage(item.path!)} onMouseEnter={() => setHoverHint("Reescalar imagen en segundo plano")} onFocus={() => setHoverHint("Reescalar imagen en segundo plano")} aria-label={`Reescalar ${item.name}`}><Icon name="expand" width={15} height={15} /></button>
              )}
              <button type="button" onClick={() => { if (item.path) vault.setPendingPaths([item.path]); }} onMouseEnter={() => setHoverHint("Enviar al teléfono")} onFocus={() => setHoverHint("Enviar al teléfono")} aria-label={`Enviar ${item.name} al teléfono`}><Icon name="smartphone" width={15} height={15} /></button>
              <button type="button" onClick={() => void save(item)} disabled={savingId !== null || !item.path}
                onMouseEnter={() => setHoverHint(item.locationPath || "Guardar en carpeta")}
                onFocus={() => setHoverHint(item.locationPath || "Guardar en carpeta")}
                aria-label={item.locationPath ? `Mostrar ${item.name} en su carpeta` : `Guardar ${item.name}`}>
                <Icon name={item.locationPath ? "folder" : "save"} width={15} height={15} />
              </button>
              <button type="button" disabled={temporaryOnly} title={temporaryOnly ? "Casilla reservada para temporales" : undefined} onClick={() => void mutate("vault_toggle_pin", item.id)} onMouseEnter={() => setHoverHint(item.pinned ? "Desfijar" : "Fijar")} onFocus={() => setHoverHint(item.pinned ? "Desfijar" : "Fijar")} aria-label={temporaryOnly ? "Casilla reservada para temporales" : `${item.pinned ? "Desfijar" : "Fijar"} ${item.name}`} aria-pressed={item.pinned}><Icon name="pin" width={15} height={15} /></button>
              <button type="button" onClick={() => void mutate("vault_remove", item.id)} onMouseEnter={() => setHoverHint("Quitar de la barra")} onFocus={() => setHoverHint("Quitar de la barra")} aria-label={`Quitar ${item.name}`}><Icon name="close" width={15} height={15} /></button>
            </div>
          </div>;
        })}
      </div>}
      {!vault.upscaling && !vault.pendingPaths.length && !vault.dragging && (
        <div className="vault-radial-dock" role="toolbar" aria-label={lunaPickerUrl ? "Elegir formato para Luna Fetch" : "Lanzador rápido del ecosistema"}>
          {lunaPickerUrl ? (
            <>
              <button
                type="button"
                className="vault-radial-btn is-luna-choice"
                onClick={() => void launchEcosystem("luna-fetch", "Luna Fetch", lunaPickerUrl, "mp3")}
                onMouseEnter={() => setHoverHint("Descargar como Música (MP3) en segundo plano")}
                onMouseLeave={() => setHoverHint("")}
              >
                <Icon name="music" width={14} height={14} />
                <span>Música</span>
              </button>
              <button
                type="button"
                className="vault-radial-btn is-luna-choice"
                onClick={() => void launchEcosystem("luna-fetch", "Luna Fetch", lunaPickerUrl, "mp4")}
                onMouseEnter={() => setHoverHint("Descargar como Vídeo (MP4) en segundo plano")}
                onMouseLeave={() => setHoverHint("")}
              >
                <Icon name="video" width={14} height={14} />
                <span>Vídeo</span>
              </button>
              <button
                type="button"
                className="vault-radial-btn is-luna-cancel"
                onClick={() => { setLunaPickerUrl(null); setHoverHint(""); }}
                aria-label="Cancelar selección de Luna Fetch"
                onMouseEnter={() => setHoverHint("Volver")}
                onMouseLeave={() => setHoverHint("")}
              >
                <Icon name="close" width={13} height={13} />
              </button>
            </>
          ) : (
            ECOSYSTEM_LAUNCHERS.map((launcher) => {
              const needsUrl = launcher.id === "luna-fetch" && !hasCopiedUrl;
              const hint = needsUrl ? "Primero copia una URL" : launcher.hint;
              return (
                <button
                  key={launcher.id}
                  type="button"
                  className={`vault-radial-btn ${needsUrl ? "is-needs-url" : ""}`}
                  onClick={() => void launchFromDock(launcher)}
                  onMouseEnter={() => setHoverHint(hint)}
                  onMouseLeave={() => setHoverHint("")}
                  onFocus={() => setHoverHint(hint)}
                  onBlur={() => setHoverHint("")}
                  aria-label={hint}
                  aria-disabled={needsUrl}
                >
                  <Icon name={launcher.icon} width={14} height={14} />
                  <span>{launcher.label}</span>
                </button>
              );
            })
          )}
        </div>
      )}
      <div className={`vault-status ${vault.error ? "vault-error" : ""}`} role={vault.error ? "alert" : "status"}>
        {vault.error || (vault.upscaling ? `Reescalando ${vault.upscaling}…` : vault.busy || savingId !== null ? "Guardando…" : vault.dragging ? `Suelta para ${targetLabel.toLowerCase()}` : hoverHint || vault.items.find(item => item.id === browserDrag.hoveredId)?.name || vault.message) || "Arrastra archivos, imágenes o texto · Ctrl+V para pegar"}
      </div>
    </div>}
  </div>;
}
