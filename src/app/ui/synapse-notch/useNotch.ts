import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { VAULT_CHANGED_EVENT, VAULT_HIDE_EVENT, VAULT_OPEN_EVENT, ORBIT_DESTINATIONS, ORBIT_STAGE_HEIGHT, isEcosystemDropAction, isVaultSelfDrop, orbitalActionAt, type DropAction, type ImportedItem, type ImportOptions, type VaultItem, type VaultDrag } from "./model";
import { isOwnNativeFileDrop } from "../../../shared/useNativeFileDrag";
import { quickLookClient } from "../../../features/quick_look/tauri/client";
import type { AlbumPalette } from "../../../features/playback/ui/useAlbumPalette";

const SYNAPSE_PALETTE_KEY = "prisma_synapse_music_palette";
const SYNAPSE_PALETTE_EVENT = "prisma:synapse-music-palette";
const SYNAPSE_THEME_EVENT = "prisma:synapse-theme";
const SYNAPSE_PALETTE_PROPS = [
  "--primary",
  "--on-primary",
  "--primary-container",
  "--on-primary-container",
  "--synapse-accent-soft",
  "--synapse-accent-deep",
];

function applySynapsePalette(palette: AlbumPalette | null) {
  const root = document.documentElement;
  if (!palette) {
    for (const prop of SYNAPSE_PALETTE_PROPS) root.style.removeProperty(prop);
    return;
  }
  const isDark = root.classList.contains("dark");
  root.style.setProperty("--primary", palette.accent);
  root.style.setProperty("--on-primary", palette.onAccent);
  root.style.setProperty("--synapse-accent-soft", palette.accentSoft);
  root.style.setProperty("--synapse-accent-deep", palette.accentDeep);
  if (isDark) {
    root.style.setProperty("--primary-container", palette.primaryContainerDark);
    root.style.setProperty("--on-primary-container", palette.onPrimaryContainerDark);
  } else {
    root.style.setProperty("--primary-container", `color-mix(in srgb, ${palette.accent} 16%, #ffffff)`);
    root.style.setProperty("--on-primary-container", `color-mix(in srgb, ${palette.accent} 80%, #0a0608)`);
  }
}

function readStoredSynapsePalette(): AlbumPalette | null {
  try {
    const raw = localStorage.getItem(SYNAPSE_PALETTE_KEY);
    return raw ? (JSON.parse(raw) as AlbumPalette) : null;
  } catch {
    return null;
  }
}

/** Alto de la franja que siempre se ve (la línea de color). */
const STRIP_HEIGHT = 3;
/** Alto de la cúpula orbital mientras se arrastra un archivo o enlace. */
const DRAG_MIN_HEIGHT = ORBIT_STAGE_HEIGHT;

const traceDrop = (message: string) => {
  if (import.meta.env.DEV) void invoke("vault_log", { message: `[entrada UI] ${message}` }).catch(() => {});
};

