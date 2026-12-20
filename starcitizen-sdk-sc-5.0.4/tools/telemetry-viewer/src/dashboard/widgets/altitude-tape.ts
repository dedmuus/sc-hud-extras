// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { colors, alpha, fontMono } from "../../theme";
import { fitCanvasDPR } from "./hidpi";

const CANVAS_H = 160;

/** Catalog text without units (fieldBare) for the altitude box and the readout bar. */
export interface AltitudeTapeText {
  alt: string;
  radarAlt: string;
  vsi: string;
}

export function createAltitudeTape(): {
  element: HTMLElement;
  update(alt: number | null, vsi: number, text: AltitudeTapeText): void;
} {
  const container = document.createElement("div");
  container.className = "instr-block";

  const canvas = document.createElement("canvas");
  canvas.width = 100;
  canvas.height = CANVAS_H;
  canvas.style.width = "100%";
  canvas.style.height = CANVAS_H + "px";
  canvas.className = "block";
  container.appendChild(canvas);

  const ctx = canvas.getContext("2d")!;

  const visibleRange = 500;

  // A null altitude means the vehicle is in space. Negative values are valid: below sea level.
  // The numbers place the tape and the VSI arrow. The text comes from the field catalog.
  function update(rawAlt: number | null, vsi: number, text: AltitudeTapeText): void {
    const inSpace = rawAlt === null || !isFinite(rawAlt);
    const alt = inSpace ? 0 : rawAlt;

    // Responsive: match canvas pixel width to actual element width
    const rect = canvas.getBoundingClientRect();
    const w = Math.max(rect.width, 60) | 0;
    const h = CANVAS_H;
    fitCanvasDPR(canvas, ctx, w, h);

    ctx.clearRect(0, 0, w, h);

    // Background
    ctx.fillStyle = colors.glass;
    ctx.fillRect(0, 0, w, h);

    // Border
    ctx.strokeStyle = alpha(colors.accent, 0.15);
    ctx.lineWidth = 1;
    ctx.strokeRect(0.5, 0.5, w - 1, h - 1);

    // "ALT" label top-left corner
    ctx.font = `bold 9px ${fontMono}`;
    ctx.fillStyle = alpha(colors.textPrimary, 0.55);
    ctx.textAlign = "left";
    ctx.textBaseline = "top";
    ctx.fillText("ALT", 4, 3);

    // Tape content area — leave room for readout bar at bottom
    const readoutH = 32;
    const tapeH = h - readoutH;
    const tapeLeft = 4;
    const tapeRight = w - 20;
    const tapeWidth = tapeRight - tapeLeft;

    const pxPerUnit = tapeH / (visibleRange * 2);

    const topAlt = alt + visibleRange;
    const botAlt = alt - visibleRange;
    const firstTick = Math.floor(botAlt / 100) * 100;

    ctx.save();
    ctx.beginPath();
    ctx.rect(0, 0, w, tapeH);
    ctx.clip();

    const maxTicks = 20;
    let tickCount = 0;
    if (!inSpace) for (let a = firstTick; a <= topAlt + 100 && tickCount < maxTicks; a += 100, tickCount++) {
      const yPos = tapeH / 2 - (a - alt) * pxPerUnit;
      if (yPos < -10 || yPos > tapeH + 10) continue;

      const isMajor = a % 500 === 0;
      const tickLen = isMajor ? 8 : 4;

      ctx.beginPath();
      ctx.moveTo(tapeLeft, yPos);
      ctx.lineTo(tapeLeft + tickLen, yPos);
      ctx.strokeStyle = isMajor
        ? alpha(colors.accent, 0.40)
        : alpha(colors.accent, 0.18);
      ctx.lineWidth = 1;
      ctx.stroke();

      if (isMajor) {
        ctx.font = `10px ${fontMono}`;
        ctx.fillStyle = alpha(colors.textPrimary, 0.60);
        ctx.textAlign = "right";
        ctx.textBaseline = "middle";
        ctx.fillText(a.toFixed(0), tapeRight - 2, yPos);
      }
    }

    ctx.restore();

    // Center reference box — current altitude (prominent)
    const boxH = 28;
    const boxY = tapeH / 2 - boxH / 2;
    ctx.fillStyle = alpha(colors.accent, 0.08);
    ctx.fillRect(tapeLeft, boxY, tapeWidth, boxH);
    ctx.strokeStyle = alpha(colors.accent, 0.30);
    ctx.lineWidth = 1;
    ctx.strokeRect(tapeLeft, boxY, tapeWidth, boxH);

    // Current altitude text — large and bold
    ctx.font = `bold 18px ${fontMono}`;
    ctx.fillStyle = colors.accent;
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.fillText(text.alt, tapeLeft + tapeWidth / 2, tapeH / 2);

    // VSI arrow on right edge
    if (isFinite(vsi) && Math.abs(vsi) > 0.5) {
      const arrowX = w - 10;
      const maxArrowH = tapeH / 3;
      const clampedVsi = Math.min(Math.max(vsi, -200), 200);
      const arrowH = (Math.abs(clampedVsi) / 200) * maxArrowH;
      const pointing = vsi > 0 ? -1 : 1;

      ctx.beginPath();
      const arrowBase = tapeH / 2;
      const arrowTip = arrowBase + pointing * arrowH;

      ctx.moveTo(arrowX, arrowTip);
      ctx.lineTo(arrowX - 4, arrowBase);
      ctx.lineTo(arrowX + 4, arrowBase);
      ctx.closePath();

      ctx.fillStyle = vsi > 0 ? colors.nominal : colors.warning;
      ctx.globalAlpha = 0.7;
      ctx.fill();
      ctx.globalAlpha = 1;
    }

    // ── Readout bar at bottom — ALT | R-ALT | VSI ──
    const readoutY = tapeH;

    // Subtle separator line
    ctx.beginPath();
    ctx.moveTo(1, readoutY);
    ctx.lineTo(w - 1, readoutY);
    ctx.strokeStyle = alpha(colors.accent, 0.12);
    ctx.lineWidth = 1;
    ctx.stroke();

    const colW = w / 2;

    const readings = [
      { label: "R-ALT M", value: text.radarAlt },
      { label: "VSI M/S", value: text.vsi },
    ];

    for (let i = 0; i < readings.length; i++) {
      const r = readings[i];
      const cx = colW * i + colW / 2;

      // Label
      ctx.font = `bold 10px ${fontMono}`;
      ctx.fillStyle = alpha(colors.textPrimary, 0.55);
      ctx.textAlign = "center";
      ctx.textBaseline = "top";
      ctx.fillText(r.label, cx, readoutY + 2);

      // Value — larger with two columns of space
      ctx.font = `bold 14px ${fontMono}`;
      ctx.fillStyle = alpha(colors.textPrimary, 0.75);
      ctx.textAlign = "center";
      ctx.textBaseline = "bottom";
      ctx.fillText(r.value, cx, readoutY + readoutH - 2);
    }
  }

  return { element: container, update };
}
