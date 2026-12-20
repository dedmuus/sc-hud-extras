// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { createPanel, type PanelHandle, type PanelCallbacks } from "../panel";
import { colors, alpha, fontMono, zoneColor } from "../../theme";
import type { TelemetryFrame } from "../../types";
import type { FrameSource } from "../../stores/frame-source";
import { drawArcDial, valueToAngle, type ZoneDef } from "../widgets/arc-dial";
import { fitCanvasDPR } from "../widgets/hidpi";
import { fieldBare, fieldText } from "../../fields";

/**
 * G-Meter — Modern arc dial with zone-colored fill + sparkline history.
 * Top: arc gauge with glowing leading edge, center readout, peak marker.
 * Bottom: rolling waveform trace.
 */

const CANVAS_H = 220;
const HISTORY_SIZE = 150;

const MIN_G = -3;
const MAX_G = 9;
const RANGE = MAX_G - MIN_G;

const ZONES: ZoneDef[] = [
  { min: -3, max: -1, color: colors.warning },
  { min: -1, max: 0,  color: colors.caution },
  { min: 0,  max: 3,  color: colors.nominal },
  { min: 3,  max: 6,  color: colors.caution },
  { min: 6,  max: 9,  color: colors.warning },
];

export function createGMeterHybridModule(frameSource: FrameSource, callbacks?: PanelCallbacks): PanelHandle {
  const historyBuffer = new Float64Array(HISTORY_SIZE);
  let historyWritePos = 0;
  let historyCount = 0;
  let currentWidth = 160;

  const wrap = document.createElement("div");
  wrap.className = "instr-block";
  const canvas = document.createElement("canvas");
  canvas.width = 160;
  canvas.height = CANVAS_H;
  canvas.style.width = "100%";
  canvas.style.height = CANVAS_H + "px";
  canvas.className = "block";
  wrap.appendChild(canvas);
  const ctx = canvas.getContext("2d")!;

  const ro = new ResizeObserver((entries) => {
    const w = entries[0]?.contentRect.width;
    if (w && w > 0) currentWidth = w | 0;
  });
  ro.observe(canvas);

  const panel = createPanel(
    { id: "g-meter-hybrid", title: "G-Meter", size: "sm", disabledOverlay: "NO FLIGHT DATA" },
    (_container: HTMLElement, frame: TelemetryFrame) => {
      const v = frame.vehicle;

      if (!v.state.flight) {
        panel.setDisabled(true);
        return;
      }
      panel.setDisabled(false);

      const gm = v.state.flight.instruments.g_meter;
      const current = gm ? gm.current : 0;
      const peak = gm ? gm.max : 0;

      historyBuffer[historyWritePos] = current;
      historyWritePos = (historyWritePos + 1) % HISTORY_SIZE;
      if (historyCount < HISTORY_SIZE) historyCount++;

      // Responsive width
      const cw = Math.max(currentWidth, 60);
      const ch = CANVAS_H;
      fitCanvasDPR(canvas, ctx, cw, ch);

      const c = ctx;
      c.clearRect(0, 0, cw, ch);

      // Background
      c.fillStyle = colors.glass;
      c.fillRect(0, 0, cw, ch);

      // Border
      c.strokeStyle = alpha(colors.accent, 0.15);
      c.lineWidth = 1;
      c.strokeRect(0.5, 0.5, cw - 1, ch - 1);

      // Label
      c.font = `bold 9px ${fontMono}`;
      c.fillStyle = alpha(colors.textPrimary, 0.55);
      c.textAlign = "left";
      c.textBaseline = "top";
      c.fillText("G-FORCE", 4, 3);

      // Peak label top-right
      c.font = `bold 9px ${fontMono}`;
      c.fillStyle = alpha(colors.accent, 0.45);
      c.textAlign = "right";
      c.textBaseline = "top";
      c.fillText("PEAK " + fieldText(frame, "g_max"), cw - 6, 3);

      // ── ARC DIAL ──
      const dialRegionH = 140;
      const dialSize = Math.min(cw - 16, dialRegionH - 20);
      const radius = dialSize / 2;
      const cx = cw / 2;
      const cy = 16 + dialRegionH / 2 + 4;
      const trackW = 8;

      drawArcDial(
        c, cx, cy,
        {
          radius,
          trackWidth: trackW,
          minValue: MIN_G,
          maxValue: MAX_G,
          zones: ZONES,
          showTicks: true,
          tickStep: 1,
          majorTickStep: 3,
          dotRadius: 5,
          innerDot: true,
        },
        current,
        zoneColor,
      );

      // Peak marker — small triangle outside arc
      const clampedPeak = Math.min(Math.max(peak, MIN_G), MAX_G);
      const peakAngle = valueToAngle(clampedPeak, MIN_G, MAX_G);
      const markerR = radius + trackW / 2 + 1;
      const triH = 5;
      const triW = 3;
      // Triangle pointing inward
      const pmx = cx + markerR * Math.cos(peakAngle);
      const pmy = cy + markerR * Math.sin(peakAngle);
      const perpX = -Math.sin(peakAngle);
      const perpY = Math.cos(peakAngle);

      c.beginPath();
      c.moveTo(pmx, pmy);
      c.lineTo(
        pmx - triH * Math.cos(peakAngle) + triW * perpX,
        pmy - triH * Math.sin(peakAngle) + triW * perpY,
      );
      c.lineTo(
        pmx - triH * Math.cos(peakAngle) - triW * perpX,
        pmy - triH * Math.sin(peakAngle) - triW * perpY,
      );
      c.closePath();
      c.fillStyle = alpha(colors.accent, 0.6);
      c.fill();

      // Zero reference line on arc
      const zeroAngle = valueToAngle(0, MIN_G, MAX_G);
      const zInner = radius - trackW / 2 - 2;
      const zOuter = radius + trackW / 2 + 2;
      c.beginPath();
      c.moveTo(cx + zInner * Math.cos(zeroAngle), cy + zInner * Math.sin(zeroAngle));
      c.lineTo(cx + zOuter * Math.cos(zeroAngle), cy + zOuter * Math.sin(zeroAngle));
      c.strokeStyle = alpha(colors.accent, 0.4);
      c.lineWidth = 1.5;
      c.stroke();

      // Center readout — large G value
      c.font = `bold 24px ${fontMono}`;
      c.fillStyle = colors.accent;
      c.textAlign = "center";
      c.textBaseline = "middle";
      // The "G" below is the unit, so the readout is the catalog text without it.
      c.fillText(fieldBare(frame, "g_current"), cx, cy - 4);

      c.font = `bold 10px ${fontMono}`;
      c.fillStyle = alpha(colors.accent, 0.50);
      c.textAlign = "center";
      c.textBaseline = "top";
      c.fillText("G", cx, cy + 10);

      // ── BOTTOM: Mini sparkline ──
      const traceTop = dialRegionH + 4;
      const traceBottom = ch - 4;
      const traceH = traceBottom - traceTop;
      const traceLeft = 12;
      const traceRight = cw - 12;
      const traceW = traceRight - traceLeft;

      // Trace background
      c.fillStyle = alpha(colors.accent, 0.03);
      c.fillRect(traceLeft, traceTop, traceW, traceH);

      // Zone bands in trace
      for (const zone of ZONES) {
        const t0 = (zone.max - MIN_G) / RANGE;
        const t1 = (zone.min - MIN_G) / RANGE;
        const y0 = traceTop + traceH - t0 * traceH;
        const y1 = traceTop + traceH - t1 * traceH;
        c.fillStyle = alpha(zone.color, 0.04);
        c.fillRect(traceLeft, y0, traceW, y1 - y0);
      }

      // Zero line in trace
      const zeroTraceY = traceTop + traceH - ((0 - MIN_G) / RANGE) * traceH;
      c.beginPath();
      c.moveTo(traceLeft, zeroTraceY);
      c.lineTo(traceRight, zeroTraceY);
      c.strokeStyle = alpha(colors.accent, 0.12);
      c.lineWidth = 1;
      c.stroke();

      // Waveform
      if (historyCount > 1) {
        const step = traceW / (HISTORY_SIZE - 1);
        const offset = HISTORY_SIZE - historyCount;
        const startIdx = historyCount < HISTORY_SIZE ? 0 : historyWritePos;

        // Glow pass
        c.beginPath();
        for (let i = 0; i < historyCount; i++) {
          const val = historyBuffer[(startIdx + i) % HISTORY_SIZE];
          const x = traceLeft + (offset + i) * step;
          const t = (Math.min(Math.max(val, MIN_G), MAX_G) - MIN_G) / RANGE;
          const y = traceTop + traceH - t * traceH;
          if (i === 0) c.moveTo(x, y); else c.lineTo(x, y);
        }
        c.strokeStyle = alpha(colors.accent, 0.2);
        c.lineWidth = 3;
        c.stroke();

        // Main trace pass
        c.beginPath();
        for (let i = 0; i < historyCount; i++) {
          const val = historyBuffer[(startIdx + i) % HISTORY_SIZE];
          const x = traceLeft + (offset + i) * step;
          const t = (Math.min(Math.max(val, MIN_G), MAX_G) - MIN_G) / RANGE;
          const y = traceTop + traceH - t * traceH;
          if (i === 0) c.moveTo(x, y); else c.lineTo(x, y);
        }
        c.strokeStyle = colors.accent;
        c.lineWidth = 1;
        c.stroke();
      }
    },
    frameSource,
    callbacks,
  );

  panel.content.appendChild(wrap);
  return panel;
}
