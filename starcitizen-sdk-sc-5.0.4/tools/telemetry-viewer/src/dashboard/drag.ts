// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

export interface DragHandle {
  setEditMode(active: boolean): void;
}

/**
 * Pointer-based drag-and-drop for dashboard modules in a single auto-flow
 * (CSS multi-column) container. Uses mousedown/mousemove/mouseup (the HTML5
 * drag API is unreliable in Tauri's WebView2). Drag starts from `.panel-header`
 * and is gated behind edit mode. Because the container is multi-column, the
 * drop target is found by nearest module center (2D), not by vertical position.
 */
export function enableDrag(
  container: HTMLElement,
  onReorder: (order: string[]) => void,
): DragHandle {
  let draggedEl: HTMLElement | null = null;
  let indicator: HTMLElement | null = null;
  let editing = false;
  let startX = 0;
  let startY = 0;
  let dragging = false;
  const DRAG_THRESHOLD = 5; // px before drag starts

  function getModules(): HTMLElement[] {
    return Array.from(container.querySelectorAll<HTMLElement>("[data-module-id]"));
  }

  function extractOrder(): string[] {
    return getModules().map((el) => el.dataset.moduleId!);
  }

  function createIndicator(): HTMLElement {
    const el = document.createElement("div");
    el.className = "drag-indicator";
    return el;
  }

  function removeIndicator(): void {
    if (indicator) {
      indicator.remove();
      indicator = null;
    }
  }

  /**
   * Find the insertion point nearest the pointer. Returns the element to insert
   * before, or null to append. Nearest module by squared distance to its
   * center; insert before it when the pointer is above its vertical center,
   * else after.
   */
  function getDropTarget(x: number, y: number): { before: HTMLElement | null } {
    let best: HTMLElement | null = null;
    let bestDist = Infinity;
    let insertBefore = true;
    for (const mod of getModules()) {
      if (mod === draggedEl) continue;
      const r = mod.getBoundingClientRect();
      const cx = r.left + r.width / 2;
      const cy = r.top + r.height / 2;
      const d = (x - cx) * (x - cx) + (y - cy) * (y - cy);
      if (d < bestDist) {
        bestDist = d;
        best = mod;
        insertBefore = y < cy;
      }
    }
    if (!best) return { before: null };
    return { before: insertBefore ? best : (best.nextElementSibling as HTMLElement | null) };
  }

  function onPointerMove(e: MouseEvent): void {
    if (!draggedEl) return;

    if (!dragging) {
      if (Math.hypot(e.clientX - startX, e.clientY - startY) < DRAG_THRESHOLD) return;
      dragging = true;
      draggedEl.classList.add("module--dragging");
    }

    removeIndicator();
    const { before } = getDropTarget(e.clientX, e.clientY);
    indicator = createIndicator();
    if (before) {
      container.insertBefore(indicator, before);
    } else {
      container.appendChild(indicator);
    }
  }

  function onPointerUp(e: MouseEvent): void {
    document.removeEventListener("mousemove", onPointerMove);
    document.removeEventListener("mouseup", onPointerUp);

    if (!draggedEl) return;

    if (dragging) {
      const { before } = getDropTarget(e.clientX, e.clientY);
      removeIndicator();
      if (before) {
        container.insertBefore(draggedEl, before);
      } else {
        container.appendChild(draggedEl);
      }
      onReorder(extractOrder());
    }

    draggedEl.classList.remove("module--dragging");
    draggedEl = null;
    dragging = false;
  }

  function initHeader(header: HTMLElement): void {
    if (header.dataset.dragInit) return;
    header.dataset.dragInit = "1";

    header.addEventListener("mousedown", (e: MouseEvent) => {
      if (!editing) return;
      if ((e.target as HTMLElement).closest("button")) return;

      e.preventDefault();
      const section = header.closest<HTMLElement>("[data-module-id]");
      if (!section) return;

      draggedEl = section;
      startX = e.clientX;
      startY = e.clientY;
      dragging = false;

      document.addEventListener("mousemove", onPointerMove);
      document.addEventListener("mouseup", onPointerUp);
    });
  }

  function initAll(): void {
    for (const mod of getModules()) {
      const header = mod.querySelector<HTMLElement>(".panel-header");
      if (header) initHeader(header);
    }
  }

  initAll();

  // Observe the container for dynamically added modules.
  const observer = new MutationObserver((mutations) => {
    for (const mutation of mutations) {
      for (const node of mutation.addedNodes) {
        if (node instanceof HTMLElement && node.dataset.moduleId) {
          const header = node.querySelector<HTMLElement>(".panel-header");
          if (header) initHeader(header);
        }
      }
    }
  });
  observer.observe(container, { childList: true });

  function setEditMode(active: boolean): void {
    // The visible edit cue is per-panel (`.panel--editing`), applied by the
    // panel modules themselves; drag only needs to know whether it's armed.
    editing = active;
  }

  return { setEditMode };
}
