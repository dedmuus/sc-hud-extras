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
 * Vehicle Info — MFD variant.
 * Inspired by F-16/F-18 Multi-Function Displays.
 * Bezel with OSB (Option Select Button) ticks along the bottom edge,
 * central data area with ship info, bottom OSBs as status annunciators.
 */

const CANVAS_H = 140;
const BEZEL = 16; // bezel width around the "screen"

const TRANSITIONING = new Set([
  "deploying", "retracting", "opening", "closing",
  "locking", "unlocking", "transitioning",
]);
const ON_STATES: Record<string, Set<string>> = {
  gear:  new Set(["deployed"]),
  vtol:  new Set(["deployed"]),
  xform: new Set(["deployed"]),
  doors: new Set(["open", "opened"]),
  locks: new Set(["locked"]),
  lamp:  new Set(["true"]),
  lights: new Set(["true"]),
};

const OSB_KEYS = ["gear", "vtol", "xform", "doors", "locks", "lamp", "lights"];
const OSB_LABELS = ["GEAR", "VTOL", "XFRM", "DOOR", "LOCK", "LAMP", "LGHT"];

function osbState(key: string, value: string | null): "on" | "off" | "flash" | "null" {
  if (value == null || value === "") return "null";
  const val = value.toLowerCase();
  if (TRANSITIONING.has(val)) return "flash";
  const onSet = ON_STATES[key];
  return onSet && onSet.has(val) ? "on" : "off";
}

