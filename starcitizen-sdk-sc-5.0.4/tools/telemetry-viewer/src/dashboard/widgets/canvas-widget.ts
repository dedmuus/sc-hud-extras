// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

/**
 * Shared canvas widget boilerplate — wrapper div, canvas element, 2D context,
 * and ResizeObserver for responsive width tracking.
 */
export interface CanvasWidget {
  /** Outer wrapper element to insert into the DOM. */
  wrapper: HTMLElement;
  /** The canvas element. */
  canvas: HTMLCanvasElement;
  /** The 2D rendering context. */
  ctx: CanvasRenderingContext2D;
  /** Current pixel width (updated by ResizeObserver). */
  getWidth(): number;
  /** Disconnect the ResizeObserver. Call when the widget is destroyed. */
  destroy(): void;
}

export function createCanvasWidget(opts: {
  height: number;
  className?: string;
  defaultWidth?: number;
}): CanvasWidget {
  const wrapper = document.createElement("div");
  wrapper.className = opts.className ?? "instr-block";

  const canvas = document.createElement("canvas");
  canvas.width = opts.defaultWidth ?? 160;
  canvas.height = opts.height;
  canvas.style.width = "100%";
  canvas.style.height = opts.height + "px";
  canvas.className = "block";
  wrapper.appendChild(canvas);

  const ctx = canvas.getContext("2d")!;
  let currentWidth = canvas.width;

  const ro = new ResizeObserver((entries) => {
    const w = entries[0]?.contentRect.width;
    if (w && w > 0) {
      currentWidth = w | 0;
      if (canvas.width !== currentWidth) canvas.width = currentWidth;
    }
  });
  ro.observe(canvas);

  return {
    wrapper,
    canvas,
    ctx,
    getWidth() { return currentWidth; },
    destroy() { ro.disconnect(); },
  };
}
