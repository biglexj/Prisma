import { expect, test } from "bun:test";
import { drawAnnotation, drawArrow } from "../src/features/screen_capture/ui/utils/annotationDrawing";
import { annotationShapeRect } from "../src/features/screen_capture/ui/utils/annotationGeometry";

test("Shift keeps a square or circle anchored in all drag directions", () => {
  const start = { x: 100, y: 100 };
  for (const [end, expected] of [
    [{ x: 180, y: 130 }, { x: 100, y: 100, width: 80, height: 80 }],
    [{ x: 20, y: 130 }, { x: 20, y: 100, width: 80, height: 80 }],
    [{ x: 180, y: 70 }, { x: 100, y: 20, width: 80, height: 80 }],
    [{ x: 20, y: 70 }, { x: 20, y: 20, width: 80, height: 80 }],
    [{ x: 100, y: 40 }, { x: 100, y: 40, width: 60, height: 60 }],
  ] as const) {
    expect(annotationShapeRect(start, end, true)).toEqual(expected);
  }
});

test("releasing Shift restores the original free proportions", () => {
  const start = { x: 100, y: 100 }, end = { x: 180, y: 130 };
  expect(annotationShapeRect(start, end, false)).toEqual({ x: 100, y: 100, width: 80, height: 30 });
  expect(annotationShapeRect(start, end, true)).toEqual({ x: 100, y: 100, width: 80, height: 80 });
  expect(annotationShapeRect(start, end, false)).toEqual({ x: 100, y: 100, width: 80, height: 30 });
});

function context() {
  const calls: Array<{ name: string; args: number[] }> = [];
  const ctx = new Proxy({}, {
    get: (_, name) => (...args: number[]) => calls.push({ name: String(name), args }),
    set: () => true,
  }) as CanvasRenderingContext2D;
  return { ctx, calls };
}

test("arrow shaft ends at the head base in every direction and for short arrows", () => {
  for (const [x, y] of [[100, 0], [-100, 0], [0, 100], [0, -100], [3, 4], [80, 50]]) {
    const { ctx, calls } = context();
    drawArrow(ctx, 0, 0, x, y, 28);
    const lines = calls.filter(c => c.name === "lineTo");
    const base = lines[0].args;
    expect(Math.hypot(...base)).toBeLessThan(Math.hypot(x, y));
    expect(base[0]).toBeCloseTo((lines[1].args[0] + lines[2].args[0]) / 2);
    expect(base[1]).toBeCloseTo((lines[1].args[1] + lines[2].args[1]) / 2);
    expect(calls.some(c => c.name === "fill")).toBe(true);
  }
});

test("a zero length arrow does not create a stray head", () => {
  const { ctx, calls } = context();
  drawArrow(ctx, 10, 10, 10, 10, 28);
  expect(calls).toHaveLength(0);
});

test("ellipse follows its selected bounding box, including a circle", () => {
  for (const height of [60, 100]) {
    const { ctx, calls } = context();
    drawAnnotation(ctx, { id: "circle", tool: "ellipse", color: "#00C9B9", strokeWidth: 4,
      rect: { x: 20, y: 30, width: 100, height } });
    expect(calls.find(c => c.name === "ellipse")?.args).toEqual([70, 30 + height / 2, 50, height / 2, 0, 0, Math.PI * 2]);
    expect(calls.some(c => c.name === "stroke")).toBe(true);
  }
});
