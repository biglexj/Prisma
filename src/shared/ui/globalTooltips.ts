import { tooltipPosition, tooltipText } from "./tooltipModel";
import "./global-tooltips.css";

// One dispatcher per WebView, including controls mounted after startup.
const sourceAttribute = "data-prisma-tooltip";
const selector = `[title],[${sourceAttribute}],[data-tooltip]`;
const bubble = document.createElement("div");
bubble.id = "prisma-global-tooltip";
bubble.className = "prisma-global-tooltip";
bubble.setAttribute("role", "tooltip");
bubble.hidden = true;
document.body.append(bubble);
let anchor: HTMLElement | null = null;
let timer: ReturnType<typeof setTimeout> | undefined;
const listeners = new AbortController();
const eventOptions = { capture: true, signal: listeners.signal };

function neutralize(element: Element) {
  if (!(element instanceof HTMLElement) || !element.hasAttribute("title")) return;
  const title = element.getAttribute("title") ?? "";
  element.setAttribute(sourceAttribute, title);
  element.removeAttribute("title");
  // Icon controls previously relying on title retain an accessible name.
  const generatedLabel = element.getAttribute("data-prisma-tooltip-label");
  if (title && element.matches("button,a,input") && !element.innerText.trim()
    && (!element.hasAttribute("aria-label") || element.getAttribute("aria-label") === generatedLabel)
    && !element.hasAttribute("aria-labelledby")) {
    element.setAttribute("aria-label", title);
    element.setAttribute("data-prisma-tooltip-label", title);
  }
}

function scan(root: Element) {
  neutralize(root);
  root.querySelectorAll("[title]").forEach(neutralize);
}

function hide() {
  clearTimeout(timer);
  if (anchor) {
    const ids = (anchor.getAttribute("aria-describedby") ?? "").split(/\s+/).filter(id => id && id !== bubble.id);
    if (ids.length) anchor.setAttribute("aria-describedby", ids.join(" "));
    else anchor.removeAttribute("aria-describedby");
  }
  bubble.hidden = true;
  anchor = null;
}

function show() {
  if (!anchor?.isConnected) return hide();
  neutralize(anchor);
  const label = anchor.querySelector<HTMLElement>(".sidebar-copy");
  const duplicatedInSidebar = Boolean(
    anchor.closest(".music-sidebar") && label && label.getBoundingClientRect().width > 0,
  );
  const text = duplicatedInSidebar ? "" : tooltipText(
    anchor.getAttribute("data-tooltip") ?? anchor.getAttribute(sourceAttribute) ?? "",
    anchor.innerText,
    anchor.scrollWidth > anchor.clientWidth,
  );
  if (!text) return hide();
  bubble.textContent = text;
  bubble.hidden = false;
  const { left, top } = tooltipPosition(anchor.getBoundingClientRect(), bubble.getBoundingClientRect(),
    { width: window.innerWidth, height: window.innerHeight });
  bubble.style.left = `${left}px`;
  bubble.style.top = `${top}px`;
  const ids = new Set((anchor.getAttribute("aria-describedby") ?? "").split(/\s+/).filter(Boolean));
  ids.add(bubble.id);
  anchor.setAttribute("aria-describedby", [...ids].join(" "));
}

function enter(event: Event) {
  if (event instanceof PointerEvent && event.pointerType === "touch") return;
  const target = event.target instanceof Element ? event.target.closest(selector) : null;
  if (target === anchor) return;
  hide();
  if (!(target instanceof HTMLElement)) return;
  neutralize(target);
  anchor = target;
  timer = setTimeout(show, 400);
}

scan(document.body);
const observer = new MutationObserver(records => {
  let refresh = false;
  for (const record of records) {
    if (record.type === "attributes") {
      neutralize(record.target as Element);
      if (record.target === anchor) refresh = true;
    } else {
      record.addedNodes.forEach(node => { if (node instanceof Element) scan(node); });
    }
  }
  if (anchor && !anchor.isConnected) hide();
  else if (refresh && !bubble.hidden) show();
});
observer.observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ["title", "data-tooltip"] });
document.addEventListener("pointerover", enter, eventOptions);
document.addEventListener("focusin", enter, eventOptions);
document.addEventListener("pointerout", event => {
  if (anchor && (!(event.relatedTarget instanceof Node) || !anchor.contains(event.relatedTarget))) hide();
}, eventOptions);
document.addEventListener("focusout", hide, eventOptions);
document.addEventListener("pointerdown", hide, eventOptions);
document.addEventListener("keydown", event => { if (event.key === "Escape") hide(); }, eventOptions);
document.addEventListener("scroll", hide, eventOptions);
window.addEventListener("resize", hide, eventOptions);
window.addEventListener("blur", hide, eventOptions);

if (import.meta.hot) import.meta.hot.dispose(() => {
  observer.disconnect();
  listeners.abort();
  hide();
  bubble.remove();
});
