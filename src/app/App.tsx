import { useCallback, useEffect, useRef, useState } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { emit, listen } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { useTheme } from "./useTheme";
import { isMobileAudioShortcut } from "../features/dsp/mobileAudioShortcut";
import {
  isOutputLockGlobalChord,
  isOutputLockLocalShortcut,
} from "../features/dsp/outputLockShortcut";
import type { OutputLockConfig } from "../features/dsp/model/types";
import { useSystemSettings } from "./useSystemSettings";

import { HomeDashboard } from "../features/home/ui/HomeDashboard";
import { useMusicLibrary } from "../features/music_library/useMusicLibrary";
import { useMusicArtwork } from "../features/music_library/useMusicArtwork";
import { usePlaybackController } from "../features/playback/usePlaybackController";
import { PlaybackPreview } from "../features/playback/ui/components/PlaybackPreview";
import { useAlbumPalette } from "../features/playback/ui/useAlbumPalette";
import { MusicLibrary } from "../features/music_library/ui/MusicLibrary";
import { VisualLibrary } from "../features/visual_library/ui/VisualLibrary";
import { VideoPlayer } from "../features/visual_library/ui/VideoPlayer";
import { useVisualLibrary } from "../features/visual_library/useVisualLibrary";
import type { VisualLibraryItem } from "../features/visual_library/model/types";
import type { MusicLibraryItem } from "../features/music_library/model/types";
import type { MusicQueueItem } from "../features/playback/model/queue";
import type { QuickLookPayload } from "../features/quick_look/model/types";
import { AppSettings } from "./ui/AppSettings";
import { AppSidebar, type AppView } from "./ui/AppSidebar";
import { LibrarySources } from "./ui/LibrarySources";
import { parseTrackInfo, resolveLibraryTrackInfo } from "../features/music_library/model/trackInfo";
import { resolveMusicQueueForPath } from "../features/playback/services/folderQueueResolver";
import { resolveVisualSessionForPath } from "../features/visual_library/services/visualSessionResolver";
import { FavoritesView } from "../features/collections/ui/FavoritesView";
import { useFavorites } from "../shared/useFavorites";
import { HistoryView } from "../features/collections/ui/HistoryView";
import { PlaylistsView } from "../features/collections/ui/PlaylistsView";
import { playlistsRead } from "../features/collections/tauri/client";
import { AboutView } from "./ui/AboutView";
import { SynapseToast, type SynapseReceivedFile } from "./ui/SynapseToast";
import { SendToSuperGalleryModal } from "./ui/SendToSuperGalleryModal";
import { VAULT_SEND_EVENT } from "./ui/synapse-notch/model";
import { addToHistory } from "../shared/useHistory";
import { CustomLibraryView } from "../features/custom_libraries/ui/CustomLibraryView";
import { DocumentViewer } from "../features/custom_libraries/ui/DocumentViewer";
import type { CustomLibraryItem } from "../features/custom_libraries/model/types";
import { useCustomLibraries } from "../features/custom_libraries/hooks/useCustomLibraries";
import { PrismaConvertView } from "../features/converter/ui/PrismaConvertView";
import type { ConverterOpenRequest } from "../features/converter/model/types";
import { WallpapersView } from "../features/wallpapers/ui/WallpapersView";
import { LiveWallpapersView } from "../features/wallpapers/ui/LiveWallpapersView";
import { ScreenCaptureView } from "../features/screen_capture";
import { RecordingHud } from "../features/screen_capture/ui/RecordingHud";
import { useCaptureShortcut } from "../features/screen_capture/useCaptureShortcut";
import { BatchRenamerView } from "../features/renamer/ui/BatchRenamerView";
import { DuplicatesScannerModal } from "../features/visual_library/ui/duplicates/DuplicatesScannerModal";
import { ImageComparisonModal, createVisualItemFromPath } from "../features/comparison";
import { DspEqualizerView } from "../features/dsp/ui/DspEqualizerView";
import { DspEqualizerModal } from "../features/dsp/ui/DspEqualizerModal";
import { DspProvider, useDsp } from "../features/dsp/DspContext";
import { useGlobalFileDrop } from "./hooks/useGlobalFileDrop";
import { useNativeFileSources } from "../shared/useNativeFileSources";
import { Icon, type IconName } from "../shared/ui/Icon";
import { SeekOsd, useSeekOsd } from "../shared/ui/SeekOsd";
import { VolumeOsd, useVolumeOsd } from "../shared/ui/VolumeOsd";
import "../features/music_library/ui/music-library.css";
import "../features/visual_library/ui/visual-library.css";
import "../features/visual_library/ui/video-player.css";
import { useMediaSessionSync } from "../features/playback/services/useMediaSessionSync";
import { useFlyoutSync } from "../features/playback/services/useFlyoutSync";

const VIEW_TITLES: Record<AppView, string> = {
  home: "Inicio",
  player: "Escuchar",
  music: "Música",
  video_player: "Vídeo",
  folders: "Carpetas",
  images: "Imágenes",
  videos: "Vídeos",
  settings: "Configuración",
  about: "Acerca de",
  favorites: "Favoritos",
  history: "Historial",
  playlists: "Listas de reproducción",
  renamer: "Renombrador por Lotes",
  comparator: "Comparador Multimedia",
  equalizer: "Ecualizador & DSP",
  converter: "Convertidor Prisma",
  wallpapers: "Wallpapers",
  live_wallpapers: "Fondos Vivos",
  duplicates: "Buscador de Duplicados",
  screen_capture: "Capturador de Pantalla",
};

