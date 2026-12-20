// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { createPanel, type PanelHandle, type PanelCallbacks } from "../panel";
import { colors, alpha, fontMono, vitalColor, bodyTempColor } from "../../theme";
import type { TelemetryFrame, Gauge } from "../../types";
import type { FrameSource } from "../../stores/frame-source";
import { drawArcDial } from "../widgets/arc-dial";
import { fitCanvasDPR } from "../widgets/hidpi";
import { fieldText } from "../../fields";

/**
 * Actor Vitals — Canvas-painted panel with:
 * - 5 mini arc dials for health, oxygen, hunger, thirst, body temp
 * - ECG waveform trace with synthetic QRS spikes at BPM rate
 */

// ---------------------------------------------------------------------------
// Arc dial config
// ---------------------------------------------------------------------------

interface VitalDef {
  label: string;
  key: "health" | "oxygen" | "hunger" | "thirst" | "body_temperature";
  /** Catalog field id that formats the centre readout. */
  field: string;
  bodyTemp?: boolean;
}

const VITALS: VitalDef[] = [
  { label: "HEALTH", key: "health", field: "health" },
  { label: "OXYGEN", key: "oxygen", field: "oxygen" },
  { label: "HUNGER", key: "hunger", field: "hunger" },
  { label: "THIRST", key: "thirst", field: "thirst" },
  { label: "BODY TEMP", key: "body_temperature", field: "body_temp", bodyTemp: true },
];

// ---------------------------------------------------------------------------
// ECG waveform generator
// ---------------------------------------------------------------------------

const ECG_BUFFER_SIZE = 200;

function ecgBeat(t: number): number {
  const p = 0.15 * Math.exp(-Math.pow((t - 0.1) / 0.03, 2));
  const q = -0.08 * Math.exp(-Math.pow((t - 0.27) / 0.012, 2));
  const r = 1.0 * Math.exp(-Math.pow((t - 0.3) / 0.015, 2));
  const s = -0.15 * Math.exp(-Math.pow((t - 0.33) / 0.012, 2));
  const tw = 0.2 * Math.exp(-Math.pow((t - 0.55) / 0.05, 2));
  return p + q + r + s + tw;
}

class EcgTrace {
  private buffer: Float32Array;
  private writePos = 0;
  private phase = 0;
  private output = new Float32Array(ECG_BUFFER_SIZE);

  constructor() {
    this.buffer = new Float32Array(ECG_BUFFER_SIZE);
  }

  tick(bpm: number): void {
    const beatsPerSec = Math.max(bpm, 1) / 60;
    const phaseStep = beatsPerSec / 40;
    this.phase += phaseStep;
    if (this.phase >= 1) this.phase -= 1;
    this.buffer[this.writePos] = ecgBeat(this.phase);
    this.writePos = (this.writePos + 1) % ECG_BUFFER_SIZE;
  }

  getOrdered(): Float32Array {
    const start = this.writePos;
    for (let i = 0; i < ECG_BUFFER_SIZE; i++) {
      this.output[i] = this.buffer[(start + i) % ECG_BUFFER_SIZE];
    }
    return this.output;
  }
}

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

// Row 1: 3 dials (health, oxygen, hunger)
// Row 2: 2 dials (thirst, body temp) + ECG beside them
const DIAL_PAD = 6;
const ECG_H = 50;
const INTOX_H = 18;
const TOP_PAD = 4;
const SECTION_GAP = 6;

const INTOX_COLORS = [colors.nominal, colors.caution, colors.accent, colors.warning];