export function useNotch(showMusicStrip = false, useAlbumPalette = false) {
  const [items, setItems] = useState<VaultItem[]>([]);
  const [open, setOpen] = useState(false);
  const [expanded, setExpanded] = useState(false);
  const [revealed, setRevealed] = useState(false);
  const [dragging, setDragging] = useState(false);
  const [action, setAction] = useState<DropAction>("temporary");
  const [message, setMessage] = useState("");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const [upscaling, setUpscaling] = useState<string | null>(null);
  const [pendingPaths, setPendingPaths] = useState<string[]>([]);
  const [surfaceColor, setSurfaceColor] = useState<[number, number, number, number]>();
  const openRef = useRef(false);
  const itemsRef = useRef(items);
  itemsRef.current = items;
  const isSelfDrop = useCallback((paths: string[]) => isOwnNativeFileDrop(paths) || isVaultSelfDrop(paths, itemsRef.current), []);
  const busyRef = useRef(false);
  const draggingRef = useRef(false);
  const holdUntil = useRef(0);
  const outgoingRef = useRef(false);
  const setOutgoing = useCallback((active: boolean) => { outgoingRef.current = active; holdUntil.current = Date.now() + 1000; }, []);
  const locked = useRef(false);
  const waitForLeave = useRef(false);
  const closeTimer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  /** Referencia al panel: su alto decide el alto de la ventana. */
  const panelRef = useRef<HTMLDivElement | null>(null);
  const width = Math.min(600, window.screen.width - 16);

  const show = useCallback(() => {
    clearTimeout(closeTimer.current);
    holdUntil.current = Date.now() + 1000;
    if (openRef.current) return;
    openRef.current = true;
    // Si se reabre durante el cierre, el tamaño nativo sigue disponible.
    if (panelRef.current) setRevealed(true);
    setExpanded(true);
    setOpen(true);
  }, []);
  const hide = useCallback(() => {
    if (!openRef.current) return;
    clearTimeout(closeTimer.current);
    waitForLeave.current = true;
    openRef.current = false;
    setOpen(false);
    setRevealed(false);
    const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;
    closeTimer.current = setTimeout(() => setExpanded(false), reduced ? 0 : 220);
  }, []);

  // Medir el contenido con su ancho final antes de pedir un tamaño nativo.
  // El panel mantiene ese ancho incluso mientras la ventana sigue en 100×3:
  // así las tarjetas nunca se miden apiladas en la franja de reposo.
  useLayoutEffect(() => {
    let disposed = false;
    let previousSize = "";
    let focusOnResize = expanded && !dragging;
    const resize = (nextWidth: number, nextHeight: number, orbital: boolean, transparent: boolean) => {
      if (disposed) return;
      const signature = `${nextWidth}:${nextHeight}:${orbital ? 1 : 0}:${transparent ? 1 : 0}`;
      if (signature === previousSize) return;
      previousSize = signature;
      const bg: [number, number, number, number] | undefined = transparent ? [0, 0, 0, 0] : surfaceColor;
      void invoke("system_drop_zone_set_size", { width: nextWidth, height: nextHeight, background: bg, focus: focusOnResize, orbital })
        .then(() => {
          // No gastar la entrada dentro de los 100×3 px de reposo: arrancar
          // cuando el backend ya haya aplicado el tamaño definitivo.
          if (!disposed && expanded && openRef.current) setRevealed(true);
        })
        .catch((err) => { if (!disposed) setError(String(err)); });
      focusOnResize = false;
    };
    if (!expanded) {
      resize(100, STRIP_HEIGHT, false, showMusicStrip);
      return () => { disposed = true; };
    }
    const panel = panelRef.current;
    if (!panel) return;
    const measure = () => {
      // offsetHeight no incluye la escala de la animación de entrada.
      const height = dragging ? DRAG_MIN_HEIGHT : panel.offsetHeight;
      resize(width, height + STRIP_HEIGHT, dragging, false);
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(panel);
    return () => { disposed = true; observer.disconnect(); };
  }, [expanded, width, dragging, surfaceColor, showMusicStrip]);

  useEffect(() => {
    let cancelled = false;
    let inFlight = false;
    const check = async () => {
      if (inFlight) return;
      inFlight = true;
      try {
        const inside = await invoke<boolean>("drop_zone_pointer_inside", { activationArea: !openRef.current });
        if (cancelled) return;
        if (!inside) waitForLeave.current = false;
        if (inside && !waitForLeave.current) {
          if (!openRef.current) show();
          holdUntil.current = Date.now() + 650;
        } else if (openRef.current && !busyRef.current && !draggingRef.current && !outgoingRef.current && !locked.current && Date.now() > holdUntil.current) hide();
      } finally { inFlight = false; }
    };
    const timer = setInterval(() => void check().catch(() => undefined), 180);
    return () => { cancelled = true; clearInterval(timer); clearTimeout(closeTimer.current); };
  }, [show, hide]);

  useEffect(() => { locked.current = pendingPaths.length > 0 || upscaling !== null; }, [pendingPaths.length, upscaling]);

  useEffect(() => {
    let stopped = false;
    let timer: ReturnType<typeof setTimeout>;
    const refresh = async (attempts: number) => {
      try {
        const list = await invoke<VaultItem[]>("vault_list");
        if (!stopped) setItems(list);
      } catch (err) {
        if (!stopped && attempts > 0) timer = setTimeout(() => void refresh(attempts - 1), 400);
        else if (!stopped) setError(String(err));
      }
    };
    void refresh(12);
    const changed = listen<VaultItem[]>(VAULT_CHANGED_EVENT, ({ payload }) => setItems(payload));
    const opened = listen(VAULT_OPEN_EVENT, () => {
      if (openRef.current) hide();
      else { show(); holdUntil.current = Date.now() + 30000; }
    });
    const hidden = listen(VAULT_HIDE_EVENT, () => {
      clearTimeout(closeTimer.current);
      openRef.current = false;
      draggingRef.current = false;
      setDragging(false);
      setOpen(false);
      setRevealed(false);
      setExpanded(false);
    });
    return () => { stopped = true; clearTimeout(timer); void changed.then((fn) => fn()); void opened.then((fn) => fn()); void hidden.then((fn) => fn()); };
  }, [show, hide]);

  const setDrag = useCallback((active: boolean) => {
    // Un arrastre nuevo tiene su propio estado: no conservar el error de una
    // salida anterior sobre las instrucciones del destino de entrada.
    if (active && !draggingRef.current) {
      setError("");
      setMessage("");
    }
    draggingRef.current = active;
    setDragging(active);
    void invoke("system_drop_zone_set_active", { active }).catch(() => undefined);
    if (active) show();
    else holdUntil.current = Date.now() + 1000;
  }, [show]);

  const upscaleImage = useCallback(async (path: string) => {
    if (busyRef.current) return;
    const fileName = path.split(/[\\/]/).pop() || "imagen";
    busyRef.current = true;
    setBusy(true);
    setUpscaling(fileName);
    setError("");
    setMessage(`Reescalando ${fileName}…`);
    show();
    try {
      const outputPath = await invoke<string>("ecosystem_upscale_image", { path });
      setMessage("Imagen reescalada");
      await quickLookClient.showFile(outputPath).catch(() => {});
      hide();
    } catch (err) {
      setError(String(err));
      setMessage("");
    } finally {
      setUpscaling(null);
      busyRef.current = false;
      setBusy(false);
      setDrag(false);
    }
  }, [show, hide, setDrag]);

  const importContent = useCallback(async (paths: string[], text: string | undefined, selected: DropAction, options?: ImportOptions) => {
    if (isSelfDrop(paths)) { traceDrop("Importación ignorada: archivo propio"); setDrag(false); return; }
    if (busyRef.current) { traceDrop("Importación ignorada: hay otra en curso"); return; }
    if (selected === "prisma-upscaler" && paths[0]) {
      await upscaleImage(paths[0]);
      return;
    }
    if (isEcosystemDropAction(selected)) {
      const label = ORBIT_DESTINATIONS.find((entry) => entry.action === selected)?.label ?? selected;
      const arg = paths[0] ?? text?.trim() ?? null;
      busyRef.current = true;
      setBusy(true);
      setError("");
      setMessage(`Abriendo ${label}…`);
      try {
        const launched = await invoke<boolean>("ecosystem_app_launch", { id: selected, arg });
        if (!launched) {
          setError(`${label} no está instalada en el ecosistema`);
          setMessage("");
        } else {
          setMessage(arg ? `Enviado a ${label}` : `Abriendo ${label}`);
          hide();
        }
      } catch (err) {
        setError(String(err));
        setMessage("");
      } finally {
        busyRef.current = false;
        setBusy(false);
        setDrag(false);
      }
      return;
    }
    traceDrop(`Importando ${paths.length} archivos, texto=${Boolean(text)}, destino=${selected}`);
    busyRef.current = true;
    setBusy(true);
    setError("");
    setMessage("Guardando…");
    show();
    const imported: string[] = [];
    try {
      const sources = paths.length ? paths.map(path => ({path, text: null}))
        : (options?.imageDataUrls?.length ? options.imageDataUrls : [text]).map(text => ({path: null, text}));
      for (const source of sources) {
        const result = await invoke<ImportedItem>("vault_import", { ...source, pinned: selected === "pin", clipboard: options?.clipboard ?? false, targetSlot: options?.targetSlot });
        setItems(result.items);
        imported.push(result.path);
      }
      setMessage(selected === "pin" ? "Fijado" : "Prisma Synapse");
    } catch (err) { traceDrop("Importación fallida; detalle visible en la barra"); setError(String(err)); setMessage(""); }
    finally {
      if (selected === "phone" && imported.length) setPendingPaths(imported);
      busyRef.current = false;
      setBusy(false);
      setDrag(false);
    }
  }, [show, hide, setDrag, isSelfDrop, upscaleImage]);

  useEffect(() => {
    // Las superficies del host reciben OLE; el resto conserva el puente DOM.
    const nativeOver = ({payload}: {payload: VaultDrag}) => {
      if (outgoingRef.current || isSelfDrop(payload.paths)) return;
      setDrag(true);
      setAction(orbitalActionAt(payload.position.x, payload.position.y, width, window.devicePixelRatio));
    };
    const handlers = [
      listen<VaultDrag>("prisma:vault-drag-enter", nativeOver),
      listen<VaultDrag>("prisma:vault-drag-over", nativeOver),
      listen("prisma:vault-drag-leave", () => setDrag(false)),
      listen<VaultDrag>("prisma:vault-drag-drop", ({payload}) => {
        if (outgoingRef.current || isSelfDrop(payload.paths)) return;
        setDrag(false);
        void importContent(payload.paths, payload.text ?? undefined, orbitalActionAt(payload.position.x, payload.position.y, width, window.devicePixelRatio));
      }),
      listen<{paths: string[]; text?: string; action: DropAction}>("prisma:synapse-browser-drop", ({payload}) => {
        setDrag(false);
        void importContent(payload.paths, payload.text, payload.action);
      }),
    ];
    return () => { handlers.forEach((handler) => void handler.then((fn) => fn())); };
  }, [setDrag, importContent, isSelfDrop, width]);

  useEffect(() => {
    let activePalette: AlbumPalette | null = readStoredSynapsePalette();
    const apply = (override?: { mode?: string; accent?: string; bg?: string }) => {
      const mode = override?.mode ?? localStorage.getItem("prisma_theme") ?? "system";
      document.documentElement.classList.toggle("dark", mode === "dark" || mode === "system" && matchMedia("(prefers-color-scheme: dark)").matches);
      document.documentElement.dataset.theme = mode;
      const defaultAccent = localStorage.getItem("prisma_theme_preset") === "classic" ? "purple" : "turquoise";
      const accent = override?.accent ?? localStorage.getItem("prisma_accent") ?? defaultAccent;
      const defaultBg = localStorage.getItem("prisma_theme_preset") === "classic" ? "classic" : "aurora";
      const bg = override?.bg ?? localStorage.getItem("prisma_bg_variant") ?? defaultBg;
      document.documentElement.setAttribute("data-accent", accent);
      document.documentElement.setAttribute("data-bg", bg);
      applySynapsePalette(useAlbumPalette ? activePalette : null);
      // Resolver el color real del tema, incluidos color-mix y presets, para
      // igualar el fondo nativo al del documento antes de abrir la barra.
      const canvas = document.createElement("canvas");
      canvas.width = canvas.height = 1;
      const context = canvas.getContext("2d");
      if (context) {
        const surface = getComputedStyle(document.documentElement).getPropertyValue("--surface-container-high").trim() || "#171719";
        context.fillStyle = surface;
        context.fillRect(0, 0, 1, 1);
        const [red, green, blue] = context.getImageData(0, 0, 1, 1).data;
        setSurfaceColor((previous) => previous?.[0] === red && previous[1] === green && previous[2] === blue
          ? previous : [red, green, blue, 255]);
      }
    };
    const onStorage = (event: StorageEvent) => {
      if (event.key === SYNAPSE_PALETTE_KEY) activePalette = readStoredSynapsePalette();
      apply();
    };
    const onMediaChange = () => apply();
    apply();
    window.addEventListener("storage", onStorage);
    const media = matchMedia("(prefers-color-scheme: dark)");
    media.addEventListener("change", onMediaChange);
    const themeSub = listen<{ mode?: string; accent?: string; bg?: string }>(SYNAPSE_THEME_EVENT, ({ payload }) => {
      apply(payload);
    });
    const paletteSub = listen<AlbumPalette | null>(SYNAPSE_PALETTE_EVENT, ({ payload }) => {
      activePalette = payload ?? null;
      applySynapsePalette(useAlbumPalette ? activePalette : null);
    });
    return () => {
      window.removeEventListener("storage", onStorage);
      media.removeEventListener("change", onMediaChange);
      void themeSub.then((unlisten) => unlisten());
      void paletteSub.then((unlisten) => unlisten());
    };
  }, [useAlbumPalette]);

  return { items, setItems, open, expanded, revealed, show, hide, dragging, setDrag, setOutgoing, action, setAction, message, setMessage, error, setError, busy, upscaling, upscaleImage, pendingPaths, setPendingPaths, importContent, panelRef, width };
}