function AppContent() {
  useNativeFileSources();
  const { multiOutput, mobileAudioOutput, outputLockShortcutError, toggleOutputLock } = useDsp();
  const [activeView, setActiveView] = useState<AppView>("home");
  const [converterRequest, setConverterRequest] = useState<ConverterOpenRequest | null>(null);
  const [isEqualizerModalOpen, setIsEqualizerModalOpen] = useState(false);
  const [activeVideoPath, setActiveVideoPath] = useState<string | null>(null);
  const [activeVideoInitialTime, setActiveVideoInitialTime] = useState<number | undefined>(undefined);
  const [activeVideoSessionItems, setActiveVideoSessionItems] = useState<VisualLibraryItem[]>([]);
  const [videoReturnView, setVideoReturnView] = useState<AppView>("videos");
  const [imageReturnView, setImageReturnView] = useState<AppView | null>(null);
  const [activeInitialImagePath, setActiveInitialImagePath] = useState<string | null>(null);
  const [activeImageSessionItems, setActiveImageSessionItems] = useState<VisualLibraryItem[] | null>(null);
  const [activeDocumentItem, setActiveDocumentItem] = useState<CustomLibraryItem | null>(null);
  const handleOpenImage = useCallback(
    (path: string, sessionItems?: VisualLibraryItem[], returnView?: AppView) => {
      const fromView = returnView ?? (activeView !== "images" ? activeView : null);
      if (fromView) {
        setImageReturnView(fromView);
      }
      setActiveInitialImagePath(path);
      setActiveImageSessionItems(sessionItems && sessionItems.length > 0 ? sessionItems : null);
      setActiveView("images");
    },
    [activeView],
  );
  const [activeDocumentInitialMode, setActiveDocumentInitialMode] = useState<"preview" | "split" | "code" | undefined>(undefined);
  const [isPip, setIsPip] = useState(false);
  const isPipRef = useRef(false);
  useEffect(() => {
    isPipRef.current = isPip;
  }, [isPip]);
  const [isVideoPlaying, setIsVideoPlaying] = useState(false);
  const [searchQuery, setSearchQuery] = useState("");
  const [synapseToastFile, setSynapseToastFile] = useState<SynapseReceivedFile | null>(null);
  const [sendModalFile, setSendModalFile] = useState<{ path: string; title?: string } | null>(null);
  // Cola de archivos para Super Galería: al soltar varios, se envían uno a uno.
  const sendQueueRef = useRef<string[]>([]);
  const {
    theme, resolvedTheme, setTheme, accentColor, setAccentColor,
    backgroundVariant, setBackgroundVariant,
    lightBackgroundVariant, darkBackgroundVariant,
    dynamicMusicTheme, setDynamicMusicTheme, applyMusicPalette, isMusicPaletteActive,
  } = useTheme();
  const { confirmDeletion, sidebarDensity, bentoGridDensity, auroraWallpapersEnabled } = useSystemSettings();
  // El atajo global del capturador vive en el backend: se consulta al arrancar
  // para conocer el estado real y transferir la preferencia heredada.
  useCaptureShortcut();
  const playback = usePlaybackController();
  const { osdState: globalSeekOsd, triggerSeekOsd: triggerGlobalSeekOsd } = useSeekOsd();
  const { osdState: globalVolumeOsd, triggerOsd: triggerGlobalVolumeOsd } = useVolumeOsd(playback.snapshot.volume ?? 100);
  const library = useMusicLibrary();
  const imageLibrary = useVisualLibrary("image");
  const videoLibrary = useVisualLibrary("video");
  const { libraries: customLibrariesList } = useCustomLibraries();
  const favorites = useFavorites();
  const [globalFavToast, setGlobalFavToast] = useState<string | null>(null);
  const globalFavToastTimerRef = useRef<number | null>(null);

  const showGlobalFavToast = useCallback((text: string) => {
    if (globalFavToastTimerRef.current) window.clearTimeout(globalFavToastTimerRef.current);
    setGlobalFavToast(text);
    globalFavToastTimerRef.current = window.setTimeout(() => setGlobalFavToast(null), 1800);
  }, []);

  const mobileEnabledRef = useRef(mobileAudioOutput.status.enabled);
  useEffect(() => {
    const onAudioShortcut = (event: KeyboardEvent) => {
      if (!isMobileAudioShortcut(event)) return;
      const target = event.target;
      if (target instanceof HTMLElement && target.closest("input, textarea, select, [contenteditable]:not([contenteditable='false'])")) return;
      event.preventDefault();
      event.stopPropagation();
      void mobileAudioOutput.toggle();
    };
    window.addEventListener("keydown", onAudioShortcut, true);
    return () => window.removeEventListener("keydown", onAudioShortcut, true);
  }, [mobileAudioOutput.toggle]);
  useEffect(() => {
    const enabled = mobileAudioOutput.status.enabled;
    if (mobileEnabledRef.current !== enabled) {
      mobileEnabledRef.current = enabled;
      showGlobalFavToast(enabled ? "🔊 Teléfono como altavoz activado" : "🔊 Audio al teléfono desactivado");
    }
  }, [mobileAudioOutput.status.enabled, showGlobalFavToast]);
  useEffect(() => {
    if (mobileAudioOutput.error) showGlobalFavToast(mobileAudioOutput.error);
  }, [mobileAudioOutput.error, showGlobalFavToast]);

  useEffect(() => {
    const onOutputLockShortcut = (event: KeyboardEvent) => {
      const target = event.target;
      if (
        target instanceof HTMLElement &&
        target.closest("input, textarea, select, [contenteditable]:not([contenteditable='false'])")
      ) {
        return;
      }
      const matchesLocal = isOutputLockLocalShortcut(event);
      const matchesGlobalFallback =
        isOutputLockGlobalChord(event) && (!isTauri() || outputLockShortcutError !== null);
      if (!matchesLocal && !matchesGlobalFallback) return;
      event.preventDefault();
      event.stopPropagation();
      void toggleOutputLock().then((next) => {
        if (!next) return;
        showGlobalFavToast(
          next.locked
            ? `🔒 Salida bloqueada: ${next.deviceName ?? "salida actual"}`
            : "🔓 Salida de audio desbloqueada",
        );
      });
    };
    window.addEventListener("keydown", onOutputLockShortcut, true);
    return () => window.removeEventListener("keydown", onOutputLockShortcut, true);
  }, [outputLockShortcutError, showGlobalFavToast, toggleOutputLock]);

  useEffect(() => {
    if (!isTauri()) return;
    const unlistenLockChanged = listen<OutputLockConfig>("prisma://output-lock-changed", (event) => {
      const next = event.payload;
      showGlobalFavToast(
        next.locked
          ? `🔒 Salida bloqueada: ${next.deviceName ?? "salida actual"}`
          : "🔓 Salida de audio desbloqueada",
      );
    });
    const unlistenLockError = listen<string>("prisma://output-lock-error", (event) => {
      showGlobalFavToast(event.payload);
    });
    return () => {
      void unlistenLockChanged.then((unlisten) => unlisten());
      void unlistenLockError.then((unlisten) => unlisten());
    };
  }, [showGlobalFavToast]);



  // Sincronización del tema dinámico reactivo global con la pista en reproducción activa:
  // ÚNICAMENTE si hay una pista cargada en libmpv y se está reproduciendo activamente (no en pausa, ni detenida, ni en reposo de cola)
  const isAudioPlaying = Boolean(
    playback.snapshot.path &&
    !playback.snapshot.paused &&
    !playback.snapshot.eofReached
  );
  const isPrismaPlaying = isAudioPlaying || isVideoPlaying;
  const currentAudioPath = playback.snapshot.path || null;
  const currentArtwork = useMusicArtwork(currentAudioPath, Boolean(currentAudioPath));
  const currentAlbumPalette = useAlbumPalette(currentArtwork);

  useEffect(() => {
    applyMusicPalette(currentAudioPath ? currentAlbumPalette : null);
  }, [currentAudioPath, currentAlbumPalette, applyMusicPalette]);

  useEffect(() => {
    try {
      localStorage.setItem("prisma_audio_playing", isAudioPlaying ? "1" : "0");
    } catch {
      // Ignore storage access errors
    }
    void emit("prisma:audio-playing", isAudioPlaying).catch(() => {});
  }, [isAudioPlaying]);

  useEffect(() => {
    // Un elemento de la bóveda flotante enviado al teléfono.
    const unlistenPromise = listen<{ path: string; title?: string }>(
      VAULT_SEND_EVENT,
      (event) => {
        const { path, title } = event.payload ?? { path: "" };
        if (!path) return;
        // Si Prisma está en la bandeja, la ventana principal se restaura preservando su estado maximizado.
        void invoke("window_restore_from_background").catch(() => undefined);
        setSendModalFile({ path, title });
      }
    );

    return () => {
      void unlistenPromise.then((unlisten) => unlisten());
    };
  }, []);

  const isVideoActive = Boolean(activeVideoPath) && (activeView === "video_player" || isPip);

  useMediaSessionSync({
    snapshot: playback.snapshot,
    currentItem: playback.queue.currentItem,
    isVideoActive,
    onPlay: () => playback.resume(),
    onPause: () => playback.pause(),
    onPrevious: () => playback.previous(),
    onNext: () => playback.next(),
    onSeek: (seconds) => playback.seek(seconds),
  });

  useFlyoutSync({
    playback,
    isAudioPlaying,
    isVideoPlaying,
    isVideoActive,
    currentAudioPath,
    activeVideoPath,
    currentArtwork,
    onToggleVideoPlay: () => setIsVideoPlaying((p) => !p),
  });

  const navigateToView = useCallback(
    (view: AppView) => {
      if (activeView === "video_player" && !isPip && view !== "video_player") {
        if (document.pictureInPictureElement) {
          void document.exitPictureInPicture().catch(() => {});
        }
        setActiveVideoPath(null);
        setActiveVideoSessionItems([]);
        setActiveVideoInitialTime(undefined);
        setIsVideoPlaying(false);
      }
      setActiveView(view);
    },
    [activeView, isPip],
  );

  // Coordinación de reproducción entre QuickLook y la aplicación principal
  const wasPlayingBeforeQuickLookRef = useRef<boolean>(false);
  const wasVideoPlayingBeforeQuickLookRef = useRef<boolean>(false);
  const resumeTimeoutRef = useRef<number | null>(null);

  useEffect(() => {
    if (activeView === "wallpapers" && !auroraWallpapersEnabled) {
      setActiveView("home");
    }
  }, [activeView, auroraWallpapersEnabled]);

  useEffect(() => {
    if (library.items.length === 0) return;
    playback.queue.syncItemMetadata(
      library.items.map((item) => {
        const { title, artist } = resolveLibraryTrackInfo(item);
        return {
          id: item.path,
          path: item.path,
          title,
          artist: artist || null,
        };
      }),
    );
  }, [library.items, playback.queue.syncItemMetadata]);

  const playMusicItem = useCallback(
    async (
      path: string,
      navigate = false,
      initialTime?: number,
      sessionItems?: MusicLibraryItem[],
      queueName?: string,
    ) => {
      addToHistory(path, "music");

      // Detener y limpiar cualquier vídeo previo activo para evitar audio simultáneo
      if (document.pictureInPictureElement) {
        void document.exitPictureInPicture().catch(() => { });
      }
      setActiveVideoPath(null);
      setActiveVideoSessionItems([]);
      setIsPip(false);

      if (navigate) {
        setActiveView("player");
      }

      if (sessionItems && sessionItems.length > 0) {
        const folderName = queueName || "Favoritos";
        const queueItems = sessionItems.map((it) => {
          const { title, artist } = resolveLibraryTrackInfo(it);
          return {
            id: it.path,
            path: it.path,
            title,
            artist: artist || null,
          };
        });
        const targetQueueId =
          queueName === "Favoritos"
            ? "queue_favorites"
            : queueName === "Inicio"
            ? "queue_home"
            : undefined;
        const startIdx = Math.max(0, queueItems.findIndex((q) => q.path === path));
        playback.playQueue(queueItems, startIdx, folderName, targetQueueId);
      } else {
        const { folderName, queueItems } = await resolveMusicQueueForPath(path, library.items);
        playback.playFolder(folderName, queueItems, 0);
      }
      void playback.loadPath(path);

      if (initialTime && initialTime > 0) {
        setTimeout(() => {
          void playback.seek(initialTime);
        }, 350);
      }
    },
    [library.items, playback],
  );

  // Sincronización reactiva de la cola "Favoritos" si cambian los favoritos de música
  useEffect(() => {
    const favQueue = playback.queue.queues.find(
      (q) => q.id === "queue_favorites" || q.name === "Favoritos",
    );
    if (!favQueue) return;

    const musicMap = new Map(
      library.items.map((it) => [it.path.replace(/\\/g, "/").toLowerCase(), it]),
    );
    const updatedFavQueueItems = favorites.store.music.map((p: string) => {
      const it = musicMap.get(p.replace(/\\/g, "/").toLowerCase());
      const { title, artist } = it
        ? resolveLibraryTrackInfo(it)
        : { title: p.replace(/\\/g, "/").split("/").pop() || p, artist: null };
      return {
        id: p,
        path: p,
        title,
        artist: artist || null,
      };
    });

    const currentPaths = favQueue.items.map((i: MusicQueueItem) => i.path).join("|");
    const newPaths = updatedFavQueueItems.map((i: MusicQueueItem) => i.path).join("|");
    if (currentPaths !== newPaths) {
      playback.queue.updateQueueItems(favQueue.id, updatedFavQueueItems);
    }
  }, [favorites.store.music, library.items, playback.queue]);

  const playVideoItem = useCallback(
    async (path: string, sessionItems?: VisualLibraryItem[], initialTime?: number) => {
      addToHistory(path, "video");

      if (resumeTimeoutRef.current) {
        window.clearTimeout(resumeTimeoutRef.current);
        resumeTimeoutRef.current = null;
      }
      wasPlayingBeforeQuickLookRef.current = false;
      wasVideoPlayingBeforeQuickLookRef.current = false;

      // Pausar música estrictamente sin toggle para no reanudar accidentalmente
      void playback.pause();

      setActiveVideoInitialTime(initialTime);
      if (activeView !== "video_player") {
        setVideoReturnView(activeView);
      }
      setActiveVideoPath(path);

      let itemsToUse: VisualLibraryItem[];
      if (sessionItems && sessionItems.length > 0) {
        itemsToUse = sessionItems;
      } else {
        const res = await resolveVisualSessionForPath(path, "video", videoLibrary.items);
        itemsToUse = res.items;
      }

      const hasPath = itemsToUse.some(
        (it) =>
          it.path.replace(/\\/g, "/").toLowerCase() === path.replace(/\\/g, "/").toLowerCase(),
      );
      if (!hasPath) {
        const fileName = path.replace(/\\/g, "/").split("/").pop() || "Vídeo";
        setActiveVideoSessionItems([
          {
            path,
            title: fileName,
            sourcePath: "",
            relativeFolder: "",
            kind: "video" as const,
            modifiedAtMillis: Date.now(),
            sizeBytes: 0,
          },
          ...itemsToUse,
        ]);
      } else {
        setActiveVideoSessionItems(itemsToUse);
      }

      // Si ya estamos en PiP, mantenerse en la vista actual (ej. galería) y reemplazar el vídeo en la ventana flotante.
      // Si no estamos en PiP, navegar a la pantalla completa del reproductor.
      if (!isPip) {
        setActiveView("video_player");
      }

      if (activeVideoPath === path) {
        const videoEl = document.querySelector<HTMLVideoElement>(
          "video.video-stage-surface, video.video-player-media, video",
        );
        if (videoEl) {
          videoEl.currentTime = initialTime ?? 0;
          void videoEl.play().catch(() => {});
        }
      }
    },
    [activeView, activeVideoPath, isPip, playback, videoLibrary.items],
  );

  const handleOpenFile = useCallback((filePath: string, initialTime?: number, editMode?: boolean) => {
    const lower = filePath.toLowerCase();
    const isPlaylist = /\.(m3u|m3u8|pls|xspf)$/i.test(lower);
    const isAudio = /\.(mp3|flac|wav|aac|m4a|ogg|opus|wma)$/.test(lower);
    const isVideo = /\.(mp4|mkv|avi|mov|webm|flv|wmv|m4v)$/.test(lower);
    const isImage = /\.(png|jpe?g|webp|gif|bmp|ico|svg|avif|tiff?|heic|heif|elx|jxl)$/.test(lower);
    const isDocumentOrProject = /\.(pdf|md|markdown|epub|mobi|cbz|cbr|kra|krz|ora|af|afphoto|afdesign|afpub|psd|psb|ai|blend|drp|txt|json|yaml|yml|toml|rs|ts|tsx|js|jsx|py|css|html|log|ini|env|sh|ps1)$/i.test(lower);

    if (isPlaylist) {
      if (document.pictureInPictureElement) {
        void document.exitPictureInPicture().catch(() => { });
      }
      setActiveVideoPath(null);
      setActiveVideoSessionItems([]);
      setIsPip(false);
      setActiveInitialImagePath(null);

      playlistsRead(filePath)
        .then((items) => {
          const availableItems = items.filter((it) => it.isAvailable !== false);
          if (availableItems.length > 0) {
            const playlistName = filePath.replace(/\\/g, "/").split("/").pop()?.replace(/\.[^/.]+$/, "") || "Lista de reproducción";
            const queueItems = availableItems.map((it) => {
              const { title, artist } = parseTrackInfo(it.title || it.path);
              return {
                id: it.path,
                path: it.path,
                title,
                artist: artist || null,
                durationSeconds: it.durationSecs > 0 ? it.durationSecs : undefined,
              };
            });
            setActiveView("player");
            playback.playQueue(queueItems, 0, playlistName);
          } else {
            playMusicItem(filePath, true, initialTime);
          }
        })
        .catch(() => {
          playMusicItem(filePath, true, initialTime);
        });
    } else if (isAudio) {
      if (document.pictureInPictureElement) {
        void document.exitPictureInPicture().catch(() => { });
      }
      setActiveVideoPath(null);
      setActiveVideoSessionItems([]);
      setIsPip(false);
      setActiveInitialImagePath(null);
      playMusicItem(filePath, true, initialTime);
    } else if (isVideo) {
      void playback.pause();
      setActiveInitialImagePath(null);
      void playVideoItem(filePath, undefined, initialTime);
    } else if (isImage) {
      if (document.pictureInPictureElement) {
        void document.exitPictureInPicture().catch(() => { });
      }
      setActiveVideoPath(null);
      setActiveVideoSessionItems([]);
      setIsPip(false);
      handleOpenImage(filePath);
    } else if (isDocumentOrProject) {
      if (document.pictureInPictureElement) {
        void document.exitPictureInPicture().catch(() => { });
      }
      setActiveVideoPath(null);
      setActiveVideoSessionItems([]);
      setIsPip(false);
      setActiveInitialImagePath(null);

      const ext = filePath.split(".").pop()?.toLowerCase() || "";
      const name = filePath.replace(/\\/g, "/").split("/").pop() || "Documento";
      const docItem: CustomLibraryItem = {
        path: filePath,
        name,
        extension: ext,
        relativeFolder: "",
        sizeBytes: 0,
        modifiedTimestamp: Date.now(),
      };
      setActiveDocumentItem(docItem);
      const isMd = ext === "md" || ext === "markdown";
      setActiveDocumentInitialMode(editMode ? (isMd ? "split" : "code") : undefined);
    } else {
      if (document.pictureInPictureElement) {
        void document.exitPictureInPicture().catch(() => { });
      }
      setActiveVideoPath(null);
      setActiveVideoSessionItems([]);
      setIsPip(false);
      handleOpenImage(filePath);
    }
  }, [handleOpenImage, playback, playMusicItem, playVideoItem]);

  useGlobalFileDrop({
    onOpenHomeFile: handleOpenFile,
    activeView, onAddMusicFolder: library.addFolder, onAddImageFolder: imageLibrary.addFolder, onAddVideoFolder: videoLibrary.addFolder,
  });

  /**
   * Gestiona el ciclo de vida de Picture-in-Picture desde App:
   * - Al activar PiP: muestra la vista de origen (ej. galería) para que el usuario explore la biblioteca.
   * - Al salir de PiP por 'Volver a la pestaña' o botón PiP: retorna a pantalla completa ("video_player").
   * - Al salir de PiP por la '✕' (Cerrar): limpia la sesión activa y se queda en la galería ("muere ahí").
   */
  const handlePipChange = (active: boolean, reason?: "restore" | "close") => {
    setIsPip(active);
    isPipRef.current = active;
    const targetReturnView = videoReturnView && videoReturnView !== "video_player" ? videoReturnView : "videos";
    if (active) {
      // Entró a PiP: llevar a la vista donde estaba el usuario (ej. galería)
      setActiveView(targetReturnView);
    } else {
      if (reason === "close") {
        // El usuario pulsó la '✕': cerrar el PiP y morir ahí (quedarse en la galería sin abrir la pantalla completa)
        setActiveVideoPath(null);
        setActiveVideoSessionItems([]);
        setActiveView(targetReturnView);
      } else {
        // El usuario pulsó 'Volver a la pestaña' o toggle PiP: restaurar siempre el reproductor a pantalla completa y traer al frente
        setActiveView("video_player");
        try {
          const win = getCurrentWebviewWindow();
          void invoke("window_restore_from_background").catch(() => { });
          // Solicitar atención y asegurar foco de ventana nativa de Windows
          void win.requestUserAttention(1).catch(() => { });
        } catch { }
        if (typeof window !== "undefined") {
          window.focus();
        }
      }
    }
  };

  useEffect(() => {
    invoke<string | null>("get_initial_file").then((fp) => { if (fp) handleOpenFile(fp); }).catch(() => { });
    invoke<string | null>("synapse_get_initial_send_file").then((fp) => {
      if (fp) setSendModalFile({ path: fp, title: fp.replace(/.*[/\\]/, "") });
    }).catch(() => { });

    const unlistenPromise = listen<string | { path: string; currentTime?: number; title?: string; artist?: string; editMode?: boolean }>("prisma://open-media", (event) => {
      if (resumeTimeoutRef.current) {
        window.clearTimeout(resumeTimeoutRef.current);
        resumeTimeoutRef.current = null;
      }
      wasPlayingBeforeQuickLookRef.current = false;
      wasVideoPlayingBeforeQuickLookRef.current = false;

      if (event.payload) {
        let filePath = typeof event.payload === "string" ? event.payload : event.payload.path;
        const currentTime = typeof event.payload === "object" ? event.payload.currentTime : undefined;
        const title = typeof event.payload === "object" ? event.payload.title : undefined;
        const artist = typeof event.payload === "object" ? event.payload.artist : undefined;
        const editMode = typeof event.payload === "object" ? event.payload.editMode : undefined;

        // Si la ruta recibida no existe en Windows (ej. viene de Android /storage/...)
        const isAndroidOrInvalidPath = !filePath || filePath.startsWith("/storage/") || filePath.startsWith("content://") || (!filePath.includes(":\\") && !filePath.startsWith("\\\\"));

        if (isAndroidOrInvalidPath) {
          // Intentar resolver desde la biblioteca de música cargada en memoria
          const queryTitle = (title || filePath.replace(/.*[/\\]/, "")).toLowerCase().trim();
          const queryArtist = (artist || "").toLowerCase().trim();

          const foundMusic = library.items.find(item => {
            const itemTitle = (item.title || "").toLowerCase();
            const relFolder = (item.relativeFolder || "").toLowerCase();
            if (queryTitle && itemTitle === queryTitle) return true;
            if (queryTitle && itemTitle.includes(queryTitle)) return true;
            if (queryArtist && relFolder.includes(queryArtist) && itemTitle.includes(queryTitle)) return true;
            return false;
          });

          if (foundMusic) {
            handleOpenFile(foundMusic.path, currentTime, editMode);
            return;
          }

          // Si no se encuentra en las carpetas locales de la PC, avisar de manera amigable
          const displayName = title || filePath.replace(/.*[/\\]/, "") || "el archivo";
          setSynapseToastFile({
            fileName: displayName,
            savedPath: "",
            sizeBytes: 0,
            mediaType: "audio",
          });
          return;
        }

        handleOpenFile(filePath, currentTime, editMode);
      }
    });

    const unlistenFileReceivedPromise = listen<SynapseReceivedFile>("prisma://file-received", (event) => {
      if (event.payload) {
        setSynapseToastFile(event.payload);
        library.refresh();
        imageLibrary.refresh();
        videoLibrary.refresh();
      }
    });

    const unlistenSynapseSendPromise = listen<string>("prisma://synapse-send", (event) => {
      if (event.payload) setSendModalFile({ path: event.payload, title: event.payload.replace(/.*[/\\]/, "") });
    });

    const unlistenNavigatePromise = listen<string>("prisma://navigate", (event) => {
      if (event.payload && event.payload in VIEW_TITLES) {
        setActiveView(event.payload as AppView);
      }
    });

    const unlistenRemotePromise = listen<{ command: string; value?: number }>("prisma://remote-command", (event) => {
      const { command, value } = event.payload || {};
      const videoEl = document.querySelector<HTMLVideoElement>("video.video-player-media, video");

      switch (command) {
        case "play_pause": {
          if (activeView === "video_player") {
            window.dispatchEvent(new CustomEvent("prisma-video-toggle-play"));
          } else {
            void playback.toggle();
          }
          break;
        }
        case "seek_backward": {
          if (activeView === "video_player") {
            window.dispatchEvent(new CustomEvent("prisma-video-seek", { detail: { delta: -10 } }));
          } else {
            const current = playback.snapshot.positionSeconds ?? 0;
            void playback.seek(Math.max(0, current - 10));
            triggerGlobalSeekOsd("backward", 10);
          }
          break;
        }
        case "seek_forward": {
          if (activeView === "video_player") {
            window.dispatchEvent(new CustomEvent("prisma-video-seek", { detail: { delta: 10 } }));
          } else {
            const current = playback.snapshot.positionSeconds ?? 0;
            void playback.seek(current + 10);
            triggerGlobalSeekOsd("forward", 10);
          }
          break;
        }
        case "previous": {
          window.dispatchEvent(new CustomEvent("prisma-video-prev"));
          window.dispatchEvent(new CustomEvent("prisma-gallery-prev"));
          if (activeView !== "video_player" && activeView !== "images") {
            playback.previous();
          }
          break;
        }
        case "next": {
          window.dispatchEvent(new CustomEvent("prisma-video-next"));
          window.dispatchEvent(new CustomEvent("prisma-gallery-next"));
          if (activeView !== "video_player" && activeView !== "images") {
            playback.next();
          }
          break;
        }
        case "shuffle": {
          if (activeView === "video_player") {
            window.dispatchEvent(new CustomEvent("prisma-video-shuffle"));
          } else {
            window.dispatchEvent(new CustomEvent("prisma-playback-shuffle"));
          }
          break;
        }
        case "volume_up": {
          if (activeView === "video_player") {
            window.dispatchEvent(new CustomEvent("prisma-video-volume", { detail: { delta: 5 } }));
          } else {
            const currentVol = playback.snapshot.volume ?? 100;
            const nextVol = Math.min(100, currentVol + 5);
            void playback.setVolume(nextVol);
          }
          break;
        }
        case "volume_down": {
          if (activeView === "video_player") {
            window.dispatchEvent(new CustomEvent("prisma-video-volume", { detail: { delta: -5 } }));
          } else {
            const currentVol = playback.snapshot.volume ?? 100;
            const nextVol = Math.max(0, currentVol - 5);
            void playback.setVolume(nextVol);
          }
          break;
        }
        case "toggle_mute": {
          if (activeView === "video_player") {
            window.dispatchEvent(new CustomEvent("prisma-video-mute"));
          } else {
            const currentVol = playback.snapshot.volume ?? 100;
            if (currentVol > 0) {
              void playback.setVolume(0);
            } else {
              void playback.setVolume(100);
            }
          }
          break;
        }
        case "toggle_subtitles": {
          window.dispatchEvent(new CustomEvent("prisma-video-toggle-subtitles"));
          break;
        }
        case "toggle_audio_track": {
          window.dispatchEvent(new CustomEvent("prisma-video-toggle-audio-track"));
          break;
        }
        case "fullscreen": {
          if (activeView === "video_player") {
            window.dispatchEvent(new CustomEvent("prisma-video-fullscreen"));
          } else if (activeView === "images") {
            window.dispatchEvent(new CustomEvent("prisma-gallery-fullscreen"));
          } else if (document.fullscreenElement) {
            void document.exitFullscreen().catch(() => { });
          } else {
            void document.documentElement.requestFullscreen().catch(() => { });
          }
          break;
        }
        case "escape": {
          window.dispatchEvent(new CustomEvent("prisma-gallery-escape"));
          if (document.fullscreenElement) {
            void document.exitFullscreen().catch(() => { });
          } else if (activeView === "video_player") {
            const targetReturnView = videoReturnView && videoReturnView !== "video_player" ? videoReturnView : "videos";
            setIsPip(false);
            setIsVideoPlaying(false);
            setIsEqualizerModalOpen(false);
            setActiveVideoPath(null);
            setActiveVideoInitialTime(undefined);
            setActiveVideoSessionItems([]);
            setActiveView(targetReturnView);
          }
          break;
        }
        case "quick_look": {
          void invoke("quick_look_toggle").catch(() => { });
          break;
        }
        case "lyrics":
        case "toggle_lyrics":
        case "fullscreen_lyrics": {
          setActiveView("player");
          window.dispatchEvent(new CustomEvent("prisma-music-toggle-fullscreen-lyrics"));
          break;
        }
        case "queue":
        case "toggle_queue": {
          setActiveView("player");
          window.dispatchEvent(new CustomEvent("prisma-music-tab", { detail: { tab: "queue" } }));
          break;
        }
        case "previa":
        case "music_cover": {
          setActiveView("player");
          window.dispatchEvent(new CustomEvent("prisma-music-tab", { detail: { tab: "cover" } }));
          break;
        }
        case "search":
        case "type_text": {
          const text = (event.payload as { text?: string })?.text;
          if (text !== undefined) {
            const searchInput = document.querySelector<HTMLInputElement>("input[type='search'], input[placeholder*='Buscar'], input[placeholder*='buscar']");
            if (searchInput) {
              searchInput.focus();
              searchInput.value = text;
              searchInput.dispatchEvent(new Event("input", { bubbles: true }));
              searchInput.dispatchEvent(new Event("change", { bubbles: true }));
            }
            window.dispatchEvent(new CustomEvent("prisma-remote-search", { detail: { query: text } }));
          }
          break;
        }
      }
    });

    const handleOpenConverter = (e: Event) => {
      const customEvent = e as CustomEvent<ConverterOpenRequest>;
      setActiveView("converter");
      if (customEvent.detail?.path || customEvent.detail?.paths) {
        setConverterRequest(customEvent.detail);
      }
    };
    window.addEventListener("prisma-open-converter", handleOpenConverter);

    const handleOpenRenamer = (e: Event) => {
      const customEvent = e as CustomEvent<{ folderPath?: string; filterMode?: string }>;
      setActiveView("renamer");
      if (customEvent.detail?.folderPath) {
        setTimeout(() => {
          window.dispatchEvent(
            new CustomEvent("prisma-renamer-load-folder", { detail: customEvent.detail })
          );
        }, 120);
      }
    };
    window.addEventListener("prisma-open-renamer", handleOpenRenamer);

    const handleOpenDuplicates = () => {
      setActiveView("duplicates");
    };
    window.addEventListener("prisma-open-duplicates", handleOpenDuplicates);

    const handleOpenComparator = () => {
      setActiveView("comparator");
    };
    window.addEventListener("prisma-open-comparator", handleOpenComparator);

    const handleGlobalContextMenu = (e: MouseEvent) => {
      const target = e.target as HTMLElement | null;
      const isEditable =
        target &&
        (target.tagName === "INPUT" ||
          target.tagName === "TEXTAREA" ||
          target.isContentEditable);
      if (!isEditable) {
        e.preventDefault();
      }
    };

    const handleSendToSuperGallery = (e: Event) => {
      const customEvent = e as CustomEvent<{ path: string; title?: string }>;
      if (customEvent.detail?.path) {
        setSendModalFile({
          path: customEvent.detail.path,
          title: customEvent.detail.title,
        });
      }
    };

    const unlistenCloseRequestedPromise = listen("prisma://window-close-requested", () => {
      // Si el vídeo se encuentra en Picture-in-Picture (PiP), NO pausar:
      // el usuario desea continuar viendo y escuchando el vídeo en la ventana flotante mientras la ventana principal se oculta a la bandeja.
      const isPipActive = Boolean(document.pictureInPictureElement) || isPipRef.current;
      if (isPipActive) {
        return;
      }

      // Al pulsar X o atajo de cierre con el vídeo maximizado / reproductor principal normal,
      // pausar inmediatamente antes de ocultar
      window.dispatchEvent(new CustomEvent("prisma-video-pause"));
      document.querySelectorAll<HTMLVideoElement>("video").forEach((v) => {
        if (!v.paused) v.pause();
      });
      setIsVideoPlaying(false);
    });

    const unlistenGlobalMultiOutputPromise = listen<{ enabled: boolean }>("prisma://multi-output-shortcut-toggled", (event) => {
      showGlobalFavToast(event.payload.enabled ? "🔊 Salidas múltiples activadas" : "🔊 Salidas múltiples desactivadas");
    });

    const handleGlobalKeyDown = (e: KeyboardEvent) => {
      if (
        e.target instanceof HTMLInputElement ||
        e.target instanceof HTMLTextAreaElement ||
        (e.target as HTMLElement)?.isContentEditable
      ) {
        return;
      }

      if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === "o" && !e.altKey && !e.metaKey) {
        e.preventDefault();
        const activating = !multiOutput.config.enabled;
        void multiOutput.toggle().then((success) => {
          if (success) showGlobalFavToast(activating ? "🔊 Salidas múltiples activadas" : "🔊 Salidas múltiples desactivadas");
        });
        return;
      }

      // Segundo plano sin pausar: H o Shift + H.
      if (
        (e.key.toLowerCase() === "h" && !e.ctrlKey && !e.altKey && !e.metaKey)
      ) {
        e.preventDefault();
        void invoke("window_hide_to_background", { pauseVideo: false });
        return;
      }

      // Atajo para cerrar / minimizar ventana (Ctrl + W): no pausar si está en PiP
      if (e.ctrlKey && e.key.toLowerCase() === "w") {
        e.preventDefault();
        const isPipActive = Boolean(document.pictureInPictureElement) || isPipRef.current;
        void invoke("window_hide_to_background", { pauseVideo: !isPipActive });
        return;
      }

      // El visor de fotos usa sus propias teclas y no debe alterar ni mostrar controles de audio.
      // Sigue permitiendo volumen al explorar la biblioteca sin abrir una imagen.
      if (activeView !== "video_player" && !document.getElementById("image-cinema-container")) {
        const isVolUp =
          e.key === "ArrowUp" ||
          e.key === "+" ||
          e.key === "=" ||
          e.code === "NumpadAdd";

        const isVolDown =
          e.key === "ArrowDown" ||
          e.key === "-" ||
          e.key === "_" ||
          e.code === "NumpadSubtract";

        const isMute =
          e.key.toLowerCase() === "m" && !e.ctrlKey && !e.altKey && !e.metaKey;

        if (isVolUp) {
          e.preventDefault();
          const currentVol = playback.snapshot.volume ?? 100;
          const nextVol = Math.min(100, currentVol + 5);
          void playback.setVolume(nextVol);
          triggerGlobalVolumeOsd(nextVol, false);
          return;
        }
        if (isVolDown) {
          e.preventDefault();
          const currentVol = playback.snapshot.volume ?? 100;
          const nextVol = Math.max(0, currentVol - 5);
          void playback.setVolume(nextVol);
          triggerGlobalVolumeOsd(nextVol, nextVol === 0);
          return;
        }
        if (isMute) {
          e.preventDefault();
          const currentVol = playback.snapshot.volume ?? 100;
          if (currentVol > 0) {
            void playback.setVolume(0);
            triggerGlobalVolumeOsd(0, true);
          } else {
            void playback.setVolume(100);
            triggerGlobalVolumeOsd(100, false);
          }
          return;
        }

        // Avance y retroceso de 10s en música con Shift + Flechas o J / L
        const isSeekFwd =
          (e.shiftKey && e.key === "ArrowRight") ||
          (e.key.toLowerCase() === "l" && !e.ctrlKey && !e.altKey && !e.metaKey);
        const isSeekBack =
          (e.shiftKey && e.key === "ArrowLeft") ||
          (e.key.toLowerCase() === "j" && !e.ctrlKey && !e.altKey && !e.metaKey);

        if (isSeekFwd) {
          e.preventDefault();
          const current = playback.snapshot.positionSeconds ?? 0;
          const duration = playback.snapshot.durationSeconds ?? 0;
          const next = duration > 0 ? Math.min(duration, current + 10) : current + 10;
          void playback.seek(next);
          triggerGlobalSeekOsd("forward", 10);
          return;
        }
        if (isSeekBack) {
          e.preventDefault();
          const current = playback.snapshot.positionSeconds ?? 0;
          const next = Math.max(0, current - 10);
          void playback.seek(next);
          triggerGlobalSeekOsd("backward", 10);
          return;
        }

        // Alternar favorito de la pista musical activa con la tecla D
        const isFavMusicKey =
          e.key.toLowerCase() === "d" && !e.ctrlKey && !e.altKey && !e.metaKey;

        if (isFavMusicKey) {
          const effectiveAudio = playback.snapshot.path || playback.queue.currentItem?.path;
          if (effectiveAudio) {
            e.preventDefault();
            const nextFav = favorites.toggleFavorite(effectiveAudio, "music");
            showGlobalFavToast(nextFav ? "❤️ Añadido a favoritos" : "🤍 Eliminado de favoritos");
            return;
          }
        }

        // Conmutar normalización de volumen acústica (ReplayGain / AGC) con Shift + N
        const isToggleNorm =
          e.shiftKey &&
          e.key.toLowerCase() === "n" &&
          !e.ctrlKey &&
          !e.altKey &&
          !e.metaKey;

        if (isToggleNorm) {
          e.preventDefault();
          window.dispatchEvent(new CustomEvent("prisma-toggle-volume-normalization"));
          showGlobalFavToast("🔊 Normalización de volumen acústica (ReplayGain)");
          return;
        }

        // Teclas multimedia de hardware y teclas F6 / F7 / F8
        const isPlayPauseKey =
          e.key === "MediaPlayPause" ||
          e.code === "MediaPlayPause" ||
          (!e.ctrlKey && !e.altKey && !e.metaKey && (e.key === "F7" || e.code === "F7"));
        const isNextKey =
          e.key === "MediaTrackNext" ||
          e.code === "MediaTrackNext" ||
          (!e.ctrlKey && !e.altKey && !e.metaKey && (e.key === "F8" || e.code === "F8"));
        const isPrevKey =
          e.key === "MediaTrackPrevious" ||
          e.code === "MediaTrackPrevious" ||
          (!e.ctrlKey && !e.altKey && !e.metaKey && (e.key === "F6" || e.code === "F6"));
        const isStopKey = e.key === "MediaStop" || e.code === "MediaStop";

        if (isPlayPauseKey) {
          e.preventDefault();
          if (isPip) {
            const videoEl = document.querySelector<HTMLVideoElement>("video.video-stage-surface, video");
            if (videoEl) {
              if (videoEl.paused) void videoEl.play().catch(() => {});
              else videoEl.pause();
            }
          } else {
            void playback.toggle();
          }
          return;
        }
        if (isNextKey) {
          e.preventDefault();
          playback.next();
          return;
        }
        if (isPrevKey) {
          e.preventDefault();
          playback.previous();
          return;
        }
        if (isStopKey) {
          e.preventDefault();
          void playback.pause();
          return;
        }
      }
    };

    const handleCustomSeekOsd = (ev: Event) => {
      const customEv = ev as CustomEvent<{ direction: "forward" | "backward"; seconds?: number }>;
      if (customEv.detail) {
        triggerGlobalSeekOsd(customEv.detail.direction, customEv.detail.seconds ?? 10);
      }
    };

    const handleCustomVolumeOsd = (ev: Event) => {
      const customEv = ev as CustomEvent<{ volume: number; isMuted?: boolean }>;
      if (customEv.detail) {
        triggerGlobalVolumeOsd(customEv.detail.volume, customEv.detail.isMuted ?? false);
      }
    };

    window.addEventListener("keydown", handleGlobalKeyDown);
    window.addEventListener("prisma-global-seek-osd", handleCustomSeekOsd);
    window.addEventListener("prisma-global-volume-osd", handleCustomVolumeOsd);
    window.addEventListener("prisma-send-to-supergallery", handleSendToSuperGallery);
    window.addEventListener("contextmenu", handleGlobalContextMenu);

    return () => {
      window.removeEventListener("keydown", handleGlobalKeyDown);
      window.removeEventListener("prisma-global-seek-osd", handleCustomSeekOsd);
      window.removeEventListener("prisma-global-volume-osd", handleCustomVolumeOsd);
      window.removeEventListener("prisma-open-converter", handleOpenConverter);
      window.removeEventListener("prisma-open-renamer", handleOpenRenamer);
      window.removeEventListener("prisma-open-duplicates", handleOpenDuplicates);
      window.removeEventListener("prisma-open-comparator", handleOpenComparator);
      window.removeEventListener("prisma-send-to-supergallery", handleSendToSuperGallery);
      window.removeEventListener("contextmenu", handleGlobalContextMenu);
      unlistenCloseRequestedPromise.then((unlisten) => unlisten());
      unlistenGlobalMultiOutputPromise.then((unlisten) => unlisten());
      unlistenPromise.then((unlisten) => unlisten());
      unlistenFileReceivedPromise.then((unlisten) => unlisten());
      unlistenSynapseSendPromise.then((unlisten) => unlisten());
      unlistenNavigatePromise.then((unlisten) => unlisten());
      unlistenRemotePromise.then((unlisten) => unlisten());
    };
  }, [handleOpenFile, library, imageLibrary, videoLibrary, activeView, playback, videoReturnView, multiOutput.toggle, multiOutput.config.enabled, mobileAudioOutput.toggle]);

  // ── Sincronización en tiempo real del estado de reproducción hacia Synapse (Mando a Distancia) ──
  useEffect(() => {
    const isVideo = activeView === "video_player";
    const currentTrack = playback.queue.currentItem;
    const isPlaying = isVideo ? true : (!playback.snapshot.paused && !!currentTrack);
    const title = isVideo
      ? activeVideoPath?.replace(/.*[/\\]/, "") || "Vídeo"
      : currentTrack?.title || "";
    const artist = isVideo ? "" : currentTrack?.artist || "";
    const album = isVideo ? "" : (currentTrack as { album?: string })?.album || "";
    const positionMs = Math.round((playback.snapshot.positionSeconds || 0) * 1000);
    const durationMs = Math.round(
      ((playback.snapshot.durationSeconds || currentTrack?.durationSeconds) || 0) * 1000
    );
    const currentPath = isVideo
      ? activeVideoPath
      : (playback.snapshot.path || currentTrack?.path || null);

    const status = {
      isPlaying,
      title,
      artist,
      album,
      positionMs,
      durationMs,
      isVideo,
      path: currentPath,
      artworkUrl: null,
    };
    void invoke("synapse_update_playback", { status }).catch(() => { });
  }, [
    playback.snapshot.paused,
    playback.snapshot.path,
    playback.snapshot.positionSeconds,
    playback.snapshot.durationSeconds,
    playback.queue.currentItem,
    activeView,
    activeVideoPath,
  ]);

  // Salvaguarda reactiva: la vista activa nunca debe quedar en "video_player" sin vídeo cargado
  useEffect(() => {
    if (activeView === "video_player" && !activeVideoPath) {
      const targetReturnView = videoReturnView && videoReturnView !== "video_player" ? videoReturnView : "videos";
      setActiveView(targetReturnView);
    }
  }, [activeView, activeVideoPath, videoReturnView]);

  const playbackRef = useRef(playback);
  useEffect(() => {
    playbackRef.current = playback;
  }, [playback]);

  const activeViewRef = useRef(activeView);
  useEffect(() => {
    activeViewRef.current = activeView;
  }, [activeView]);

  const activeVideoPathRef = useRef(activeVideoPath);
  useEffect(() => {
    activeVideoPathRef.current = activeVideoPath;
  }, [activeVideoPath]);

  useEffect(() => {
    const unlistenPreviewPromise = listen<QuickLookPayload>("quicklook://preview", (event) => {
      if (resumeTimeoutRef.current) {
        window.clearTimeout(resumeTimeoutRef.current);
        resumeTimeoutRef.current = null;
      }

      const mediaType = event.payload?.mediaType;
      const isAudibleMedia = mediaType === "audio" || mediaType === "video";

      if (isAudibleMedia) {
        const currentSnap = playbackRef.current.snapshot;
        // Si la música de Prisma estaba reproduciéndose, pausarla y recordar estado
        if (!currentSnap.paused && currentSnap.path) {
          wasPlayingBeforeQuickLookRef.current = true;
          void playbackRef.current.pause();
        }

        // Si el reproductor de vídeo de Prisma está activo y reproduciéndose, pausarlo
        const videoEl = document.querySelector<HTMLVideoElement>("video.video-stage-surface, video.video-player-media, video");
        if (videoEl && !videoEl.paused) {
          wasVideoPlayingBeforeQuickLookRef.current = true;
          videoEl.pause();
        }
      }
    });

    const unlistenHidePromise = listen("quicklook://hide", () => {
      if (resumeTimeoutRef.current) {
        window.clearTimeout(resumeTimeoutRef.current);
      }
      // Se añade un pequeño retardo para permitir que si se presionó "Abrir en Prisma",
      // el evento prisma://open-media cancele la reanudación de la pista previa.
      resumeTimeoutRef.current = window.setTimeout(() => {
        resumeTimeoutRef.current = null;

        // Al cerrar QuickLook (descartar), si la música de Prisma estaba sonando antes, reanudarla
        // SOLO si no estamos actualmente en el reproductor de vídeo ni hay un vídeo activo
        const isVideoActive =
          activeViewRef.current === "video_player" || Boolean(activeVideoPathRef.current);

        if (wasPlayingBeforeQuickLookRef.current && !isVideoActive) {
          wasPlayingBeforeQuickLookRef.current = false;
          const currentSnap = playbackRef.current.snapshot;
          if (currentSnap.paused && currentSnap.path) {
            void playbackRef.current.resume();
          }
        } else {
          wasPlayingBeforeQuickLookRef.current = false;
        }

        // Al cerrar QuickLook, si el vídeo de Prisma estaba sonando antes, reanudarlo
        if (wasVideoPlayingBeforeQuickLookRef.current) {
          wasVideoPlayingBeforeQuickLookRef.current = false;
          const videoEl = document.querySelector<HTMLVideoElement>("video.video-stage-surface, video.video-player-media, video");
          if (videoEl && videoEl.paused) {
            void videoEl.play().catch(() => { });
          }
        }
      }, 100);
    });

    return () => {
      if (resumeTimeoutRef.current) {
        window.clearTimeout(resumeTimeoutRef.current);
        resumeTimeoutRef.current = null;
      }
      unlistenPreviewPromise.then((u) => u());
      unlistenHidePromise.then((u) => u());
    };
  }, []);

  const activeCustomLib = customLibrariesList.find((l) => `custom_${l.id}` === activeView);
  const searchPlaceholder =
    (
      {
        images: "Buscar en tus imágenes…",
        videos: "Buscar en tus vídeos…",
        music: "Buscar en tu música…",
        comparator: "Buscar en comparador…",
        duplicates: "Buscar duplicados…",
      } as Record<string, string>
    )[activeView] ?? (activeCustomLib ? `Buscar en ${activeCustomLib.label}…` : "Buscar en Prisma…");

  const searchIcon: IconName =
    (
      {
        images: "image",
        videos: "video",
        music: "music",
        comparator: "compare",
        duplicates: "copy",
      } as Record<string, IconName>
    )[activeView] ?? ((activeCustomLib?.icon as IconName) || "search");

  const isCinemaMode = activeView === "video_player" && Boolean(activeVideoPath);

  return (
    <div
      className={`studio-shell ${isCinemaMode ? "is-cinema-mode" : ""}`}
      data-sidebar-density={sidebarDensity}
      data-bento-density={bentoGridDensity}
    >
      {!isCinemaMode ? (
        <AppSidebar
          activeView={activeView}
          backend={playback.capabilities?.backend ?? "Conectando…"}
          enabled={playback.enabled}
          density={sidebarDensity}
          onNavigate={(view) => {
            navigateToView(view);
          }}
        />
      ) : null}

      <div className="studio-workspace">
        {!isCinemaMode ? (
          <header className="workspace-header">
            <div className="workspace-header-title">
              <span className="workspace-kicker">PRISMA</span>
              <strong>
                {VIEW_TITLES[activeView] ||
                  (activeView.startsWith("custom_")
                    ? customLibrariesList.find((l) => l.id === activeView.replace("custom_", ""))?.label ?? ""
                    : "")}
              </strong>
            </div>

            <div className="workspace-header-actions">
              {(mobileAudioOutput.status.enabled || multiOutput.config.enabled) ? (
                <button
                  type="button"
                  className="header-status-pill"
                  onClick={() => navigateToView("equalizer")}
                  title="Abrir Ecualizador & Salidas de audio"
                >
                  <span className="header-status-dot" aria-hidden="true" />
                  <span>
                    {mobileAudioOutput.status.enabled
                      ? `${mobileAudioOutput.status.transport === "usb" ? "USB" : "Wi-Fi"} · Teléfono`
                      : "Salidas múltiples"}
                  </span>
                </button>
              ) : null}

              <div className="header-search">
                <Icon name={searchIcon} />
                <input
                  aria-label="Buscar"
                  placeholder={searchPlaceholder}
                  value={searchQuery}
                  onChange={(e) => setSearchQuery(e.target.value)}
                />
                {searchQuery ? (
                  <button
                    aria-label="Limpiar búsqueda"
                    className="header-search-clear"
                    onClick={() => setSearchQuery("")}
                    type="button"
                  >
                    <Icon name="x" />
                  </button>
                ) : null}
              </div>
            </div>
          </header>
        ) : null}

        <main className={`studio-content ${activeView === "comparator" ? "is-comparison-view" : ""} ${activeView === "converter" ? "is-converter-view" : ""} ${isCinemaMode ? "is-cinema-mode" : ""}`}>
          {activeView === "home" ? (
            <HomeDashboard
              musicPlayback={{ snapshot: playback.snapshot, onToggle: () => void playback.toggle(), onPrevious: () => playback.previous(), onNext: () => playback.next() }}
              error={library.error ?? imageLibrary.error ?? videoLibrary.error}
              imageFolders={imageLibrary.folders}
              images={imageLibrary.items}
              loading={library.loading || imageLibrary.loading || videoLibrary.loading}
              sourcesReady={library.sourcesLoaded && imageLibrary.sourcesLoaded && videoLibrary.sourcesLoaded}
              musicFolders={library.folders}
              musicItems={library.items}
              onOpenFolders={() => navigateToView("folders")}
              onOpenImages={() => navigateToView("images")}
              onOpenVideos={() => navigateToView("videos")}
              onOpenPlaylists={() => navigateToView("playlists")}
              onOpenLiveWallpapers={() => navigateToView("live_wallpapers")}
              onOpenImage={handleOpenImage}
              onPlayMusic={(path, sessionItems, queueName) =>
                playMusicItem(path, false, undefined, sessionItems, queueName)
              }
              onPlayVideo={playVideoItem}
              onPlayPlaylist={(path) => {
                addToHistory(path, "playlist");
                setActiveView("playlists");
              }}
              videoFolders={videoLibrary.folders}
              videos={videoLibrary.items}
              confirmDeletion={confirmDeletion}
              onRefreshImages={() => imageLibrary.refresh()}
            />
          ) : null}

          {activeView === "folders" ? (
            <LibrarySources
              images={imageLibrary}
              music={library}
              onPlay={playMusicItem}
              videos={videoLibrary}
            />
          ) : null}

          {activeView === "music" ? (
            <MusicLibrary
              error={library.error}
              folders={library.folders}
              items={library.items}
              loading={library.loading}
              currentPlayingPath={playback.snapshot.path}
              isPlaying={!playback.snapshot.paused}
              onAdd={library.addFolder}
              onAddToQueue={(items) => playback.queue.addToQueue(items)}
              onOpenFolders={() => setActiveView("folders")}
              onPlay={playMusicItem}
              onPlayQueue={(items, idx, name) => {
                playback.playQueue(items, idx, name);
              }}
              onPlayFolder={(folderName, items, idx) => {
                playback.playFolder(folderName, items, idx);
              }}
              confirmDeletion={confirmDeletion}
              onRefresh={() => library.refresh()}
              searchQuery={searchQuery}
            />
          ) : null}

          {activeView === "images" ? (
            <VisualLibrary
              error={imageLibrary.error}
              folders={imageLibrary.folders}
              initialImageSessionList={activeImageSessionItems}
              initialSelectedImagePath={activeInitialImagePath}
              items={imageLibrary.items}
              kind="image"
              loading={imageLibrary.loading}
              onAdd={imageLibrary.addFolder}
              onClearInitialSelectedImage={() => {
                setActiveInitialImagePath(null);
              }}
              onCloseViewer={() => {
                setActiveImageSessionItems(null);
                if (imageReturnView && imageReturnView !== "images") {
                  const target = imageReturnView;
                  setImageReturnView(null);
                  setActiveView(target);
                }
              }}
              onOpenFolders={() => setActiveView("folders")}
              onOpenVideo={playVideoItem}
              confirmDeletion={confirmDeletion}
              onRefresh={() => imageLibrary.refresh()}
              searchQuery={searchQuery}
            />
          ) : null}

          {activeView === "videos" ? (
            <VisualLibrary
              error={videoLibrary.error}
              folders={videoLibrary.folders}
              items={videoLibrary.items}
              kind="video"
              loading={videoLibrary.loading}
              onAdd={videoLibrary.addFolder}
              onOpenFolders={() => setActiveView("folders")}
              onOpenVideo={playVideoItem}
              confirmDeletion={confirmDeletion}
              onRefresh={() => videoLibrary.refresh()}
              searchQuery={searchQuery}
            />
          ) : null}

          {activeView.startsWith("custom_") ? (() => {
            const customId = activeView.replace("custom_", "");
            const def = customLibrariesList.find((l) => l.id === customId);
            if (!def) return null;
            return (
              <CustomLibraryView
                confirmDeletion={confirmDeletion}
                definition={def}
                key={def.id}
                onOpenFolders={() => setActiveView("folders")}
                searchQuery={searchQuery}
              />
            );
          })() : null}

          {activeView === "player" ? (
            <>
              {playback.error ? (
                <div className="error-banner" role="alert">
                  <strong>No se pudo completar la acción</strong><span>{playback.error}</span>
                </div>
              ) : null}
              {!playback.enabled && playback.capabilities?.reason ? (
                <div className="error-banner" role="status">
                  <strong>Backend multimedia no disponible</strong><span>{playback.capabilities.reason}</span>
                </div>
              ) : null}
              <PlaybackPreview
                busy={playback.busy}
                capabilities={playback.capabilities}
                enabled={playback.enabled}
                onNext={() => void playback.next()}
                onOpen={() => void playback.chooseFile()}
                onPrevious={() => void playback.previous()}
                onSeek={(seconds) => void playback.seek(seconds)}
                onSelectQueueIndex={playback.playQueueAt}
                onPlayQueue={(queueId) => playback.switchQueueAndPlay(queueId, 0)}
                onToggle={() => void playback.toggle()}
                onVolume={(volume) => void playback.setVolume(volume)}
                onOpenEqualizer={() => setIsEqualizerModalOpen(true)}
                queueState={playback.queue}
                snapshot={playback.snapshot}
              />
            </>
          ) : null}

          {/*
            VideoPlayer se mantiene montado mientras haya un vídeo activo (incluido modo PiP).
            En modo PiP se mantiene fuera del flujo visual (con position fixed / off-screen)
            para que el elemento <video> siga vivo en el compositor de Chromium sin interrupciones.
          */}
          {activeVideoPath && (activeView === "video_player" || isPip) ? (
            <div
              style={
                activeView === "video_player"
                  ? { display: "contents" }
                  : {
                    position: "fixed",
                    top: "-9999px",
                    left: "-9999px",
                    width: "1px",
                    height: "1px",
                    opacity: 0,
                    pointerEvents: "none",
                    zIndex: -1,
                  }
              }
            >
              <VideoPlayer
                confirmDeletion={confirmDeletion}
                initialTime={activeVideoInitialTime}
                onBack={() => {
                  // Limpiar sesión completamente al volver (Esc): desmonta el <video> y detiene el audio
                  setIsPip(false);
                  setIsVideoPlaying(false);
                  setIsEqualizerModalOpen(false);
                  setActiveVideoPath(null);
                  setActiveVideoInitialTime(undefined);
                  setActiveVideoSessionItems([]);
                  const targetReturnView = videoReturnView && videoReturnView !== "video_player" ? videoReturnView : "videos";
                  setActiveView(targetReturnView);
                }}
                onPipChange={handlePipChange}
                onPlayingChange={setIsVideoPlaying}
                onRefresh={() => videoLibrary.refresh()}
                onSelectVideo={(path) => {
                  setActiveVideoPath(path);
                  setActiveVideoInitialTime(undefined);
                }}
                isEqualizerOpen={isEqualizerModalOpen}
                onOpenEqualizer={() => setIsEqualizerModalOpen((prev) => !prev)}
                path={activeVideoPath}
                videoItems={activeVideoSessionItems.length > 0 ? activeVideoSessionItems : videoLibrary.items}
              />
            </div>
          ) : null}


          {activeView === "settings" ? (
            <AppSettings
              images={imageLibrary}
              music={library}
              onPlay={playMusicItem}
              onThemeChange={setTheme}
              theme={theme}
              resolvedTheme={resolvedTheme}
              accentColor={accentColor}
              onAccentColorChange={setAccentColor}
              backgroundVariant={backgroundVariant}
              lightBackgroundVariant={lightBackgroundVariant}
              darkBackgroundVariant={darkBackgroundVariant}
              onBackgroundVariantChange={setBackgroundVariant}
              dynamicMusicTheme={dynamicMusicTheme}
              onDynamicMusicThemeChange={setDynamicMusicTheme}
              isMusicPaletteActive={isMusicPaletteActive}
              videos={videoLibrary}
            />
          ) : null}

          {activeView === "about" ? <AboutView /> : null}

          {activeView === "favorites" ? (
            <FavoritesView
              images={imageLibrary.items}
              musicItems={library.items}
              onAddToQueue={(item) => {
                const { title, artist } = resolveLibraryTrackInfo(item);
                playback.queue.addToQueue([
                  {
                    id: item.path,
                    path: item.path,
                    title,
                    artist: artist || null,
                    folder: item.relativeFolder,
                    sizeBytes: item.sizeBytes,
                  },
                ]);
              }}
              onOpenImage={handleOpenImage}
              onPlayMusic={(path, sessionItems, queueName) =>
                playMusicItem(path, false, undefined, sessionItems, queueName)
              }
              onPlayVideo={playVideoItem}
              videos={videoLibrary.items}
            />
          ) : null}

          {activeView === "history" ? (
            <HistoryView
              images={imageLibrary.items}
              musicItems={library.items}
              onOpenImage={handleOpenImage}
              onPlayMusic={(path, sessionItems, queueName) =>
                playMusicItem(path, false, undefined, sessionItems, queueName)
              }
              onPlayVideo={playVideoItem}
              videos={videoLibrary.items}
            />
          ) : null}
          {activeView === "playlists" ? (
            <PlaylistsView
              onPlayMusic={(path) => playMusicItem(path)}
              onPlayQueue={(items, idx, name) => playback.playQueue(items, idx, name)}
              onPlayVideo={playVideoItem}
            />
          ) : null}
          {activeView === "equalizer" ? (
            <DspEqualizerView
              isPlaying={isPrismaPlaying}
            />
          ) : null}
          {activeView === "renamer" ? <BatchRenamerView /> : null}
          {activeView === "comparator" ? (
            <ImageComparisonModal
              embedded={true}
              itemsList={[...imageLibrary.items, ...videoLibrary.items, ...library.items.map((it) => createVisualItemFromPath(it.path))]}
              onClose={() => setActiveView("home")}
            />
          ) : null}
          {activeView === "converter" ? <PrismaConvertView incomingRequest={converterRequest} onRequestConsumed={() => setConverterRequest(null)} /> : null}
          {activeView === "duplicates" ? (
            <DuplicatesScannerModal
              embedded={true}
              isOpen={true}
              kind="image"
              onClose={() => setActiveView("home")}
              onRefreshLibrary={() => {
                imageLibrary.refresh();
                videoLibrary.refresh();
              }}
            />
          ) : null}
          {activeView === "wallpapers" ? <WallpapersView /> : null}
          {activeView === "live_wallpapers" ? <LiveWallpapersView /> : null}
          {activeView === "screen_capture" ? <ScreenCaptureView /> : null}
        </main>
      </div>

      {activeDocumentItem ? (
        <DocumentViewer
          item={activeDocumentItem}
          initialMode={activeDocumentInitialMode}
          onClose={() => {
            setActiveDocumentItem(null);
            setActiveDocumentInitialMode(undefined);
          }}
        />
      ) : null}

      <SynapseToast
        file={synapseToastFile}
        onClose={() => setSynapseToastFile(null)}
        onOpenFile={handleOpenFile}
      />

      <SendToSuperGalleryModal
        filePath={sendModalFile?.path ?? null}
        fileTitle={sendModalFile?.title}
        isOpen={Boolean(sendModalFile)}
        onClose={() => {
          setSendModalFile(null);
          // Si quedaban archivos en la cola, se abre el siguiente.
          const next = sendQueueRef.current.shift();
          if (next) {
            setSendModalFile({ path: next, title: next.replace(/.*[/\\]/, "") });
          }
        }}
      />

      {/* Indicador de grabación: vive en la ventana principal porque el overlay
          debe ocultarse durante la captura para no aparecer en el vídeo. */}
      <RecordingHud onAddToVideoLibrary={(folder) => void videoLibrary.addFolder(folder)} />

      {/* Zona de recepción del sistema: es una ventana propia, siempre encima,
          anclada en el borde superior de la pantalla. Funciona desde el
          Explorador de archivos o cualquier otra aplicación. */}

      <DspEqualizerModal
        isOpen={isEqualizerModalOpen}
        isPlaying={isPrismaPlaying}
        onClose={() => setIsEqualizerModalOpen(false)}
      />

      <SeekOsd
        direction={globalSeekOsd.direction}
        revision={globalSeekOsd.revision}
        seconds={globalSeekOsd.seconds}
        style={{ position: "fixed" }}
        visible={globalSeekOsd.visible && activeView !== "video_player"}
      />

      <VolumeOsd
        volume={globalVolumeOsd.volume}
        isMuted={globalVolumeOsd.isMuted}
        className="is-global"
        visible={globalVolumeOsd.visible && activeView !== "video_player"}
      />

      {globalFavToast ? (
        <div
          className="global-fav-toast"
          style={{
            position: "fixed",
            top: "24px",
            left: "50%",
            transform: "translateX(-50%)",
            zIndex: 99999,
            padding: "8px 22px",
            borderRadius: "9999px",
            background: "rgba(20, 20, 26, 0.92)",
            backdropFilter: "blur(16px)",
            WebkitBackdropFilter: "blur(16px)",
            border: "1px solid rgba(255, 255, 255, 0.2)",
            color: "#fff",
            fontSize: "0.84rem",
            fontWeight: 750,
            boxShadow: "0 8px 30px rgba(0, 0, 0, 0.5)",
            pointerEvents: "none",
            display: "flex",
            alignItems: "center",
            gap: "8px",
          }}
        >
          <span>{globalFavToast}</span>
        </div>
      ) : null}
    </div>
  );
}

export function App() {
  return (
    <DspProvider>
      <AppContent />
    </DspProvider>
  );
}
