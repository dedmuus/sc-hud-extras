// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { colors, alpha, fontMono } from "../../theme";
import { fitCanvasDPR } from "./hidpi";

export function createHeadingIndicator(width?: number): {
  element: HTMLElement;
  update(heading: number, text: string): void;
} {
  const w = width ?? 160;
  const h = 56; // taller to fit readout inside canvas

  const container = document.createElement("div");
  container.className = "instr-compass";

  const canvas = document.createElement("canvas");
  canvas.width = w;
  canvas.height = h;
  canvas.style.width = "100%";
  canvas.style.height = h + "px";
  canvas.className = "block";
  container.appendChild(canvas);

  const ctx = canvas.getContext("2d")!;

  let currentWidth = w;
  const ro = new ResizeObserver((entries) => {
    const ew = entries[0]?.contentRect.width;
    if (ew && ew > 0) currentWidth = ew | 0;
  });
  ro.observe(canvas);

  const cardinals: Record<number, string> = {
    0: "N",
    90: "E",
    180: "S",
    270: "W",
  };

  // `text` is the catalog text for the heading readout.
  function update(heading: number, text: string): void {
    // Keep the heading finite and on [0, 360): a huge value makes the tick loop endless.
    heading = Number.isFinite(heading) ? ((heading % 360) + 360) % 360 : 0;

    // Size backing store for crisp HiDPI rendering
    const cw = Math.max(currentWidth, w);
    fitCanvasDPR(canvas, ctx, cw, h);

    ctx.clearRect(0, 0, cw, h);

    // Background
    ctx.fillStyle = colors.glass;
    ctx.fillRect(0, 0, cw, h);

    // Border
    ctx.strokeStyle = alpha(colors.accent, 0.15);
    ctx.lineWidth = 1;
    ctx.strokeRect(0.5, 0.5, cw - 1, h - 1);

    // Tape area — starts below the top label area
    const tapeY = 12;
    const tapeH = 24;
    const centerX = cw / 2;

    // Degrees visible
    const degreesVisible = cw / 2.5;
    const pxPerDeg = cw / degreesVisible;

    // Draw ticks across visible range
    const halfRange = degreesVisible / 2;
    const startDeg = heading - halfRange;
    const endDeg = heading + halfRange;

    const firstTick = Math.floor(startDeg / 10) * 10;

    const maxTicks = Math.ceil(degreesVisible / 10) + 3;
    for (let deg = firstTick, n = 0; deg <= endDeg + 10 && n < maxTicks; deg += 10, n++) {
      const offset = deg - heading;
      const xPos = centerX + offset * pxPerDeg;

      if (xPos < -20 || xPos > cw + 20) continue;

      let normDeg = ((deg % 360) + 360) % 360;

      const isCardinal = cardinals[normDeg] !== undefined;
      const isMajor = normDeg % 30 === 0;

      const tickTop = tapeY;
      const tickBot = tapeY + (isCardinal ? tapeH * 0.7 : isMajor ? tapeH * 0.5 : tapeH * 0.3);

      ctx.beginPath();
      ctx.moveTo(xPos, tickTop);
      ctx.lineTo(xPos, tickBot);
      ctx.strokeStyle = isCardinal
        ? alpha(colors.accent, 0.50)
        : isMajor
          ? alpha(colors.accent, 0.30)
          : alpha(colors.accent, 0.15);
      ctx.lineWidth = 1;
      ctx.stroke();

      // Labels
      if (isCardinal) {
        ctx.font = `bold 11px ${fontMono}`;
        ctx.fillStyle = colors.accent;
        ctx.textAlign = "center";
        ctx.textBaseline = "top";
        ctx.fillText(cardinals[normDeg], xPos, tickBot + 2);
      } else if (isMajor) {
        ctx.font = `9px ${fontMono}`;
        ctx.fillStyle = alpha(colors.textPrimary, 0.50);
        ctx.textAlign = "center";
        ctx.textBaseline = "top";
        ctx.fillText(normDeg.toString(), xPos, tickBot + 2);
      }
    }

    // Lubber line: inverted triangle at top center
    ctx.beginPath();
    ctx.moveTo(centerX, tapeY);
    ctx.lineTo(centerX - 5, 2);
    ctx.lineTo(centerX + 5, 2);
    ctx.closePath();
    ctx.fillStyle = colors.accent;
    ctx.fill();

    // Readout bar at bottom — "HDG" label left, value right
    const readoutY = tapeY + tapeH + 2;
    const readoutH = h - readoutY;

    // "HDG" label on the left
    ctx.font = `bold 9px ${fontMono}`;
    ctx.fillStyle = alpha(colors.textPrimary, 0.55);
    ctx.textAlign = "left";
    ctx.textBaseline = "middle";
    ctx.fillText("HDG", 6, readoutY + readoutH / 2);

    // Value centered — prominent. A backing box hides the tape labels that pass under it.
    ctx.font = `bold 16px ${fontMono}`;
    const boxW = ctx.measureText(text).width + 12;
    ctx.fillStyle = colors.glass;
    ctx.fillRect(centerX - boxW / 2, readoutY, boxW, readoutH);
    ctx.fillStyle = colors.accent;
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.fillText(text, centerX, readoutY + readoutH / 2);
  }

  return { element: container, update };
}