export function createActorVitalsModule(frameSource: FrameSource, callbacks?: PanelCallbacks): PanelHandle {
  const ecg = new EcgTrace();
  let currentWidth = 300;

  const wrap = document.createElement("div");
  wrap.className = "instr-block";
  const canvas = document.createElement("canvas");
  canvas.width = 300;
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
    { id: "actor-vitals", title: "Actor Vitals", size: "md", disabledOverlay: "NO PLAYER" },
    (_container: HTMLElement, frame: TelemetryFrame) => {
      const vitals = frame.actor.vitals;

      const allMaxZero = VITALS.every((def) => {
        const g: Gauge = vitals[def.key];
        return g.max === 0;
      });

      if (!frame.has_actor || allMaxZero) {
        panel.setDisabled(true);
        return;
      }
      panel.setDisabled(false);

      ecg.tick(vitals.heart_rate);

      const cw = Math.max(currentWidth, 180);

      // Dial sizing: 3 columns
      const dialAreaW = cw - DIAL_PAD * 2;
      const dialSize = Math.min(
        Math.floor((dialAreaW - DIAL_PAD * 2) / 3),
        90,
      );

      // Row 1: 3 dials, Row 2: 2 dials
      const row1H = dialSize;
      const row2H = dialSize;
      const dialAreaH = row1H + DIAL_PAD + row2H;

      const totalH = TOP_PAD + dialAreaH + SECTION_GAP + ECG_H + SECTION_GAP + INTOX_H + TOP_PAD;
      if (canvas.style.height !== totalH + "px") canvas.style.height = totalH + "px";
      fitCanvasDPR(canvas, ctx, cw, totalH);

      const c = ctx;
      c.clearRect(0, 0, cw, totalH);

      c.fillStyle = colors.glass;
      c.fillRect(0, 0, cw, totalH);

      c.strokeStyle = alpha(colors.accent, 0.15);
      c.lineWidth = 1;
      c.strokeRect(0.5, 0.5, cw - 1, totalH - 1);

      // ── Row 1: 3 dials centered ──
      const row1W = 3 * dialSize + 2 * DIAL_PAD;
      const row1X = (cw - row1W) / 2;
      const row1Y = TOP_PAD;

      for (let i = 0; i < 3; i++) {
        const def = VITALS[i];
        const g: Gauge = vitals[def.key];
        const dx = row1X + i * (dialSize + DIAL_PAD);
        drawMiniDial(c, dx, row1Y, dialSize, g, def, fieldText(frame, def.field));
      }

      // ── Row 2: 2 dials centered ──
      const row2W = 2 * dialSize + DIAL_PAD;
      const row2X = (cw - row2W) / 2;
      const row2Y = row1Y + dialSize + DIAL_PAD;

      for (let i = 0; i < 2; i++) {
        const def = VITALS[3 + i];
        const g: Gauge = vitals[def.key];
        const dx = row2X + i * (dialSize + DIAL_PAD);
        drawMiniDial(c, dx, row2Y, dialSize, g, def, fieldText(frame, def.field));
      }

      // ── ECG trace (full width) ──
      const ecgY = row2Y + row2H + SECTION_GAP;
      const ecgW = cw - DIAL_PAD * 2;
      drawEcg(c, DIAL_PAD, ecgY, ecgW, ECG_H, ecg.getOrdered(), fieldText(frame, "heart_rate"));

      // ── Intoxication indicator ──
      const intoxY = ecgY + ECG_H + SECTION_GAP;
      const level = Math.min(Math.max(vitals.intoxication_level, 0), 3);
      const intoxLabel = fieldText(frame, "intoxication");
      const intoxColor = INTOX_COLORS[level];

      if (level > 0) {
        c.fillStyle = alpha(intoxColor, 0.08);
        c.fillRect(DIAL_PAD, intoxY, cw - DIAL_PAD * 2, INTOX_H);
        c.strokeStyle = alpha(intoxColor, 0.25);
        c.lineWidth = 1;
        c.strokeRect(DIAL_PAD + 0.5, intoxY + 0.5, cw - DIAL_PAD * 2 - 1, INTOX_H - 1);
      }

      c.font = `bold 10px ${fontMono}`;
      c.fillStyle = level > 0 ? intoxColor : alpha(colors.textPrimary, 0.2);
      c.textAlign = "center";
      c.textBaseline = "middle";
      c.fillText(`DRUG: ${intoxLabel}`, cw / 2, intoxY + INTOX_H / 2);
    },
    frameSource,
    callbacks,
  );

  panel.content.appendChild(wrap);
  return panel;
}

