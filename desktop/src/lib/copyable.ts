import type { Directive } from "vue";
import { copyText } from "@/lib/clipboard";

const COPYABLE_CLASS = "select-text";
const SELECTING_CLASS = "cursor-text";
const COPYABLE_SELECTOR = "[data-copyable]";
const DRAG_THRESHOLD = 4;
/** How long a single click waits to see whether a second one follows. */
const DOUBLE_CLICK_DELAY = 240;
/** The browser emits a click right after a selection drag; ignore it. */
const DRAG_CLICK_GUARD = 300;

type Cleanup = () => void;

type PendingClick = {
  el: HTMLElement;
  source: MouseEvent;
  timer: number;
};

const cleanups = new WeakMap<HTMLElement, Cleanup>();

let pendingClick: PendingClick | null = null;
let suppressClickUntil = 0;
let replayingClick = false;
let listenersInstalled = false;

function textOf(el: HTMLElement): string {
  return (el.innerText || el.textContent || "").replace(/\s+/g, " ").trim();
}

function selectContents(el: HTMLElement): void {
  const selection = window.getSelection();
  if (!selection) return;
  const range = document.createRange();
  range.selectNodeContents(el);
  selection.removeAllRanges();
  selection.addRange(range);
}

function copyElement(el: HTMLElement): void {
  const text = textOf(el);
  selectContents(el);
  void copyText(text).finally(() => {
    if (el.isConnected) selectContents(el);
  });
}

function swallow(event: Event): void {
  event.preventDefault();
  event.stopImmediatePropagation();
}

function findCopyable(event: Event): HTMLElement | null {
  const target = event.target;
  if (!(target instanceof Element)) return null;
  return target.closest<HTMLElement>(COPYABLE_SELECTOR);
}

function cancelPendingClick(): void {
  if (!pendingClick) return;
  window.clearTimeout(pendingClick.timer);
  pendingClick = null;
}

/**
 * Re-dispatch a held single click once we know it is not part of a double
 * click, so opening an album, an artist menu, etc. keeps working.
 */
function replayClick(): void {
  const pending = pendingClick;
  pendingClick = null;
  if (!pending || !pending.el.isConnected) return;

  const { el, source } = pending;
  replayingClick = true;
  try {
    el.dispatchEvent(
      new MouseEvent("click", {
        bubbles: true,
        cancelable: true,
        composed: true,
        detail: 1,
        button: source.button,
        buttons: source.buttons,
        clientX: source.clientX,
        clientY: source.clientY,
        screenX: source.screenX,
        screenY: source.screenY,
        ctrlKey: source.ctrlKey,
        shiftKey: source.shiftKey,
        altKey: source.altKey,
        metaKey: source.metaKey,
      }),
    );
  } finally {
    replayingClick = false;
  }
}

/**
 * Swallow every click on a copyable label and decide what it meant:
 * a double click copies the value, a single click is replayed untouched.
 */
function onDocumentClick(event: MouseEvent): void {
  if (replayingClick) return;

  const el = findCopyable(event);

  if (!el) return;

  if (performance.now() < suppressClickUntil) {
    // This click belongs to the end of a drag: the text was already copied.
    suppressClickUntil = 0;
    cancelPendingClick();
    swallow(event);
    return;
  }

  cancelPendingClick();
  swallow(event);

  if (event.detail >= 2) {
    if (event.detail === 2) copyElement(el);
    return;
  }

  pendingClick = {
    el,
    source: event,
    timer: window.setTimeout(replayClick, DOUBLE_CLICK_DELAY),
  };
}

function onDocumentDoubleClick(event: MouseEvent): void {
  // Click handling already copied the value; only suppress native word select.
  if (findCopyable(event)) swallow(event);
}

function installClickListeners(): void {
  if (listenersInstalled) return;
  listenersInstalled = true;
  document.addEventListener("click", onDocumentClick, true);
  document.addEventListener("dblclick", onDocumentDoubleClick, true);
}

function mount(el: HTMLElement): Cleanup {
  let startX = 0;
  let startY = 0;
  let active = false;
  let dragging = false;

  function stopTracking(): void {
    window.removeEventListener("pointermove", onPointerMove, true);
    window.removeEventListener("pointerup", onPointerUp, true);
    window.removeEventListener("pointercancel", onPointerCancel, true);
  }

  function onPointerMove(event: PointerEvent): void {
    if (!active || dragging) return;
    const moved = Math.hypot(event.clientX - startX, event.clientY - startY);
    if (moved < DRAG_THRESHOLD) return;
    dragging = true;
    el.classList.add(SELECTING_CLASS);
  }

  function onPointerUp(): void {
    if (!active) return;
    active = false;
    stopTracking();
    if (!dragging) return;

    dragging = false;
    el.classList.remove(SELECTING_CLASS);
    suppressClickUntil = performance.now() + DRAG_CLICK_GUARD;
    cancelPendingClick();
    copyElement(el);
  }

  function onPointerCancel(): void {
    if (!active) return;
    active = false;
    dragging = false;
    el.classList.remove(SELECTING_CLASS);
    stopTracking();
  }

  function onPointerDown(event: PointerEvent): void {
    if (event.button !== 0) return;
    // Touch selection is a long-press, not a drag — leave scrolling alone.
    if (event.pointerType && event.pointerType !== "mouse") return;

    active = true;
    dragging = false;
    startX = event.clientX;
    startY = event.clientY;
    window.addEventListener("pointermove", onPointerMove, true);
    window.addEventListener("pointerup", onPointerUp, true);
    window.addEventListener("pointercancel", onPointerCancel, true);
  }

  el.dataset.copyable = "";
  el.classList.add(COPYABLE_CLASS);
  el.addEventListener("pointerdown", onPointerDown);
  installClickListeners();

  return () => {
    stopTracking();
    if (pendingClick?.el === el) cancelPendingClick();
    delete el.dataset.copyable;
    el.classList.remove(COPYABLE_CLASS, SELECTING_CLASS);
    el.removeEventListener("pointerdown", onPointerDown);
  };
}

/**
 * Drag the label (or double-click it) to select the whole value and copy it.
 * A single click is untouched: links, menus and navigation keep working.
 */
export const vCopyable: Directive<HTMLElement> = {
  mounted(el) {
    if (cleanups.has(el)) return;
    cleanups.set(el, mount(el));
  },
  unmounted(el) {
    cleanups.get(el)?.();
    cleanups.delete(el);
  },
};
