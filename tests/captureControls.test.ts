import { expect, test } from "bun:test";
import { annotationShortcut, CAPTURE_PALETTE, lastCaptureMode, rememberCaptureMode } from "../src/features/screen_capture/model/captureControls";

function key(key: string, code = `Key${key.toUpperCase()}`, extra = {}) {
  return { key, code, shiftKey: false, ctrlKey: false, altKey: false, metaKey: false, ...extra };
}

test("annotation shortcuts cover tools, palette and width presets", () => {
  for (const [letter, tool] of Object.entries({ b: "pen", r: "highlighter", t: "text", s: "rect", c: "ellipse", f: "arrow" })) {
    expect(annotationShortcut(key(letter))).toEqual({ tool });
  }
  CAPTURE_PALETTE.forEach(({ color }, index) => {
    expect(annotationShortcut(key(String(index + 1), `Digit${index + 1}`))).toEqual({ color });
    expect(annotationShortcut(key(String(index + 1), `Numpad${index + 1}`))).toEqual({ color });
  });
  [2, 4, 8].forEach((strokeWidth, index) => {
    expect(annotationShortcut(key("!", `Digit${index + 1}`, { shiftKey: true }))).toEqual({ strokeWidth });
  });
  expect(annotationShortcut(key("n"))).toEqual({ action: "retry" });
  expect(annotationShortcut(key("Delete", "Delete"))).toEqual({ action: "clear" });
});

test("tool shortcuts do not consume system chords or unknown presets", () => {
  for (const modifier of ["ctrlKey", "metaKey", "altKey"]) {
    for (const letter of ["b", "c", "s", "1"]) expect(annotationShortcut(key(letter, undefined, { [modifier]: true }))).toBeNull();
  }
  expect(annotationShortcut(key("8", "Digit8"))).toBeNull();
  expect(annotationShortcut(key("$", "Digit4", { shiftKey: true }))).toBeNull();
});

test("capture modes persist, while eyedropper and invalid values never become sticky", () => {
  const descriptor = Object.getOwnPropertyDescriptor(globalThis, "localStorage");
  const values = new Map<string, string>();
  Object.defineProperty(globalThis, "localStorage", { configurable: true, value: {
    getItem: (key: string) => values.get(key) ?? null,
    setItem: (key: string, value: string) => values.set(key, value),
  } });
  try {
    expect(lastCaptureMode()).toBe("window");
    for (const mode of ["rect", "fullscreen", "freeform", "window"] as const) {
      rememberCaptureMode(mode);
      expect(lastCaptureMode()).toBe(mode);
    }
    rememberCaptureMode("rect");
    rememberCaptureMode("eyedropper");
    expect(lastCaptureMode()).toBe("rect");
    values.set("prisma.screen-capture.last-mode", "eyedropper");
    expect(lastCaptureMode()).toBe("window");
    values.set("prisma.screen-capture.last-mode", "invalid");
    expect(lastCaptureMode("freeform")).toBe("freeform");
    Object.defineProperty(globalThis, "localStorage", { configurable: true, get: () => { throw new Error("blocked"); } });
    expect(lastCaptureMode()).toBe("window");
    expect(() => rememberCaptureMode("rect")).not.toThrow();
  } finally {
    if (descriptor) Object.defineProperty(globalThis, "localStorage", descriptor);
    else Reflect.deleteProperty(globalThis, "localStorage");
  }
});
