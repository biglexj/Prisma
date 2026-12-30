export const SYSTEM_DROP_EVENT = "prisma:system-drop";
export const VAULT_SEND_EVENT = "prisma:vault-send";
export const VAULT_OPEN_EVENT = "prisma:vault-open";
export const VAULT_HIDE_EVENT = "prisma:vault-hide";
export const VAULT_CHANGED_EVENT = "prisma:vault-changed";
export const SLOT_COUNT = 5;

export interface VaultItem {
  id: string;
  name: string;
  path?: string | null;
  locationPath?: string | null;
  url?: string | null;
  kind: "image" | "video" | "file" | "text" | "link";
  text?: string | null;
  slot?: number | null;
  size: number;
  pinned: boolean;
  addedAt: number;
}

export type EcosystemDropAction = "luna-fetch" | "gallery-dl-gui" | "prisma-upscaler";
export type DropAction = "pin" | "temporary" | "phone" | EcosystemDropAction;

export interface OrbitDestination {
  action: DropAction;
  label: string;
  shortLabel: string;
  icon: "pin" | "clock" | "smartphone" | "download" | "layers" | "expand";
  angleDeg: number;
}

export const ORBIT_STAGE_HEIGHT = 224;

export const ORBIT_DESTINATIONS: OrbitDestination[] = [
  { action: "pin", label: "Fijar", shortLabel: "Fijar", icon: "pin", angleDeg: 162 },
  { action: "temporary", label: "Temporal", shortLabel: "Temporal", icon: "clock", angleDeg: 133.2 },
  { action: "phone", label: "Enviar al teléfono", shortLabel: "Teléfono", icon: "smartphone", angleDeg: 104.4 },
  { action: "luna-fetch", label: "Luna Fetch", shortLabel: "Luna", icon: "download", angleDeg: 75.6 },
  { action: "gallery-dl-gui", label: "Gallery-DL", shortLabel: "Gallery", icon: "layers", angleDeg: 46.8 },
  { action: "prisma-upscaler", label: "Prisma Upscaler", shortLabel: "Upscaler", icon: "expand", angleDeg: 18 },
];

export function isEcosystemDropAction(action: DropAction): action is EcosystemDropAction {
  return action === "luna-fetch" || action === "gallery-dl-gui" || action === "prisma-upscaler";
}

export function orbitNodePosition(angleDeg: number, width: number, height = ORBIT_STAGE_HEIGHT): { x: number; y: number } {
  const rad = (angleDeg * Math.PI) / 180;
  const cx = width / 2;
  const cy = 16;
  const rx = width * 0.405;
  const ry = height - 72;
  return {
    x: cx + rx * Math.cos(rad),
    y: cy + ry * Math.sin(rad),
  };
}

/** Selecciona el círculo orbital más cercano a la posición del cursor durante el arrastre. */
export function orbitalActionAt(x: number, y: number, width: number, scale = 1, height = ORBIT_STAGE_HEIGHT): DropAction {
  const lx = x / scale;
  const ly = y / scale;
  let best: DropAction = "temporary";
  let bestDistSq = Number.POSITIVE_INFINITY;
  for (const dest of ORBIT_DESTINATIONS) {
    const pos = orbitNodePosition(dest.angleDeg, width, height);
    const dx = lx - pos.x;
    const dy = ly - pos.y;
    const distSq = dx * dx + dy * dy;
    if (distSq < bestDistSq) {
      bestDistSq = distSq;
      best = dest.action;
    }
  }
  return best;
}
export interface VaultDrag { paths: string[]; text?: string | null; position: { x: number; y: number } }
export interface ImportedItem { items: VaultItem[]; path: string }
export interface ImportOptions { clipboard?: boolean; targetSlot?: number; imageDataUrls?: string[] }

/** Una tarjeta que vuelve a su propia barra no es una importación nueva. */
export function isVaultSelfDrop(paths: string[], items: VaultItem[]): boolean {
  const key = (path: string) => path.replace(/\//g, "\\").toLowerCase();
  const own = new Set(items.flatMap((item) => item.path ? [key(item.path)] : []));
  return paths.length > 0 && paths.every((path) => own.has(key(path)));
}

export function itemAtSlot(items: VaultItem[], slot: number): VaultItem | undefined {
  return items.find((item, index) => (item.slot ?? index) === slot);
}

/**
 * Coordenadas físicas del receptor OLE, relativas a la ventana actual.
 *
 * Con `bandOnly` solo cuenta la franja de destinos: durante el arrastre la
 * barra muestra únicamente los tres botones, así que el destino depende
 * siempre de la posición horizontal.
 */
export function actionAt(x: number, y: number, width: number, scale = 1, bandOnly = false): DropAction {
  if (!bandOnly && y / scale > 62) return "temporary";
  const fraction = x / scale / width;
  return fraction < 1 / 3 ? "pin" : fraction > 2 / 3 ? "phone" : "temporary";
}

export function textFromTransfer(data: DataTransfer): string {
  const html = data.getData("text/html");
  if (html) {
    const document = new DOMParser().parseFromString(html, "text/html");
    const image = document.querySelector("img")?.getAttribute("src");
    if (image && /^(https?:|data:image\/)/i.test(image)) return image;
  }
  return data.getData("text/uri-list").split(/\r?\n/).find((line) => line && !line.startsWith("#"))
    || data.getData("text/plain");
}
