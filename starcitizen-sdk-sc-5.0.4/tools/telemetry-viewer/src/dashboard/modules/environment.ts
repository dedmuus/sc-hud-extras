// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { createPanel, type PanelHandle, type PanelCallbacks } from "../panel";
import { colors, alpha, fontMono } from "../../theme";
import { drawReadout } from "../widgets/readout";
import type { TelemetryFrame } from "../../types";
import type { FrameSource } from "../../stores/frame-source";
import { fitCanvasDPR } from "../widgets/hidpi";
import { fieldText } from "../../fields";

/**
 * Environment — Canvas-painted panel showing external environmental metrics:
 * - Radiation rate readout
 * - External temperature readout
 * - Breathable atmosphere indicator
 * - Gravity + Pressure readouts
 */

const PAD = 8;
const ROW_H = 36;
const INDICATOR_H = 22;
const TOP_PAD = 6;
const SECTION_GAP = 6;

export function createEnvironmentModule(frameSource: FrameSource, callbacks?: PanelCallbacks): PanelHandle {
  let currentWidth = 280;

  const wrap = document.createElement("div");
  wrap.className = "instr-block";
  const canvas = document.createElement("canvas");
  canvas.width = 280;
  canvas.height = 10;
  canvas.style.width = "100%";
  canvas.className = "block";
  wrap.appendChild(canvas);
  const ctx = canvas.getContext("2d")!;

  const ro = new ResizeObserver((entries) => {
    const w = entries[0]?.contentRect.width;
    if (w && w > 0) currentWidth = w | 0;
  });
  ro.observe(canvas);

  const panel = createPanel(
    { id: "environment", title: "Environment", size: "sm", disabledOverlay: "NO PLAYER" },
    (_container: HTMLElement, frame: TelemetryFrame) => {
      const vitals = frame.actor.vitals;
      const env = frame.actor.environment;

      if (!frame.has_actor) {
        panel.setDisabled(true);
        return;
      }
      if (vitals.gravity === 0 && vitals.pressure === 0 && env.ambient_radiation_rate === 0 && env.external_temperature === 0) {
        panel.setDisabled(true);
        return;
      }
      panel.setDisabled(false);

      const cw = Math.max(currentWidth, 140);

      // Layout: 4 readout rows + 1 atmosphere indicator
      const totalH = TOP_PAD + ROW_H * 4 + SECTION_GAP + INDICATOR_H + TOP_PAD;
      if (canvas.style.height !== totalH + "px") canvas.style.height = totalH + "px";
      fitCanvasDPR(canvas, ctx, cw, totalH);

      const c = ctx;
      c.clearRect(0, 0, cw, totalH);

      c.fillStyle = colors.glass;
      c.fillRect(0, 0, cw, totalH);

      c.strokeStyle = alpha(colors.accent, 0.15);
      c.lineWidth = 1;
      c.strokeRect(0.5, 0.5, cw - 1, totalH - 1);

      let y = TOP_PAD;

      // ── Gravity ──
      drawReadout(c, PAD, y, cw, "GRAVITY", fieldText(frame, "gravity"), colors.accent, false);
      y += ROW_H;

      // ── Pressure ──
      drawReadout(c, PAD, y, cw, "PRESSURE", fieldText(frame, "pressure"), colors.accent, false);
      y += ROW_H;

      // ── External Temperature ──
      const tempVal = env.external_temperature;
      const tempColor = tempVal < -20 ? colors.info : tempVal < 40 ? colors.nominal : colors.warning;
      drawReadout(c, PAD, y, cw, "EXT. TEMP", fieldText(frame, "ext_temp"), tempColor, false);
      y += ROW_H;

      // ── Radiation ──
      const radVal = env.ambient_radiation_rate;
      const radColor = radVal < 0.3 ? colors.nominal : radVal < 0.7 ? colors.caution : colors.warning;
      drawReadout(c, PAD, y, cw, "RADIATION", fieldText(frame, "ambient_radiation"), radColor, false);
      y += ROW_H + SECTION_GAP;

      // ── Breathable Atmosphere indicator ──
      const safe = env.breathable_atmosphere;
      const atmoColor = safe ? colors.nominal : colors.warning;

      c.fillStyle = alpha(atmoColor, 0.08);
      c.fillRect(PAD, y, cw - PAD * 2, INDICATOR_H);
      c.strokeStyle = alpha(atmoColor, 0.30);
      c.lineWidth = 1;
      c.strokeRect(PAD + 0.5, y + 0.5, cw - PAD * 2 - 1, INDICATOR_H - 1);

      c.font = `bold 9px ${fontMono}`;
      c.fillStyle = atmoColor;
      c.textAlign = "center";
      c.textBaseline = "middle";
      c.fillText(`ATMO: ${fieldText(frame, "breathable")}`, cw / 2, y + INDICATOR_H / 2);
    },
    frameSource,
    callbacks,
  );

  panel.content.appendChild(wrap);
  return panel;
}
