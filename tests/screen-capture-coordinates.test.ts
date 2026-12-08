import { describe, expect, test } from "bun:test";
import {
  clientToPhysical,
  overlayScale,
  physicalPointToCss,
  physicalRectToCss,
  physicalRectToCssSpace,
} from "../src/features/screen_capture/model/overlayCoordinates";
import { annotationBarPlacement } from "../src/features/screen_capture/model/annotationBarPlacement";

describe("screen capture DPI coordinate conversion", () => {
  test("maps 175% DPI CSS pointer coordinates accurately to physical desktop pixels and back", () => {
    const session = {
      virtualX: 0,
      virtualY: 0,
      virtualWidth: 1920,
      virtualHeight: 1080,
    };
    const viewport = {
      width: 1920 / 1.75,
      height: 1080 / 1.75,
      devicePixelRatio: 1.75,
    };

    const start = clientToPhysical(300, 200, session, viewport);
    const end = clientToPhysical(300 + 391.4285888671875, 200 + 265.71429443359375, session, viewport);

    expect(start).toEqual({ x: 525, y: 350 });
    expect(end).toEqual({ x: 1210, y: 815 });

    const physRect = {
      x: start.x,
      y: start.y,
      width: end.x - start.x,
      height: end.y - start.y,
    };
    const cssBox = physicalRectToCss(physRect, session, viewport);
    expect(cssBox.left).toBeCloseTo(300, 4);
    expect(cssBox.top).toBeCloseTo(200, 4);
    expect(cssBox.width).toBeCloseTo(391.4286, 3);
    expect(cssBox.height).toBeCloseTo(265.7143, 3);
  });

  test("preserves negative multi-monitor virtual desktop origin at 150% DPI", () => {
    const session = {
      virtualX: -1920,
      virtualY: 0,
      virtualWidth: 3840,
      virtualHeight: 1080,
    };
    const viewport = {
      width: 2560,
      height: 720,
      devicePixelRatio: 1.5,
    };

    expect(clientToPhysical(0, 0, session, viewport)).toEqual({ x: -1920, y: 0 });
    expect(clientToPhysical(1280, 360, session, viewport)).toEqual({ x: 0, y: 540 });
    expect(physicalPointToCss(0, 540, session, viewport)).toEqual({ x: 1280, y: 360 });
  });

  test("keeps annotation bar centered in CSS pixels under 175% DPI scaling", () => {
    const session = {
      virtualX: 0,
      virtualY: 0,
      virtualWidth: 1920,
      virtualHeight: 1080,
    };
    const viewport = {
      width: 1920 / 1.75,
      height: 1080 / 1.75,
      devicePixelRatio: 1.75,
    };
    const scale = overlayScale(session, viewport);
    const placement = annotationBarPlacement(
      physicalRectToCssSpace({ x: 525, y: 120, width: 685, height: 300 }, scale),
      [physicalRectToCssSpace({ x: 0, y: 0, width: 1920, height: 1080 }, scale)],
      physicalRectToCssSpace({ x: 0, y: 0, width: 1920, height: 1080 }, scale),
    );
    expect(placement.left).toBeCloseTo((1920 / 1.75) / 2, 4);
    expect(placement.bottom).toBe(24);
  });
});
