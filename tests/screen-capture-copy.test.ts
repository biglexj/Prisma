import { afterEach, beforeEach, expect, mock, test } from "bun:test";
import { screenCaptureClient } from "../src/features/screen_capture/services/screenCaptureClient";

// El módulo `@tauri-apps/api/core` se sustituye a nivel de proceso en otros
// archivos de prueba, y ese reemplazo sobrevive entre archivos. Aquí se fija
// un `invoke` propio que delega en `window.__TAURI_INTERNALS__`, de modo que
// este archivo no dependa del orden de ejecución ni del mock de otro archivo.
mock.module("@tauri-apps/api/core", () => ({
  convertFileSrc: (path: string) => path,
  isTauri: () => true,
  invoke: async (cmd: string, args: unknown) =>
    (globalThis as any).window?.__TAURI_INTERNALS__?.invoke(cmd, args),
}));

const saved = new Map<string, PropertyDescriptor | undefined>();
let writes: string[];
let imports: { command: string; payload: { text: string; pinned: boolean; path: null } }[];
let failClipboard: boolean;
let failImport: boolean;

beforeEach(() => {
  writes = []; imports = []; failClipboard = false; failImport = false;
  const replacements = {
    navigator: { clipboard: { write: async () => {
      if (failClipboard) throw new Error("clipboard unavailable");
      writes.push("clipboard");
    } } },
    ClipboardItem: class { constructor(public data: unknown) {} },
    FileReader: class {
      result = "";
      onload?: () => void;
      async readAsDataURL(blob: Blob) {
        this.result = `data:${blob.type};base64,${Buffer.from(await blob.arrayBuffer()).toString("base64")}`;
        this.onload?.();
      }
    },
    window: { __TAURI_INTERNALS__: { invoke: async (command: string, payload: typeof imports[number]["payload"]) => {
      writes.push("synapse");
      if (failImport) throw new Error("vault unavailable");
      imports.push({ command, payload });
    } } },
  };
  for (const [key, value] of Object.entries(replacements)) {
    saved.set(key, Object.getOwnPropertyDescriptor(globalThis, key));
    Object.defineProperty(globalThis, key, { configurable: true, value });
  }
});

afterEach(() => {
  for (const [key, descriptor] of saved) {
    if (descriptor) Object.defineProperty(globalThis, key, descriptor);
    else Reflect.deleteProperty(globalThis, key);
  }
  saved.clear();
});

test("copiar cinco capturas también envía las cinco imágenes a la rotación de Synapse", async () => {
  for (let index = 0; index < 5; index++) {
    const bytes = new Uint8Array([137, 80, 78, 71, index]);
    await screenCaptureClient.copyToClipboard(new Blob([bytes], { type: "image/png" }));
    expect(imports[index]).toEqual({ command: "vault_import", payload: {
      path: null, pinned: false, text: `data:image/png;base64,${Buffer.from(bytes).toString("base64")}`,
    } });
  }
  expect(writes).toEqual(Array.from({ length: 5 }, () => ["clipboard", "synapse"]).flat());
});

test("un fallo del portapapeles no registra una captura como copiada", async () => {
  failClipboard = true;
  await expect(screenCaptureClient.copyToClipboard(new Blob())).rejects.toThrow("clipboard unavailable");
  expect(imports).toHaveLength(0);
});

test("si falla Synapse se informa que la captura sí quedó copiada", async () => {
  failImport = true;
  await expect(screenCaptureClient.copyToClipboard(new Blob())).rejects.toThrow("Captura copiada, pero no se pudo añadir a Synapse");
  expect(writes).toEqual(["clipboard", "synapse"]);
});

test("redondea coordenadas fraccionarias antes de invocar comandos de captura", async () => {
  const calls: { command: string; payload: unknown }[] = [];
  (globalThis as any).window.__TAURI_INTERNALS__.invoke = async (command: string, payload: unknown) => {
    calls.push({ command, payload });
    return null;
  };

  await screenCaptureClient.confirmCapture({
    x: 100.4,
    y: 200.6,
    width: 391.4285888671875,
    height: 265.71429443359375,
  });
  await screenCaptureClient.detectSubregion(42, 12.6, 34.2);
  await screenCaptureClient.startRecording({
    region: { x: 10.2, y: 20.8, width: 640.4, height: 360.6 },
  });

  expect(calls).toEqual([
    {
      command: "screen_capture_confirm",
      payload: { rect: { x: 100, y: 201, width: 391, height: 266 } },
    },
    {
      command: "screen_capture_detect_subregion",
      payload: { parentHwnd: 42, screenX: 13, screenY: 34 },
    },
    {
      command: "screen_recorder_start",
      payload: { options: { region: { x: 10, y: 21, width: 640, height: 361 } } },
    },
  ]);
});
