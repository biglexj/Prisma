type AudioShortcutEvent = Pick<
  KeyboardEvent,
  "key" | "code" | "shiftKey" | "ctrlKey" | "altKey" | "metaKey" | "repeat" | "isComposing"
>;

export const OUTPUT_LOCK_LOCAL_SHORTCUT = "Ctrl + Mayús + B";
export const OUTPUT_LOCK_GLOBAL_SHORTCUT = "Ctrl + Mayús + Alt + B";

function isKeyB(event: AudioShortcutEvent): boolean {
  return event.code === "KeyB" || event.key.toLowerCase() === "b";
}

export function isOutputLockLocalShortcut(event: AudioShortcutEvent): boolean {
  return (
    event.ctrlKey &&
    event.shiftKey &&
    !event.altKey &&
    !event.metaKey &&
    !event.repeat &&
    !event.isComposing &&
    isKeyB(event)
  );
}

export function isOutputLockGlobalChord(event: AudioShortcutEvent): boolean {
  return (
    event.ctrlKey &&
    event.shiftKey &&
    event.altKey &&
    !event.metaKey &&
    !event.repeat &&
    !event.isComposing &&
    isKeyB(event)
  );
}
