import { useCallback, useEffect, useRef, useState } from "react";
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { Icon } from "../../../shared/ui/Icon";
import { ConfirmDialog } from "../../../shared/ui/ConfirmDialog";
import { ContextMenu } from "../../../shared/ui/ContextMenu";
import { cleanPath } from "../../../shared/mediaTree";
import { useFavorites } from "../../../shared/useFavorites";
import { useMediaDelete } from "../../../shared/useMediaDelete";
import { useMediaRename } from "../../../shared/useMediaRename";
import { RenameMediaDialog } from "../../../shared/ui/RenameMediaDialog";
import { addToHistory } from "../../../shared/useHistory";
import type { VisualLibraryItem } from "../model/types";
import { ImageEditor } from "./editor/ImageEditor";
import { invalidateImagePreview } from "./VisualThumbnail";
import { ImageComparisonModal } from "../../comparison";
import { quickLookClient } from "../../quick_look/tauri/client";
import { ViewerToolsMenu } from "./components/ViewerToolsMenu";
import { ImageInfoDrawer } from "./components/ImageInfoDrawer";
import { copyImageToClipboard } from "../services/imageClipboard";
import { handleNativeDragPointerDown } from "../../../shared/useNativeFileDrag";
import { useRenderableImage } from "../hooks/useRenderableImage";
import { ImageLoadingState } from "../../../shared/ui/ImageLoadingState";
import "./visual-library.css";
import "./image-viewer.css";

export interface ImageViewerProps {
  item: VisualLibraryItem;
  itemsList?: VisualLibraryItem[];
  onClose: () => void;
  onSelectImage?: (item: VisualLibraryItem) => void;
  confirmDeletion: boolean;
  onRefresh: () => void | Promise<void>;
}

const IMAGE_CROSSFADE_MS = 480;

