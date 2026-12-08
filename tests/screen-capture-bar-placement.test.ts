import { describe, expect, test } from "bun:test";
import { annotationBarPlacement } from "../src/features/screen_capture/model/annotationBarPlacement";

const desktop = { x: 0, y: 0, width: 1920, height: 1080 };

describe("capture annotation bar placement", () => {
  test("upper selections put tools at the bottom; lower selections at the top", () => {
    expect(annotationBarPlacement({ x: 50, y: 10, width: 1300, height: 750 }, [], desktop))
      .toEqual({ left: 960, top: "auto", bottom: 24 });
    expect(annotationBarPlacement({ x: 50, y: 650, width: 1300, height: 300 }, [], desktop))
      .toEqual({ left: 960, top: 24, bottom: "auto" });
  });

  test("a full-screen selection keeps the tools at the top", () => {
    expect(annotationBarPlacement(desktop, [desktop], desktop).top).toBe(24);
  });

  test("uses the monitor with most overlap, including negative and vertical offsets", () => {
    const upper = { x: -1280, y: -900, width: 1280, height: 900 };
    const virtual = { x: -1280, y: -900, width: 3200, height: 1980 };
    expect(annotationBarPlacement({ x: -1200, y: -880, width: 1100, height: 400 }, [desktop, upper], virtual))
      .toEqual({ left: 640, top: "auto", bottom: 1104 });
  });
});
