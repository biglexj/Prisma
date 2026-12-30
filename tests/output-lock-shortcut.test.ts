import { describe, expect, test } from "bun:test";
import {
  isOutputLockGlobalChord,
  isOutputLockLocalShortcut,
} from "../src/features/dsp/outputLockShortcut";

const localPress = {
  key: "B",
  code: "KeyB",
  ctrlKey: true,
  shiftKey: true,
  altKey: false,
  metaKey: false,
  repeat: false,
  isComposing: false,
};

const globalPress = {
  ...localPress,
  altKey: true,
};

describe("atajos de bloqueo de salida de audio", () => {
  test("Ctrl+Mayús+B acepta tecla B o KeyB en otra distribución", () => {
    expect(isOutputLockLocalShortcut(localPress)).toBe(true);
    expect(isOutputLockLocalShortcut({ ...localPress, key: "b" })).toBe(true);
    expect(isOutputLockLocalShortcut({ ...localPress, key: "и" })).toBe(true);
  });

  test("Ctrl+Mayús+B excluye Shift+B, B sola, Alt, Meta, repetición y composición", () => {
    for (const patch of [
      { ctrlKey: false },
      { shiftKey: false },
      { altKey: true },
      { metaKey: true },
      { repeat: true },
      { isComposing: true },
      { key: "T", code: "KeyT" },
    ]) {
      expect(isOutputLockLocalShortcut({ ...localPress, ...patch })).toBe(false);
    }
  });

  test("Ctrl+Mayús+Alt+B acepta pulsaciones válidas y excluye combinaciones incompletas", () => {
    expect(isOutputLockGlobalChord(globalPress)).toBe(true);
    expect(isOutputLockGlobalChord({ ...globalPress, key: "и" })).toBe(true);
    for (const patch of [
      { ctrlKey: false },
      { shiftKey: false },
      { altKey: false },
      { metaKey: true },
      { repeat: true },
      { isComposing: true },
      { key: "O", code: "KeyO" },
    ]) {
      expect(isOutputLockGlobalChord({ ...globalPress, ...patch })).toBe(false);
    }
  });
});
