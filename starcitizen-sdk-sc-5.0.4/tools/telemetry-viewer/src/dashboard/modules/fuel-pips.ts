// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { createPanel, type PanelHandle, type PanelCallbacks } from "../panel";
import { colors, alpha, fontMono } from "../../theme";
import type { TelemetryFrame } from "../../types";
import type { FrameSource } from "../../stores/frame-source";
import { fitCanvasDPR } from "../widgets/hidpi";
import { fieldText } from "../../fields";

/**
 * Fuel variant — Pip grid.
 * Fuel shown as a matrix of small square cells that light up.
 * Filled cells glow in zone color, empty ones are dark.
 * Sci-fi / dot-matrix holographic display feel.
 */

const CANVAS_H = 160;
const COLS = 20;
const ROWS = 4;
const TOTAL_PIPS = COLS * ROWS;
const PIP_GAP = 2;

function zoneColor(fill: number): string {
  if (fill > 0.5) return colors.nominal;
  if (fill > 0.2) return colors.caution;
  return colors.warning;
}

interface PipGrid {
  canvas: HTMLCanvasElement;
  ctx: CanvasRenderingContext2D;
  /** `value` (0..1) lights the pips. `text` is the catalog text shown top right. */
  update(value: number, text: string): void;
}

function createPipGrid(label: string, canvasH: number): PipGrid {
  const canvas = document.createElement("canvas");
  canvas.width = 200;
  canvas.height = canvasH;
  canvas.style.width = "100%";
  canvas.style.height = canvasH + "px";
  canvas.className = "block";
  const ctx = canvas.getContext("2d")!;

  function update(value: number, text: string): void {
    const rect = canvas.getBoundingClientRect();
    const cw = Math.max(rect.width, 80) | 0;
    const ch = canvasH;
    fitCanvasDPR(canvas, ctx, cw, ch);

    const clamped = Math.min(Math.max(value, 0), 1);
    const color = zoneColor(clamped);
    const isLow = clamped <= 0.2;
    const litPips = Math.round(clamped * TOTAL_PIPS);

    ctx.clearRect(0, 0, cw, ch);
    ctx.fillStyle = colors.glass;
    ctx.fillRect(0, 0, cw, ch);
    ctx.strokeStyle = alpha(colors.accent, 0.15);
    ctx.lineWidth = 1;
    ctx.strokeRect(0.5, 0.5, cw - 1, ch - 1);

    // Label top-left
    ctx.font = `bold 9px ${fontMono}`;
    ctx.fillStyle = alpha(colors.textPrimary, 0.55);
    ctx.textAlign = "left";
    ctx.textBaseline = "top";
    ctx.fillText(label, 6, 5);

    // Percentage top-right
    ctx.font = `bold 18px ${fontMono}`;
    ctx.fillStyle = isLow ? colors.warning : colors.accent;
    ctx.textAlign = "right";
    ctx.textBaseline = "top";
    ctx.fillText(text, cw - 8, 3);

    // Pip grid area
    const gridTop = 22;
    const gridLeft = 6;
    const gridRight = cw - 6;
    const gridBottom = ch - 6;
    const gridW = gridRight - gridLeft;
    const gridH = gridBottom - gridTop;

    const pipW = (gridW - (COLS - 1) * PIP_GAP) / COLS;
    const pipH = (gridH - (ROWS - 1) * PIP_GAP) / ROWS;

    // Pips fill left-to-right, bottom-to-top (like a tank filling up)
    for (let row = 0; row < ROWS; row++) {
      for (let col = 0; col < COLS; col++) {
        const pipIndex = (ROWS - 1 - row) * COLS + col;
        const x = gridLeft + col * (pipW + PIP_GAP);
        const y = gridTop + row * (pipH + PIP_GAP);

        if (pipIndex < litPips) {
          // Lit pip
          ctx.fillStyle = color;
          ctx.globalAlpha = 0.8;
          ctx.fillRect(x, y, pipW, pipH);

          // Subtle glow
          ctx.globalAlpha = 0.15;
          ctx.shadowColor = color;
          ctx.shadowBlur = 3;
          ctx.fillRect(x, y, pipW, pipH);
          ctx.shadowBlur = 0;
          ctx.globalAlpha = 1;
        } else {
          // Unlit pip
          ctx.fillStyle = alpha(colors.accent, 0.04);
          ctx.fillRect(x, y, pipW, pipH);
        }
      }
    }
  }

  return { canvas, ctx, update };
}

export function createFuelPipsModule(frameSource: FrameSource, callbacks?: PanelCallbacks): PanelHandle {
  const h2Grid = createPipGrid("H2 FUEL", CANVAS_H / 2);
  const qGrid = createPipGrid("Q FUEL", CANVAS_H / 2);

  const panel = createPanel(
    { id: "vehicle-fuel", title: "Vehicle Fuel", size: "sm", disabledOverlay: "NO FLIGHT DATA" },
    (_container: HTMLElement, frame: TelemetryFrame) => {
      const v = frame.vehicle;

      if (v.state.flight) {
        panel.setDisabled(false);
        const instr = v.state.flight.instruments;
        h2Grid.update(instr.hydrogen_fuel, fieldText(frame, "h2_fuel"));
        // The game omits quantum fuel when the vehicle has no quantum fuel capacity.
        if (instr.quantum_fuel != null) {
          qGrid.canvas.style.display = "";
          qGrid.update(instr.quantum_fuel, fieldText(frame, "qt_fuel"));
        } else {
          qGrid.canvas.style.display = "none";
        }
      } else {
        panel.setDisabled(true);
      }
    },
    frameSource,
    callbacks,
  );

  panel.content.appendChild(h2Grid.canvas);
  panel.content.appendChild(qGrid.canvas);

  return panel;
}
