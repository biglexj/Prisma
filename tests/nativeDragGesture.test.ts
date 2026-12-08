import { expect, test } from "bun:test";
import { armNativeDragGesture } from "../src/shared/nativeDragGesture";

function fixture() {
  const view = new EventTarget();
  const timers: Array<() => void> = [];
  Object.assign(view, { setTimeout: (callback: () => void) => timers.push(callback) });
  const element = { ownerDocument: { defaultView: view }, isConnected: true } as unknown as Element;
  const origin = { button: 0, pointerType: "mouse", pointerId: 1, clientX: 10, clientY: 10 };
  const send = (type: string, properties: object = {}) => {
    const event = new Event(type, { cancelable: true });
    Object.assign(event, { pointerId: 1, buttons: 1, clientX: 10, clientY: 10 }, properties);
    view.dispatchEvent(event);
    return event;
  };
  return { element, origin, send, timers };
}

test("a click and small pointer movements do not start a drag or cancel navigation", () => {
  const f = fixture();
  let calls = 0;
  armNativeDragGesture(f.origin, f.element, async () => { calls++; });
  expect(f.send("pointermove", { clientX: 13 }).defaultPrevented).toBe(false);
  f.send("pointerup", { buttons: 0 });
  f.send("pointermove", { clientX: 100 });
  expect(f.send("click").defaultPrevented).toBe(false);
  expect(calls).toBe(0);
});

test("starts native drag without any HTML dragstart, once, while the button is held", async () => {
  const f = fixture();
  let calls = 0;
  let finish!: () => void;
  armNativeDragGesture(f.origin, f.element, () => {
    calls++;
    return new Promise<void>((resolve) => { finish = resolve; });
  });
  f.send("pointermove", { pointerId: 9, clientX: 30 });
  expect(calls).toBe(0);
  expect(f.send("pointermove", { clientX: 18 }).defaultPrevented).toBe(true);
  f.send("pointermove", { clientX: 40 });
  expect(calls).toBe(1);
  expect(f.send("click").defaultPrevented).toBe(true);
  expect(armNativeDragGesture(f.origin, f.element, async () => {})).toBe(false);
  finish();
  await Promise.resolve();
  f.timers.forEach((callback) => callback());
  expect(f.send("click").defaultPrevented).toBe(false);
});

test("release, cancel, blur and Escape cancel an armed gesture", () => {
  for (const [type, properties] of [
    ["pointerup", { buttons: 0 }], ["pointercancel", {}],
    ["blur", {}], ["keydown", { key: "Escape" }],
    ["pointermove", { clientX: 30, buttons: 0 }],
  ] as const) {
    const f = fixture();
    let calls = 0;
    armNativeDragGesture(f.origin, f.element, async () => { calls++; });
    f.send(type, properties);
    f.send("pointermove", { clientX: 100 });
    expect(calls).toBe(0);
  }
});

test("touch, right clicks and detached cards cannot initiate OLE", () => {
  const f = fixture();
  let calls = 0;
  const start = async () => { calls++; };
  expect(armNativeDragGesture({ ...f.origin, pointerType: "touch" }, f.element, start)).toBe(false);
  expect(armNativeDragGesture({ ...f.origin, button: 2 }, f.element, start)).toBe(false);
  armNativeDragGesture(f.origin, f.element, start);
  Object.assign(f.element, { isConnected: false });
  f.send("pointermove", { clientX: 100 });
  expect(calls).toBe(0);
});
