// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

/**
 * HiDPI canvas helper.
 *
 * Sizes a canvas's backing store to (cssW x cssH) * devicePixelRatio and scales
 * the 2D context so all drawing can use CSS-pixel coordinates while rendering
 * crisply on high-DPI / Windows-scaled displays.
 *
 * Call once at the top of each draw, then draw using `cssW`/`cssH` (NOT
 * `canvas.width`/`canvas.height`, which are now backing-store pixels).
 */
export function fitCanvasDPR(
  canvas: HTMLCanvasElement,
  ctx: CanvasRenderingContext2D,
  cssW: number,
  cssH: number,
): void {
  const dpr = window.devicePixelRatio || 1;
  const bw = Math.max(1, Math.round(cssW * dpr));
  const bh = Math.max(1, Math.round(cssH * dpr));
  if (canvas.width !== bw) canvas.width = bw;
  if (canvas.height !== bh) canvas.height = bh;
  // Setting canvas.width/height resets the context, so (re)apply every draw.
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
}