export function ImageViewer({
  item,
  itemsList = [],
  onClose,
  onSelectImage,
  confirmDeletion,
  onRefresh,
}: ImageViewerProps) {
  const [currentItem, setCurrentItem] = useState<VisualLibraryItem>(item);
  const [imageRevision, setImageRevision] = useState<number>(() => item.modifiedAtMillis || Date.now());
  const [isSlideshowActive, setIsSlideshowActive] = useState(false);
  const [isFullscreen, setIsFullscreen] = useState(false);
  const [showInfoDrawer, setShowInfoDrawer] = useState(false);
  const [showControls, setShowControls] = useState(false);
  const controlsTimeoutRef = useRef<number | null>(null);
  const initialFitScaleRef = useRef<number>(1);

  const [zoomScale, setZoomScale] = useState(1);
  const [panOffset, setPanOffset] = useState<{ x: number; y: number }>({ x: 0, y: 0 });
  const [isDragging, setIsDragging] = useState(false);
  const dragStartRef = useRef<{ x: number; y: number }>({ x: 0, y: 0 });
  const initialPanRef = useRef<{ x: number; y: number }>({ x: 0, y: 0 });
  const [isAutoFitActive, setIsAutoFitActive] = useState(false);
  const isAutoFitRef = useRef(false); // Ref para evitar stale closure en onLoad
  const [isMoveMode, setIsMoveMode] = useState(false);
  const [zoomToast, setZoomToast] = useState<string | null>(null);
  const zoomToastTimerRef = useRef<number | null>(null);
  const [viewerToastText, setViewerToastText] = useState<string | null>(null);
  const viewerToastTimerRef = useRef<number | null>(null);

  const showViewerToast = useCallback((text: string) => {
    if (viewerToastTimerRef.current) window.clearTimeout(viewerToastTimerRef.current);
    setViewerToastText(text);
    viewerToastTimerRef.current = window.setTimeout(() => setViewerToastText(null), 1800);
  }, []);
  const showFavToast = showViewerToast;

  const toggleMoveMode = useCallback(() => {
    setIsMoveMode((prev) => {
      const next = !prev;
      showViewerToast(next ? "✋ Modo mover activado (M)" : "✋ Modo mover desactivado");
      return next;
    });
  }, [showViewerToast]);

  const [isCopied, setIsCopied] = useState(false);
  const copiedTimerRef = useRef<number | null>(null);

  const handleCopyCurrentImage = useCallback(async () => {
    const success = await copyImageToClipboard(currentItem.path, imgRef.current);
    if (success) {
      setIsCopied(true);
      if (copiedTimerRef.current) window.clearTimeout(copiedTimerRef.current);
      copiedTimerRef.current = window.setTimeout(() => setIsCopied(false), 1200);
      showViewerToast("📋 Imagen copiada al portapapeles");
    } else {
      showViewerToast("❌ No se pudo copiar la imagen");
    }
  }, [currentItem.path, showViewerToast]);
  const [isEntering, setIsEntering] = useState(false);
  const [previousLayer, setPreviousLayer] = useState<{
    item: VisualLibraryItem;
    scale: number;
    pan: { x: number; y: number };
  } | null>(null);
  const clearPrevTimerRef = useRef<number | null>(null);
  const renderedImage = useRenderableImage(currentItem.path, imageRevision);
  const renderedPreviousImage = useRenderableImage(previousLayer?.item.path ?? "", previousLayer?.item.modifiedAtMillis ?? 0);
  const suppressTransformTransitionRef = useRef(true);
  const isToolsMenuOpenRef = useRef(false);

  const imgRef = useRef<HTMLImageElement | null>(null);
  const containerRef = useRef<HTMLDivElement | null>(null);
  const favorites = useFavorites();

  const activeList = itemsList.length > 0 ? itemsList : [currentItem];
  const currentIndex = activeList.findIndex((it) => it.path === currentItem.path);

  const mediaDelete = useMediaDelete({
    confirmDeletion,
    onRefresh,
    onDeleted: () => {
      if (activeList.length > 1) {
        // Navegar a la siguiente sin fundido cruzado (el archivo eliminado ya no puede recargarse)
        const next = activeList[(currentIndex + 1) % activeList.length];
        if (next && next.path !== currentItem.path) {
          setPreviousLayer(null);
          setCurrentItem(next);
          setIsEntering(false);
          addToHistory(next.path, "image");
          onSelectImage?.(next);
        } else {
          closeViewer();
        }
      } else {
        closeViewer();
      }
    },
  });

  const [isEditing, setIsEditing] = useState(false);
  const [isComparing, setIsComparing] = useState(false);

  const mediaRename = useMediaRename({
    onRefresh,
    onRenamed: (result) => {
      setCurrentItem((prev) => ({
        ...prev,
        path: result.newPath,
        title: result.newName,
      }));
      onSelectImage?.({
        ...currentItem,
        path: result.newPath,
        title: result.newName,
      });
    },
  });

  const handleSaveSuccess = (savedPath: string, isOverwrite: boolean) => {
    invalidateImagePreview(savedPath);
    const rev = Date.now();
    setImageRevision(rev);
    setIsEditing(false);
    resetImageTransform();
    if (!isOverwrite) {
      const fileName = savedPath.replace(/\\/g, "/").split("/").pop() || "imagen.png";
      const newItem: VisualLibraryItem = {
        ...currentItem,
        path: savedPath,
        title: fileName,
        modifiedAtMillis: rev,
      };
      setCurrentItem(newItem);
      onSelectImage?.(newItem);
    } else {
      setCurrentItem({ ...currentItem, modifiedAtMillis: rev });
    }
    void onRefresh();
  };

  const showZoomToast = (scale: number) => {
    if (zoomToastTimerRef.current) window.clearTimeout(zoomToastTimerRef.current);
    setZoomToast(`${Math.round(scale * 100)}%`);
    zoomToastTimerRef.current = window.setTimeout(() => setZoomToast(null), 1200);
  };

  const setAutoFit = (value: boolean) => {
    isAutoFitRef.current = value;
    setIsAutoFitActive(value);
  };

  const resetImageTransform = (fitScale?: number) => {
    const scale = fitScale ?? initialFitScaleRef.current ?? 1;
    setZoomScale(scale);
    setPanOffset({ x: 0, y: 0 });
    setIsDragging(false);
    setAutoFit(false);
  };

  useEffect(() => {
    if (item.path === currentItem.path) return;
    setCurrentItem(item);
    resetImageTransform();
    setIsMoveMode(false);
    setPreviousLayer(null);
    setIsEntering(false);
    addToHistory(item.path, "image");
  }, [item]);

  // Historial del primer elemento al abrir el visor y foco activo
  useEffect(() => {
    addToHistory(item.path, "image");
    window.focus();
    containerRef.current?.focus();
  }, []);

  const showInfoDrawerRef = useRef(showInfoDrawer);
  showInfoDrawerRef.current = showInfoDrawer;
  const isEditingRef = useRef(isEditing);
  isEditingRef.current = isEditing;
  const isComparingRef = useRef(isComparing);
  isComparingRef.current = isComparing;
  const isDeleteActiveRef = useRef(Boolean(mediaDelete.menu || mediaDelete.pendingDelete));
  isDeleteActiveRef.current = Boolean(mediaDelete.menu || mediaDelete.pendingDelete);
  const isRenameActiveRef = useRef(Boolean(mediaRename.pendingRename));
  isRenameActiveRef.current = Boolean(mediaRename.pendingRename);
  const isHoveringControlsRef = useRef(false);
  const lastMousePosRef = useRef<{ x: number; y: number } | null>(null);
  const openedAtRef = useRef(Date.now());
  const controlsSuppressUntilRef = useRef<number>(Date.now() + 600);
  const hasDraggedRef = useRef<boolean>(false);

  const hasActiveOverlay = useCallback(
    () =>
      isHoveringControlsRef.current ||
      isToolsMenuOpenRef.current ||
      showInfoDrawerRef.current ||
      isEditingRef.current ||
      isComparingRef.current ||
      isDeleteActiveRef.current ||
      isRenameActiveRef.current,
    []
  );

  const resetControlsTimeout = useCallback(() => {
    if (controlsTimeoutRef.current) {
      window.clearTimeout(controlsTimeoutRef.current);
    }
    if (!hasActiveOverlay()) {
      controlsTimeoutRef.current = window.setTimeout(() => {
        if (!hasActiveOverlay()) {
          isHoveringControlsRef.current = false;
          setShowControls(false);
          controlsSuppressUntilRef.current = Date.now() + 450;
        }
      }, 3000);
    }
  }, [hasActiveOverlay]);

  const handleUserActivity = useCallback(
    (e?: MouseEvent | PointerEvent | React.MouseEvent) => {
      // Ignorar durante períodos de supresión (apertura, animación de ocultar, pantalla completa)
      if (Date.now() < controlsSuppressUntilRef.current) return;
      if (Date.now() - openedAtRef.current < 450) {
        if (e && "clientX" in e) {
          lastMousePosRef.current = { x: e.clientX, y: e.clientY };
        }
        return;
      }

      if (e && "clientX" in e) {
        const currentX = e.clientX;
        const currentY = e.clientY;

        if (!lastMousePosRef.current) {
          lastMousePosRef.current = { x: currentX, y: currentY };
          return;
        }

        const dx = currentX - lastMousePosRef.current.x;
        const dy = currentY - lastMousePosRef.current.y;
        const distSq = dx * dx + dy * dy;

        // Requiere al menos 3px de movimiento acumulado real (distSq >= 9)
        // Descarta 100% eventos sintéticos (0px), jitter de micro-sensores o clics estáticos
        if (distSq < 9) {
          return;
        }

        lastMousePosRef.current = { x: currentX, y: currentY };
      }

      const target = e && "target" in e ? (e.target as HTMLElement | null) : null;
      if (target && typeof target.closest === "function") {
        isHoveringControlsRef.current = Boolean(
          target.closest(
            ".image-viewer-top-left, .image-viewer-top-right, .image-viewer-zoom-controls, .image-viewer-nav-btn, .viewer-tools-dropdown-container"
          )
        );
      }

      setShowControls(true);
      resetControlsTimeout();
    },
    [resetControlsTimeout]
  );

  const handleMouseLeave = useCallback(() => {
    if (controlsTimeoutRef.current) {
      window.clearTimeout(controlsTimeoutRef.current);
    }
    if (!hasActiveOverlay()) {
      controlsTimeoutRef.current = window.setTimeout(() => {
        if (!hasActiveOverlay()) {
          isHoveringControlsRef.current = false;
          setShowControls(false);
          controlsSuppressUntilRef.current = Date.now() + 450;
        }
      }, 1000);
    }
  }, [hasActiveOverlay]);

  const isInitialMountRef = useRef(true);
  useEffect(() => {
    if (isInitialMountRef.current) {
      isInitialMountRef.current = false;
      return;
    }
    if (
      showInfoDrawer ||
      isEditing ||
      isComparing ||
      mediaDelete.menu ||
      mediaDelete.pendingDelete ||
      mediaRename.pendingRename
    ) {
      setShowControls(true);
      if (controlsTimeoutRef.current) window.clearTimeout(controlsTimeoutRef.current);
    } else {
      resetControlsTimeout();
    }
  }, [
    showInfoDrawer,
    isEditing,
    isComparing,
    mediaDelete.menu,
    mediaDelete.pendingDelete,
    mediaRename.pendingRename,
    resetControlsTimeout,
  ]);

  const closeViewer = () => {
    if (document.fullscreenElement) {
      void document.exitFullscreen().catch(() => { });
      setIsFullscreen(false);
    }
    resetImageTransform();
    onClose();
  };

  const openConverter = (path: string) => {
    // Cerrar primero: onClose puede restaurar Inicio u otra pantalla de origen.
    closeViewer();
    window.dispatchEvent(new CustomEvent("prisma-open-converter", {
      detail: { path, mode: "image" },
    }));
  };

  const toggleFullscreen = () => {
    const viewerElement = document.querySelector(".image-viewer");
    if (!viewerElement) return;

    if (!document.fullscreenElement) {
      void viewerElement.requestFullscreen().catch(() => { });
      setIsFullscreen(true);
    } else {
      void document.exitFullscreen().catch(() => { });
      setIsFullscreen(false);
    }
    // Al expandir o minimizar con atajo, no mostrar los controles: solo el cambio de pantalla.
    setShowControls(false);
    if (controlsTimeoutRef.current) {
      window.clearTimeout(controlsTimeoutRef.current);
    }
    controlsSuppressUntilRef.current = Date.now() + 2500;
  };

  const applyAutoFitToImage = (img: HTMLImageElement) => {
    const naturalW = img.naturalWidth || img.width;
    const naturalH = img.naturalHeight || img.height;
    if (!naturalW || !naturalH) return;
    const scaleX = window.innerWidth / naturalW;
    const scaleY = window.innerHeight / naturalH;
    const fitScale = Math.round(Math.min(scaleX, scaleY) * 100) / 100;
    setZoomScale(fitScale);
    setPanOffset({ x: 0, y: 0 });
    setIsDragging(false);
  };

  const transitionToImage = (nextItem: VisualLibraryItem) => {
    if (!nextItem || nextItem.path === currentItem.path) return;
    setPreviousLayer({ item: currentItem, scale: zoomScale, pan: panOffset });
    setCurrentItem(nextItem);
    setIsEntering(false);
    suppressTransformTransitionRef.current = true;
    if (clearPrevTimerRef.current) window.clearTimeout(clearPrevTimerRef.current);
    clearPrevTimerRef.current = window.setTimeout(() => setPreviousLayer(null), IMAGE_CROSSFADE_MS);
    addToHistory(nextItem.path, "image");
    onSelectImage?.(nextItem);
  };

  const handlePreviousImage = () => {
    if (activeList.length === 0 || currentIndex < 0) return;
    const prevIndex = (currentIndex - 1 + activeList.length) % activeList.length;
    transitionToImage(activeList[prevIndex]);
  };

  const handleNextImage = () => {
    if (activeList.length === 0 || currentIndex < 0) return;
    const nextIndex = (currentIndex + 1) % activeList.length;
    transitionToImage(activeList[nextIndex]);
  };

  const handleZoomIn = () => {
    setAutoFit(false);
    setZoomScale((prev) => {
      const step = prev < 0.2 ? 0.03 : prev < 0.5 ? 0.05 : 0.25;
      const next = Math.min(10, Math.round((prev + step) * 100) / 100);
      showZoomToast(next);
      return next;
    });
  };

  const handleZoomOut = () => {
    setAutoFit(false);
    setZoomScale((prev) => {
      const step = prev <= 0.15 ? 0.02 : prev <= 0.5 ? 0.05 : 0.25;
      const next = Math.max(0.05, Math.round((prev - step) * 100) / 100);
      if (next <= (initialFitScaleRef.current || 1)) setPanOffset({ x: 0, y: 0 });
      showZoomToast(next);
      return next;
    });
  };

  const handleResetZoom = () => {
    const fitScale = initialFitScaleRef.current || 1;
    resetImageTransform(fitScale);
    showZoomToast(fitScale);
  };

  const handleToggleZoom = () => {
    const fitScale = initialFitScaleRef.current || 1;
    if (zoomScale > fitScale * 1.05) {
      handleResetZoom();
    } else {
      setZoomScale(Math.max(2, fitScale * 2));
    }
  };

  const handleAutoScale = () => {
    if (isAutoFitRef.current) {
      resetImageTransform();
      showZoomToast(1);
      return;
    }

    const img = imgRef.current;
    if (!img) return;

    const naturalW = img.naturalWidth || img.width;
    const naturalH = img.naturalHeight || img.height;
    if (!naturalW || !naturalH) return;

    const scaleX = window.innerWidth / naturalW;
    const scaleY = window.innerHeight / naturalH;
    const fitScale = Math.round(Math.min(scaleX, scaleY) * 100) / 100;

    setZoomScale(fitScale);
    setPanOffset({ x: 0, y: 0 });
    setAutoFit(true);
    showZoomToast(fitScale);
  };

  // Zoom focal y paneo continuo compatible con mouse, lápiz de tableta gráfica (Wacom/Huion/XP-Pen) y touch
  const handleWheel = (e: React.WheelEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setAutoFit(false);

    const rect = e.currentTarget.getBoundingClientRect();
    const mouseRelX = e.clientX - (rect.left + rect.width / 2);
    const mouseRelY = e.clientY - (rect.top + rect.height / 2);

    const oldZoom = zoomScale;
    const step = oldZoom < 0.2 ? 0.02 : oldZoom < 0.5 ? 0.05 : 0.15;
    let nextZoom = e.deltaY < 0 ? oldZoom + step : oldZoom - step;
    nextZoom = Math.max(0.05, Math.min(10, Math.round(nextZoom * 100) / 100));

    const minScale = Math.min(1, (initialFitScaleRef.current || 1) * 0.98);

    if (nextZoom <= minScale) {
      setZoomScale(nextZoom);
      setPanOffset({ x: 0, y: 0 });
      showZoomToast(nextZoom);
      return;
    }

    const ratio = nextZoom / oldZoom;
    const newPanX = mouseRelX - ratio * (mouseRelX - panOffset.x);
    const newPanY = mouseRelY - ratio * (mouseRelY - panOffset.y);

    setZoomScale(nextZoom);
    setPanOffset({
      x: Math.round(newPanX),
      y: Math.round(newPanY),
    });
    showZoomToast(nextZoom);
  };

  const handlePointerDown = (e: React.PointerEvent) => {
    if (!isMoveMode || (e.button !== 0 && e.buttons !== 1)) return;

    e.preventDefault();
    e.stopPropagation();

    try {
      (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    } catch { }

    setIsDragging(true);
    dragStartRef.current = { x: e.clientX, y: e.clientY };
    initialPanRef.current = { ...panOffset };
  };

  useEffect(() => {
    if (!isDragging) return;

    const onPointerMove = (ev: PointerEvent) => {
      const dx = ev.clientX - dragStartRef.current.x;
      const dy = ev.clientY - dragStartRef.current.y;
      if (dx * dx + dy * dy > 16) {
        hasDraggedRef.current = true;
      }
      setPanOffset({
        x: Math.round(initialPanRef.current.x + dx),
        y: Math.round(initialPanRef.current.y + dy),
      });
    };

    const onPointerUp = () => {
      setIsDragging(false);
      window.setTimeout(() => {
        hasDraggedRef.current = false;
      }, 120);
    };

    window.addEventListener("pointermove", onPointerMove);
    window.addEventListener("pointerup", onPointerUp);
    window.addEventListener("pointercancel", onPointerUp);

    return () => {
      window.removeEventListener("pointermove", onPointerMove);
      window.removeEventListener("pointerup", onPointerUp);
      window.removeEventListener("pointercancel", onPointerUp);
    };
  }, [isDragging]);

  // Fullscreen change listener
  useEffect(() => {
    const handleFullscreenChange = () => {
      setIsFullscreen(Boolean(document.fullscreenElement));
    };
    document.addEventListener("fullscreenchange", handleFullscreenChange);
    return () => {
      document.removeEventListener("fullscreenchange", handleFullscreenChange);
      if (controlsTimeoutRef.current) window.clearTimeout(controlsTimeoutRef.current);
    };
  }, []);

  // Mouse activity listener for auto-hiding controls
  useEffect(() => {
    const onActivity = (e: MouseEvent) => {
      handleUserActivity(e);
    };

    window.addEventListener("mousemove", onActivity, { passive: true });
    window.addEventListener("pointermove", onActivity, { passive: true });
    return () => {
      window.removeEventListener("mousemove", onActivity);
      window.removeEventListener("pointermove", onActivity);
    };
  }, [handleUserActivity]);

  const handleContextMenu = (e: React.MouseEvent) => {
    mediaDelete.openMenu(e, {
      path: currentItem.path,
      title: currentItem.title,
      kind: "image",
    });
  };

  const buildContextMenuItems = () => {
    const target = mediaDelete.menu;
    if (!target) return [];
    const isFav = favorites.isFavorite(target.item.path);
    return [
      {
        id: "copy",
        label: "Copiar imagen",
        icon: "copy" as const,
        onSelect: () => void handleCopyCurrentImage(),
      },
      {
        id: "edit",
        label: "Editar imagen",
        icon: "crop" as const,
        onSelect: () => setIsEditing(true),
      },
      {
        id: "compare",
        label: "Comparar con otra imagen",
        icon: "compare" as const,
        onSelect: () => setIsComparing(true),
      },
      {
        id: "upscale",
        label: "Mejorar con Prisma Upscaler (IA)",
        icon: "sparkles" as const,
        onSelect: () => {
          void invoke("launch_prisma_upscaler", { filePath: target.item.path }).catch(() => { });
        },
      },
      {
        id: "detach",
        label: "Abrir en otra instancia a la par",
        icon: "external-link" as const,
        onSelect: () => {
          void quickLookClient.openDetached(target.item.path).catch(() => { });
        },
      },
      {
        id: "rename",
        label: "Renombrar",
        icon: "edit" as const,
        onSelect: () =>
          mediaRename.requestRename({
            path: target.item.path,
            title: target.item.title,
            kind: "image",
          }),
      },
      {
        id: "convert",
        label: "Convertir formato",
        icon: "refresh" as const,
        onSelect: () => {
          openConverter(target.item.path);
        },
      },
      {
        id: "send-to-mobile",
        label: "Enviar a Super Galería (Móvil)",
        icon: "smartphone" as const,
        onSelect: () => {
          window.dispatchEvent(
            new CustomEvent("prisma-send-to-supergallery", {
              detail: { path: target.item.path, title: target.item.title },
            })
          );
        },
      },
      {
        id: "favorite",
        label: isFav ? "Quitar de favoritos" : "Añadir a favoritos",
        icon: "heart" as const,
        onSelect: () => favorites.toggleFavorite(target.item.path, "image"),
      },
      {
        id: "show",
        label: "Mostrar en carpeta",
        icon: "folder-open" as const,
        onSelect: () => {
          void invoke("show_in_file_manager", { path: target.item.path }).catch(() => { });
        },
      },
      {
        id: "delete",
        label: "Mover a la papelera",
        icon: "trash" as const,
        danger: true,
        onSelect: () => mediaDelete.requestDelete(target.item),
      },
    ];
  };

  // Keyboard navigation
  const handleKeyDown = useCallback(
    (event: KeyboardEvent | React.KeyboardEvent) => {
      if (mediaDelete.pendingDelete || mediaRename.pendingRename || isEditing) return;
      if (event.key.toLowerCase() === "v" && !event.ctrlKey && !event.metaKey && !event.altKey && !event.shiftKey) {
        const target = event.target;
        if (target instanceof HTMLElement && target.closest('input, textarea, select, [contenteditable="true"]')) return;
        if (isComparing) return;
        event.preventDefault();
        event.stopPropagation();
        openConverter(currentItem.path);
        return;
      }
      if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        if (showInfoDrawer) {
          setShowInfoDrawer(false);
        } else if (mediaDelete.menu) {
          mediaDelete.closeMenu();
        } else {
          closeViewer();
        }
      } else if (event.key.toLowerCase() === "q" && !event.ctrlKey && !event.metaKey && !event.altKey) {
        event.preventDefault();
        event.stopPropagation();
        closeViewer();
      } else if (
        (event.shiftKey && !event.ctrlKey && !event.altKey && !event.metaKey && event.key.toLowerCase() === "b") ||
        (event.key.toLowerCase() === "h" && !event.ctrlKey && !event.altKey && !event.metaKey)
      ) {
        event.preventDefault();
        try {
          const win = getCurrentWebviewWindow();
          void win.hide();
        } catch { }
        return;
      } else if (event.ctrlKey && event.key.toLowerCase() === "w") {
        event.preventDefault();
        try {
          const win = getCurrentWebviewWindow();
          void win.close();
        } catch { }
        return;
      } else if (event.key.toLowerCase() === "i" && !event.ctrlKey && !event.metaKey && !event.altKey) {
        event.preventDefault();
        setShowInfoDrawer((prev) => !prev);
      } else if (event.key.toLowerCase() === "e") {
        event.preventDefault();
        setIsEditing(true);
      } else if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "c") {
        event.preventDefault();
        event.stopPropagation();
        void handleCopyCurrentImage();
      } else if (event.key.toLowerCase() === "c" && !event.ctrlKey && !event.metaKey && !event.altKey) {
        event.preventDefault();
        setIsComparing(true);
      } else if (event.key === "F2") {
        event.preventDefault();
        mediaRename.requestRename({
          path: currentItem.path,
          title: currentItem.title,
          kind: "image",
        });
      } else if (event.key.toLowerCase() === "f") {
        event.preventDefault();
        event.stopPropagation();
        toggleFullscreen();
      } else if ((event.ctrlKey || event.metaKey) && (event.key === "+" || event.key === "=")) {
        event.preventDefault();
        event.stopPropagation();
        handleZoomIn();
      } else if ((event.ctrlKey || event.metaKey) && (event.key === "-" || event.key === "_")) {
        event.preventDefault();
        event.stopPropagation();
        handleZoomOut();
      } else if ((event.ctrlKey || event.metaKey) && event.key === "0") {
        event.preventDefault();
        event.stopPropagation();
        handleResetZoom();
      } else if (event.key.toLowerCase() === "r" && !event.ctrlKey && !event.metaKey && !event.altKey) {
        event.preventDefault();
        event.stopPropagation();
        handleResetZoom();
      } else if (event.key === "ArrowLeft") {
        event.preventDefault();
        event.stopPropagation();
        handlePreviousImage();
      } else if (event.key === "ArrowRight") {
        event.preventDefault();
        event.stopPropagation();
        handleNextImage();
      } else if (
        event.key === "Delete" ||
        event.key === "Del" ||
        event.key === "Supr" ||
        event.code === "Delete"
      ) {
        event.preventDefault();
        event.stopPropagation();
        mediaDelete.requestDelete({
          path: currentItem.path,
          title: currentItem.title,
          kind: "image",
        });
      } else if (event.key === " " && !isDragging) {
        event.preventDefault();
        event.stopPropagation();
        setIsSlideshowActive((prev) => !prev);
      } else if (event.key.toLowerCase() === "d" && !event.ctrlKey && !event.metaKey && !event.altKey) {
        event.preventDefault();
        event.stopPropagation();
        const nextFav = favorites.toggleFavorite(currentItem.path, "image");
        showFavToast(nextFav ? "❤️ Añadido a favoritos" : "🤍 Eliminado de favoritos");
      } else if (event.key.toLowerCase() === "m" && !event.ctrlKey && !event.metaKey && !event.altKey) {
        event.preventDefault();
        event.stopPropagation();
        toggleMoveMode();
      }
    },
    [
      isEditing,
      isComparing,
      mediaDelete,
      mediaRename,
      currentItem.path,
      currentItem.title,
      isDragging,
      activeList,
      currentIndex,
      showInfoDrawer,
      favorites,
      showFavToast,
      handleCopyCurrentImage,
      toggleMoveMode,
    ]
  );

  useEffect(() => {
    const onWindowKey = (e: KeyboardEvent) => handleKeyDown(e);
    window.addEventListener("keydown", onWindowKey, true);

    // Integración de Mando a Distancia LAN (Super Gallery)
    const onRemotePrev = () => handlePreviousImage();
    const onRemoteNext = () => handleNextImage();
    const onRemoteFullscreen = () => toggleFullscreen();
    const onRemoteEscape = () => closeViewer();
    const onRemoteSlideshow = () => setIsSlideshowActive((prev) => !prev);

    window.addEventListener("prisma-gallery-prev", onRemotePrev);
    window.addEventListener("prisma-gallery-next", onRemoteNext);
    window.addEventListener("prisma-gallery-fullscreen", onRemoteFullscreen);
    window.addEventListener("prisma-gallery-escape", onRemoteEscape);
    window.addEventListener("prisma-gallery-slideshow", onRemoteSlideshow);

    return () => {
      window.removeEventListener("keydown", onWindowKey, true);
      window.removeEventListener("prisma-gallery-prev", onRemotePrev);
      window.removeEventListener("prisma-gallery-next", onRemoteNext);
      window.removeEventListener("prisma-gallery-fullscreen", onRemoteFullscreen);
      window.removeEventListener("prisma-gallery-escape", onRemoteEscape);
      window.removeEventListener("prisma-gallery-slideshow", onRemoteSlideshow);
    };
  }, [handleKeyDown]);

  // Slideshow timer
  useEffect(() => {
    if (!isSlideshowActive || activeList.length <= 1) return;
    const interval = window.setInterval(() => {
      handleNextImage();
    }, 4000);
    return () => window.clearInterval(interval);
  }, [isSlideshowActive, currentIndex, activeList]);

  // Limpieza del temporizador de transición entre imágenes
  useEffect(() => {
    return () => {
      if (clearPrevTimerRef.current) window.clearTimeout(clearPrevTimerRef.current);
    };
  }, []);

  // Al maximizar/minimizar la ventana (con atajos), ocultar los controles de inmediato
  useEffect(() => {
    const onResize = () => {
      setShowControls(false);
      if (controlsTimeoutRef.current) window.clearTimeout(controlsTimeoutRef.current);
      controlsSuppressUntilRef.current = Math.max(
        controlsSuppressUntilRef.current,
        Date.now() + 1500,
      );
    };
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, []);

  return (
    <div
      id="image-cinema-container"
      ref={containerRef}
      tabIndex={-1}
      role="dialog"
      aria-label={currentItem.title}
      aria-modal="true"
      className={`image-viewer ${isFullscreen ? "is-fullscreen-mode" : ""} ${!showControls ? "controls-hidden" : ""}`}
      onContextMenu={handleContextMenu}
      onMouseLeave={handleMouseLeave}
    >
      <div
        className="image-viewer-top-bar"
        onClick={(event) => event.stopPropagation()}
        onMouseEnter={() => {
          isHoveringControlsRef.current = true;
          if (controlsTimeoutRef.current) window.clearTimeout(controlsTimeoutRef.current);
        }}
        onMouseLeave={() => {
          isHoveringControlsRef.current = false;
          resetControlsTimeout();
        }}
      >
        <div className="image-viewer-top-left">
          <button
            className="image-viewer-top-btn is-icon-only image-viewer-back-btn"
            onClick={closeViewer}
            title="Volver (Esc)"
          >
            <Icon name="arrow-left" />
          </button>
          {activeList.length > 1 ? (
            <span className="image-viewer-pill-badge">
              Foto {currentIndex >= 0 ? currentIndex + 1 : 1} de {activeList.length}
            </span>
          ) : null}
        </div>

        <div className="image-viewer-top-center">
          <h2
            className="image-viewer-title"
            draggable={false}
            onDragStart={(event) => event.preventDefault()}
            data-native-file-path={currentItem.path}
            data-native-file-preview=".image-viewer-media-layer.is-current img"
            onPointerDown={(e) => handleNativeDragPointerDown(e, currentItem.path, { previewElement: imgRef.current })}
            title={`${currentItem.title} · Arrastrar hacia apps externas (Affinity, Photoshop, Krita, DaVinci, Explorer)`}
          >
            {currentItem.title}
          </h2>
          <button
            type="button"
            className="image-viewer-drag-pill"
            draggable={false}
            onDragStart={(event) => event.preventDefault()}
            data-native-file-path={currentItem.path}
            data-native-file-preview=".image-viewer-media-layer.is-current img"
            onPointerDown={(e) => handleNativeDragPointerDown(e, currentItem.path, { previewElement: imgRef.current })}
            title="Mantén presionado y arrastra hacia Affinity, Photoshop, Krita, DaVinci, Explorer..."
          >
            <Icon name="image" />
            <span>Arrastrar archivo</span>
          </button>
        </div>

        <div className="image-viewer-top-right">
          <button
            aria-label={favorites.isFavorite(currentItem.path) ? "Quitar de favoritos (D)" : "Añadir a favoritos (D)"}
            className={`image-viewer-top-btn is-icon-only image-viewer-fav-btn ${favorites.isFavorite(currentItem.path) ? "is-favorite" : ""}`}
            onClick={() => {
              const nextFav = favorites.toggleFavorite(currentItem.path, "image");
              showFavToast(nextFav ? "❤️ Añadido a favoritos" : "🤍 Eliminado de favoritos");
            }}
            title={favorites.isFavorite(currentItem.path) ? "Quitar de favoritos (D)" : "Añadir a favoritos (D)"}
          >
            <Icon name="heart" />
          </button>
          <button
            aria-label="Copiar imagen al portapapeles (Ctrl+C)"
            className={`image-viewer-top-btn is-icon-only image-viewer-copy-btn ${isCopied ? "is-copied" : ""}`}
            onClick={() => void handleCopyCurrentImage()}
            title="Copiar imagen al portapapeles (Ctrl+C)"
          >
            <Icon name="copy" />
          </button>
          <button
            aria-label="Mover a la papelera (Supr)"
            className="image-viewer-top-btn is-icon-only image-viewer-delete-btn"
            onClick={() =>
              mediaDelete.requestDelete({
                path: currentItem.path,
                title: currentItem.title,
                kind: "image",
              })
            }
            title="Mover a la papelera (Supr)"
          >
            <Icon name="trash" />
          </button>
          <ViewerToolsMenu
            onCopyImage={() => void handleCopyCurrentImage()}
            onEdit={() => setIsEditing(true)}
            onCompare={() => setIsComparing(true)}
            onUpscale={() => {
              void invoke("launch_prisma_upscaler", { filePath: currentItem.path }).catch(() => { });
            }}
            onConvert={() => {
              openConverter(currentItem.path);
            }}
            onRename={() =>
              mediaRename.requestRename({
                path: currentItem.path,
                title: currentItem.title,
                kind: "image",
              })
            }
            onShowInfo={() => setShowInfoDrawer(true)}
            onDetach={() => {
              void quickLookClient.openDetached(cleanPath(currentItem.path)).catch((err) => {
                console.error("Error al abrir instancia:", err);
              });
            }}
            onShowInFolder={() => {
              invoke("show_in_file_manager", { path: cleanPath(currentItem.path) }).catch((err) => {
                console.error("Error al mostrar en explorador:", err);
              });
            }}
            onSendToMobile={() => {
              window.dispatchEvent(
                new CustomEvent("prisma-send-to-supergallery", {
                  detail: { path: currentItem.path, title: currentItem.title },
                })
              );
            }}
            isSlideshowActive={isSlideshowActive}
            onToggleSlideshow={() => setIsSlideshowActive(!isSlideshowActive)}
            isMoveMode={isMoveMode}
            onToggleMoveMode={toggleMoveMode}
            onOpenChange={(isOpen) => {
              isToolsMenuOpenRef.current = isOpen;
              if (isOpen) {
                setShowControls(true);
                if (controlsTimeoutRef.current) window.clearTimeout(controlsTimeoutRef.current);
              } else {
                resetControlsTimeout();
              }
            }}
          />
        </div>
      </div>

      {activeList.length > 1 ? (
        <>
          <button
            className="image-viewer-nav-btn is-prev"
            onClick={(e) => {
              e.stopPropagation();
              handlePreviousImage();
            }}
            title="Imagen anterior (←)"
          >
            <Icon name="chevron-left" />
          </button>
          <button
            className="image-viewer-nav-btn is-next"
            onClick={(e) => {
              e.stopPropagation();
              handleNextImage();
            }}
            title="Imagen siguiente (→)"
          >
            <Icon name="chevron-right" />
          </button>
        </>
      ) : null}

      <figure
        className="image-viewer-stage"
        onClick={(event) => {
          event.stopPropagation();
          if (isDragging || hasDraggedRef.current) {
            hasDraggedRef.current = false;
            return;
          }
          if (event.detail === 1) {
            if (showControls) {
              setShowControls(false);
              if (controlsTimeoutRef.current) window.clearTimeout(controlsTimeoutRef.current);
              controlsSuppressUntilRef.current = Date.now() + 450;
              if ("clientX" in event) {
                lastMousePosRef.current = { x: event.clientX, y: event.clientY };
              }
            } else {
              setShowControls(true);
              resetControlsTimeout();
            }
          }
        }}
        onDoubleClick={handleToggleZoom}
        onPointerDown={handlePointerDown}
        onWheel={handleWheel}
        style={{
          cursor: isMoveMode ? (isDragging ? "grabbing" : "grab") : "default",
        }}
      >
        <div className="image-viewer-media-container">
          {renderedImage.loading ? (
            <ImageLoadingState
              key={`${currentItem.path}-${imageRevision}`}
              itemKey={`${currentItem.path}-${imageRevision}`}
            />
          ) : null}
          {renderedImage.error ? (
            <div className="image-viewer-load-error" role="alert">
              <Icon name="image" />
              <p>No se pudo decodificar la imagen</p>
              <button type="button" className="image-viewer-top-btn" onClick={() => setImageRevision(Date.now())}>Reintentar</button>
            </div>
          ) : null}
          {previousLayer ? (
            <div
              className="image-viewer-media-layer is-leaving"
              key={previousLayer.item.path}
              style={{
                transform: `translate(${previousLayer.pan.x}px, ${previousLayer.pan.y}px) scale(${previousLayer.scale})`,
              }}
            >
              <img
                alt={previousLayer.item.title}
                className="image-viewer-media"
                crossOrigin="anonymous"
                draggable={false}
                src={renderedPreviousImage.src}
                onError={renderedPreviousImage.onError}
              />
            </div>
          ) : null}
          <div
            className={`image-viewer-media-layer is-current${isEntering ? " is-entering" : ""}`}
            style={{
              transform: `translate(${panOffset.x}px, ${panOffset.y}px) scale(${zoomScale})`,
              transition: isDragging
                ? "none"
                : suppressTransformTransitionRef.current
                  ? "none"
                  : "transform 0.16s ease-out",
            }}
          >
            <img
              alt={currentItem.title}
              className="image-viewer-media"
              crossOrigin="anonymous"
              draggable={false}
              ref={imgRef}
              src={renderedImage.src}
              style={{ opacity: renderedImage.loading || renderedImage.error ? 0 : undefined }}
              onError={() => { setIsEntering(true); renderedImage.onError(); }}
              onLoad={(e) => {
                renderedImage.onLoad();
                const img = e.currentTarget;
                const naturalW = img.naturalWidth || img.width;
                const naturalH = img.naturalHeight || img.height;
                if (!naturalW || !naturalH) return;

                const scaleX = window.innerWidth / naturalW;
                const scaleY = window.innerHeight / naturalH;
                const fitScale = Math.round(Math.min(scaleX, scaleY) * 10000) / 10000;
                initialFitScaleRef.current = fitScale;

                // Ajustar a pantalla al cargar sin animar la escala durante el fundido cruzado
                suppressTransformTransitionRef.current = true;
                setZoomScale(fitScale);
                setPanOffset({ x: 0, y: 0 });
                setIsEntering(true);
                requestAnimationFrame(() => {
                  suppressTransformTransitionRef.current = false;
                });
              }}
            />
          </div>
        </div>
      </figure>

      {/* Toast de escala al hacer zoom */}
      {zoomToast && (
        <div className="image-viewer-zoom-toast" key={zoomToast}>
          {zoomToast}
        </div>
      )}

      {/* Toast flotante de Notificaciones del Visor */}
      {viewerToastText ? (
        <div className="image-viewer-fav-toast" key={viewerToastText}>
          <span>{viewerToastText}</span>
        </div>
      ) : null}

      {/* Barra de control de Zoom y Escala Automática */}
      <div
        className="image-viewer-zoom-controls"
        onClick={(e) => {
          e.stopPropagation();
          resetControlsTimeout();
        }}
        onMouseEnter={() => {
          isHoveringControlsRef.current = true;
          if (controlsTimeoutRef.current) window.clearTimeout(controlsTimeoutRef.current);
        }}
        onMouseLeave={() => {
          isHoveringControlsRef.current = false;
          resetControlsTimeout();
        }}
      >
        <button
          className={`image-viewer-move-btn${isMoveMode ? " is-active" : ""}`}
          onClick={toggleMoveMode}
          title={isMoveMode ? "Desactivar modo mover (M)" : "Activar modo mover (M)"}
        >
          <Icon name="hand" />
        </button>
        <div className="image-viewer-zoom-divider" />
        <button onClick={handleZoomOut} title="Alejar (Ctrl - / Rueda abajo)">
          <Icon name="minus" />
        </button>
        <button className="image-viewer-zoom-level" onClick={handleResetZoom} title="Restablecer tamaño normal (R / Ctrl 0)">
          {Math.round(zoomScale * 100)}%
        </button>
        <button onClick={handleZoomIn} title="Acercar (Ctrl + / Rueda arriba)">
          <Icon name="plus" />
        </button>
        <button
          className={`image-viewer-autofit-btn${isAutoFitActive ? " is-active" : ""}`}
          onClick={handleAutoScale}
          title={isAutoFitActive ? "Desactivar ajuste automático" : "Ajustar a la pantalla automáticamente"}
        >
          <Icon name="fit-screen" />
        </button>
      </div>

      {mediaDelete.deleteError ? (
        <div className="image-viewer-delete-error" role="alert">
          No se pudo eliminar: {mediaDelete.deleteError}
        </div>
      ) : null}

      {mediaDelete.menu ? (
        <ContextMenu
          items={buildContextMenuItems()}
          onClose={mediaDelete.closeMenu}
          x={mediaDelete.menu.x}
          y={mediaDelete.menu.y}
        />
      ) : null}

      {mediaDelete.pendingDelete ? (
        <ConfirmDialog
          cancelLabel="Cancelar"
          confirmLabel="Mover a la papelera"
          danger
          message={
            <span>
              Se enviará <strong>{mediaDelete.pendingDelete.title}</strong> a la papelera de
              reciclaje del sistema.
            </span>
          }
          onCancel={mediaDelete.cancelDelete}
          onConfirm={mediaDelete.confirmDelete}
          title="Mover imagen a la papelera"
        />
      ) : null}

      {isEditing && (
        <ImageEditor
          item={currentItem}
          onClose={() => setIsEditing(false)}
          onSaveSuccess={handleSaveSuccess}
        />
      )}

      {isComparing && (
        <ImageComparisonModal
          initialItem={currentItem}
          itemsList={activeList}
          onClose={() => setIsComparing(false)}
        />
      )}

      {mediaRename.pendingRename && (
        <RenameMediaDialog
          currentPath={mediaRename.pendingRename.path}
          currentTitle={mediaRename.pendingRename.title}
          onConfirm={mediaRename.confirmRename}
          onCancel={mediaRename.cancelRename}
        />
      )}

      <ImageInfoDrawer
        isOpen={showInfoDrawer}
        onClose={() => setShowInfoDrawer(false)}
        item={currentItem}
        onShowInFolder={() => {
          invoke("show_in_file_manager", { path: cleanPath(currentItem.path) }).catch((err) => {
            console.error("Error al mostrar en explorador:", err);
          });
        }}
      />
    </div>
  );
}