export function createVehicleInfoMfdModule(frameSource: FrameSource, callbacks?: PanelCallbacks): PanelHandle {
  let currentWidth = 280;

  const wrap = document.createElement("div");
  wrap.className = "instr-block";
  const canvas = document.createElement("canvas");
  canvas.width = 280;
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
    { id: "vehicle-info", title: "Vehicle Info", size: "sm", disabledOverlay: "NO FLIGHT DATA" },
    (_container: HTMLElement, frame: TelemetryFrame) => {
      const v = frame.vehicle;

      if (!v.state.name) {
        panel.setDisabled(true);
        return;
      }
      panel.setDisabled(false);

      const cw = Math.max(currentWidth, 120);
      const ch = CANVAS_H;
      fitCanvasDPR(canvas, ctx, cw, ch);
      const c = ctx;

      c.clearRect(0, 0, cw, ch);

      // ── Bezel (dark frame around the screen) ──
      c.fillStyle = "#0a0c0e";
      c.fillRect(0, 0, cw, ch);

      // Inner screen area
      const sx = BEZEL;
      const sy = BEZEL;
      const sw = cw - BEZEL * 2;
      const sh = ch - BEZEL * 2;

      c.fillStyle = colors.glass;
      c.fillRect(sx, sy, sw, sh);

      // Screen border — phosphor green tint
      c.strokeStyle = alpha(colors.nominal, 0.20);
      c.lineWidth = 1;
      c.strokeRect(sx + 0.5, sy + 0.5, sw - 1, sh - 1);

      const mfdGreen = colors.nominal;

      // ── OSB tick marks along bezel edges ──
      // Bottom edge: 7 OSB positions for annunciators
      const osbCount = 7;
      const osbSpacing = sw / osbCount;

      // ── Central display: data fields ──
      const cx = sx + sw / 2;
      const dataStartY = sy + 10;

      // Class name — large, centered
      c.font = `bold 18px ${fontMono}`;
      c.fillStyle = mfdGreen;
      c.textAlign = "center";
      c.textBaseline = "top";
      c.fillText(fieldText(frame, "veh_class"), cx, dataStartY);

      // Manufacturer — smaller, below
      c.font = `bold 11px ${fontMono}`;
      c.fillStyle = alpha(mfdGreen, 0.8);
      c.fillText(fieldText(frame, "veh_manufacturer"), cx, dataStartY + 22);

      // Vehicle name — smaller still
      c.font = `10px ${fontMono}`;
      c.fillStyle = alpha(mfdGreen, 0.65);
      c.fillText(fieldText(frame, "veh_name"), cx, dataStartY + 37);

      // ── Right side: Flight status ──
      const isLanded = v.state.flight?.state.is_landed;
      const flightText = fieldText(frame, "is_landed");
      const flightColor = v.state.flight
        ? (isLanded ? alpha(colors.accent, 0.8) : mfdGreen)
        : alpha(colors.textPrimary, 0.25);

      // Flight readout inside screen, top-right
      c.font = `bold 10px ${fontMono}`;
      c.fillStyle = flightColor;
      c.textAlign = "right";
      c.textBaseline = "top";
      c.fillText(flightText, sx + sw - 6, sy + 6);

      // ── Separator before annunciators ──
      const sepY = sy + sh - 38;
      c.beginPath();
      c.moveTo(sx + 4, sepY);
      c.lineTo(sx + sw - 4, sepY);
      c.strokeStyle = alpha(mfdGreen, 0.18);
      c.lineWidth = 1;
      c.stroke();

      // ── Bottom OSB annunciators ──
      // Gather states
      const states: string[] = [];
      for (const key of OSB_KEYS) {
        let val: string | null = null;
        if (key === "gear" || key === "vtol" || key === "xform") {
          if (v.state.flight) {
            val = key === "gear" ? v.state.flight.state.gear
              : key === "vtol" ? v.state.flight.state.vtol
              : v.state.flight.state.transformation;
          }
        } else if (key === "doors" || key === "locks") {
          if (v.state.doors) {
            val = key === "doors" ? v.state.doors.open_state : v.state.doors.lock_state;
          }
        } else if (key === "lamp") {
          val = v.state.flight ? String(v.state.flight.settings.flight_light_amplification) : null;
        } else if (key === "lights") {
          val = String(v.state.lights_enabled);
        }
        states.push(osbState(key, val));
      }

      const annunY = sepY + 5;
      const annunH = 27;
      const cellGap = 3;

      for (let i = 0; i < osbCount; i++) {
        const osbX = sx + osbSpacing * i;
        const osbCx = osbX + osbSpacing / 2;
        const state = states[i];
        const cellX = osbX + cellGap / 2;
        const cellW = osbSpacing - cellGap;

        // Bottom bezel tick mark
        c.strokeStyle = alpha(mfdGreen, 0.3);
        c.lineWidth = 1;
        c.beginPath();
        c.moveTo(osbCx, sy + sh + 1);
        c.lineTo(osbCx, sy + sh + 5);
        c.stroke();

        // ── Backlit caption lamp ──
        // ON = solid bright fill + dark label (a lit lamp); FLASH = pulsing
        // amber; OFF = dark cell + legible grey label; null = dim.
        let cellFill: string;
        let labelColor: string;
        let border: string | null = null;
        let glowColor: string | null = null;

        if (state === "on") {
          cellFill = mfdGreen;
          labelColor = colors.glass;
          glowColor = mfdGreen;
        } else if (state === "flash") {
          // Hard on/off blink (~2 Hz, time-based so it's frame-rate
          // independent): lit amber lamp ⇄ dark unlit cell with amber outline.
          const blinkOn = Math.floor(performance.now() / 260) % 2 === 0;
          if (blinkOn) {
            cellFill = colors.accent;
            labelColor = colors.glass;
            glowColor = colors.accent;
          } else {
            cellFill = colors.surface2;
            border = alpha(colors.accent, 0.55);
            labelColor = alpha(colors.accent, 0.7);
          }
        } else if (state === "off") {
          cellFill = colors.surface2;
          border = alpha(mfdGreen, 0.25);
          labelColor = colors.textSecondary;
        } else {
          cellFill = colors.surfaceInset;
          border = alpha(colors.textMuted, 0.35);
          labelColor = colors.textMuted;
        }

        // Cell background (rounded), with a soft glow when lit.
        c.beginPath();
        c.roundRect(cellX, annunY, cellW, annunH, 3);
        if (glowColor) {
          c.shadowColor = glowColor;
          c.shadowBlur = 6;
        }
        c.fillStyle = cellFill;
        c.fill();
        c.shadowBlur = 0;
        if (border) {
          c.strokeStyle = border;
          c.lineWidth = 1;
          c.stroke();
        }

        // Caption
        c.font = `bold 9px ${fontMono}`;
        c.fillStyle = labelColor;
        c.textAlign = "center";
        c.textBaseline = "middle";
        c.fillText(OSB_LABELS[i], osbCx, annunY + annunH / 2 + 0.5);
      }
    },
    frameSource,
    callbacks,
  );

  panel.content.appendChild(wrap);
  return panel;
}