// ---------------------------------------------------------------------------
// Mini arc dial painter
// ---------------------------------------------------------------------------

function drawMiniDial(
  c: CanvasRenderingContext2D,
  x: number,
  y: number,
  size: number,
  gauge: Gauge,
  def: VitalDef,
  text: string,
): void {
  const cx = x + size / 2;
  const cy = y + size / 2 + 2;
  const radius = size / 2 - 8;
  const trackW = 5;

  // Normalize gauge to a [0, 1] ratio for the shared arc dial.
  // minValue=0 means fill starts from ARC_START (ratio=0 side), matching the
  // original behaviour where the arc fills from the left edge toward the value.
  const ratio = gauge.max > 0 ? gauge.current / gauge.max : 0;
  const colorFn = def.bodyTemp
    ? (v: number) => bodyTempColor(v)
    : (v: number) => vitalColor(v);

  drawArcDial(
    c, cx, cy,
    {
      radius,
      trackWidth: trackW,
      minValue: 0,
      maxValue: 1,
      dotRadius: 3,
      innerDot: false,
    },
    ratio,
    colorFn,
  );

  // Center readout and label (dial-specific, not part of the shared widget)
  const clamped = Math.min(Math.max(ratio, 0), 1);
  const col = clamped > 0
    ? colorFn(clamped)
    : alpha(colors.textPrimary, 0.3);

  c.font = `bold 12px ${fontMono}`;
  c.fillStyle = col;
  c.textAlign = "center";
  c.textBaseline = "middle";
  c.fillText(text, cx, cy);

  c.font = `bold 9px ${fontMono}`;
  c.fillStyle = alpha(colors.textPrimary, 0.55);
  c.textAlign = "center";
  c.textBaseline = "top";
  // In the gap at the bottom of the arc, so the label stays inside the dial's row.
  c.fillText(def.label, cx, cy + radius - 6);
}

// ---------------------------------------------------------------------------
// ECG trace painter
// ---------------------------------------------------------------------------

function drawEcg(
  c: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  data: Float32Array,
  bpmText: string,
): void {
  c.fillStyle = alpha(colors.nominal, 0.02);
  c.fillRect(x, y, w, h);

  c.strokeStyle = alpha(colors.nominal, 0.10);
  c.lineWidth = 1;
  c.strokeRect(x + 0.5, y + 0.5, w - 1, h - 1);

  c.font = `bold 9px ${fontMono}`;
  c.fillStyle = alpha(colors.warning, 0.7);
  c.textAlign = "left";
  c.textBaseline = "top";
  c.fillText("\u2665", x + 4, y + 3);

  c.fillStyle = colors.nominal;
  c.textAlign = "right";
  c.fillText(bpmText, x + w - 4, y + 3);

  const traceY = y + 14;
  const traceH = h - 18;
  const baseline = traceY + traceH * 0.7;
  const amplitude = traceH * 0.6;
  const step = w / data.length;

  c.beginPath();
  for (let i = 0; i < data.length; i++) {
    const px = x + i * step;
    const py = baseline - data[i] * amplitude;
    if (i === 0) c.moveTo(px, py);
    else c.lineTo(px, py);
  }
  c.strokeStyle = alpha(colors.nominal, 0.2);
  c.lineWidth = 3;
  c.stroke();

  c.beginPath();
  for (let i = 0; i < data.length; i++) {
    const px = x + i * step;
    const py = baseline - data[i] * amplitude;
    if (i === 0) c.moveTo(px, py);
    else c.lineTo(px, py);
  }
  c.strokeStyle = colors.nominal;
  c.lineWidth = 1.5;
  c.stroke();

  c.beginPath();
  c.moveTo(x, baseline);
  c.lineTo(x + w, baseline);
  c.strokeStyle = alpha(colors.nominal, 0.06);
  c.lineWidth = 1;
  c.stroke();
}
