// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { colors, alpha, fontMono } from "../../theme";

/**
 * Shared arc-dial rendering primitives.
 *
 * Geometry: 240-degree sweep from 150 deg (bottom-left) to 390 deg (bottom-right).
 * Used by g-meter-hybrid and actor-vitals mini dials.
 */

// ---------------------------------------------------------------------------
// Shared arc geometry
// ---------------------------------------------------------------------------

export const ARC_START_DEG = 150;
export const ARC_END_DEG = 390;
export const ARC_START = (ARC_START_DEG * Math.PI) / 180;
export const ARC_END = (ARC_END_DEG * Math.PI) / 180;
export const ARC_SWEEP = ARC_END - ARC_START;

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

export interface ZoneDef {
  min: number;
  max: number;
  color: string;
}

export interface ArcDialConfig {
  radius: number;
  trackWidth: number;
  minValue: number;
  maxValue: number;
  /** Optional zone bands drawn on track and used for fill coloring. */
  zones?: ZoneDef[];
  /** Draw tick marks outside the arc. */
  showTicks?: boolean;
  /** Value interval between minor ticks. */
  tickStep?: number;
  /** Value interval between major ticks (also draws label). */
  majorTickStep?: number;
  /** Outer dot radius at leading edge (default 5). */
  dotRadius?: number;
  /** Draw a white inner dot at the leading edge (default false). */
  innerDot?: boolean;
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/** Map a value in [min, max] to its angle on the arc. */
export function valueToAngle(value: number, min: number, max: number): number {
  return ARC_START + ((value - min) / (max - min)) * ARC_SWEEP;
}

// ---------------------------------------------------------------------------
// Main draw function
// ---------------------------------------------------------------------------

/**
 * Draw an arc dial: background track, optional zone bands, optional tick marks,
 * filled arc up to the current value, and a glowing leading-edge dot.
 *
 * Two fill modes are supported via the `zones` config field:
 *
 *  - With zones: fills zone-colored segments from zeroVal (max(0, minValue))
 *    toward the clamped current value, matching the g-meter bidirectional style.
 *
 *  - Without zones: fills a single arc from ARC_START to the angle of the
 *    clamped value using colorFn, matching the actor-vitals mini-dial style.
 *
 * Callers retain responsibility for anything drawn on top of the dial
 * (center readouts, peak markers, reference lines, labels, etc.).
 */
export function drawArcDial(
  ctx: CanvasRenderingContext2D,
  cx: number,
  cy: number,
  config: ArcDialConfig,
  value: number,
  colorFn: (v: number) => string,
): void {
  const {
    radius,
    trackWidth,
    minValue,
    maxValue,
    zones,
    showTicks,
    tickStep,
    majorTickStep,
    dotRadius = 5,
    innerDot = false,
  } = config;

  // ── Background track ──
  ctx.beginPath();
  ctx.arc(cx, cy, radius, ARC_START, ARC_END);
  ctx.strokeStyle = alpha(colors.accent, 0.06);
  ctx.lineWidth = trackWidth;
  ctx.lineCap = "butt";
  ctx.stroke();

  // ── Zone bands on track (very subtle) ──
  if (zones) {
    for (const zone of zones) {
      const a0 = valueToAngle(zone.min, minValue, maxValue);
      const a1 = valueToAngle(zone.max, minValue, maxValue);
      ctx.beginPath();
      ctx.arc(cx, cy, radius, a0, a1);
      ctx.strokeStyle = alpha(zone.color, 0.10);
      ctx.lineWidth = trackWidth;
      ctx.lineCap = "butt";
      ctx.stroke();
    }
  }

  // ── Tick marks (outside the arc) ──
  if (showTicks && tickStep !== undefined) {
    const tickOuterR = radius + trackWidth / 2 + 2;
    for (let v = minValue; v <= maxValue; v += tickStep) {
      const angle = valueToAngle(v, minValue, maxValue);
      const isMajor = majorTickStep !== undefined && v % majorTickStep === 0;
      const tickLen = isMajor ? 8 : 4;
      const innerR = tickOuterR;
      const outerR = tickOuterR + tickLen;

      ctx.beginPath();
      ctx.moveTo(cx + innerR * Math.cos(angle), cy + innerR * Math.sin(angle));
      ctx.lineTo(cx + outerR * Math.cos(angle), cy + outerR * Math.sin(angle));
      ctx.strokeStyle = isMajor ? alpha(colors.accent, 0.35) : alpha(colors.accent, 0.15);
      ctx.lineWidth = 1;
      ctx.stroke();

      if (isMajor) {
        const labelR = outerR + 9;
        ctx.font = `10px ${fontMono}`;
        ctx.fillStyle = alpha(colors.accent, 0.40);
        ctx.textAlign = "center";
        ctx.textBaseline = "middle";
        ctx.fillText(v.toString(), cx + labelR * Math.cos(angle), cy + labelR * Math.sin(angle));
      }
    }
  }

  // ── Filled arc ──
  const clamped = Math.min(Math.max(value, minValue), maxValue);

  if (zones) {
    // Zone-colored fill from zeroVal toward clamped value (bidirectional).
    const zeroVal = Math.max(0, minValue);
    for (const zone of zones) {
      const segMin = Math.max(zone.min, minValue);
      const segMax = Math.min(zone.max, maxValue);
      let drawStart: number;
      let drawEnd: number;

      if (clamped >= zeroVal) {
        drawStart = Math.max(segMin, zeroVal);
        drawEnd = Math.min(segMax, clamped);
      } else {
        drawStart = Math.max(segMin, clamped);
        drawEnd = Math.min(segMax, zeroVal);
      }

      if (drawStart >= drawEnd) continue;

      const a0 = valueToAngle(drawStart, minValue, maxValue);
      const a1 = valueToAngle(drawEnd, minValue, maxValue);

      // Glow layer
      ctx.beginPath();
      ctx.arc(cx, cy, radius, a0, a1);
      ctx.strokeStyle = alpha(zone.color, 0.25);
      ctx.lineWidth = trackWidth + 6;
      ctx.lineCap = "butt";
      ctx.stroke();

      // Main fill
      ctx.beginPath();
      ctx.arc(cx, cy, radius, a0, a1);
      ctx.strokeStyle = alpha(zone.color, 0.85);
      ctx.lineWidth = trackWidth;
      ctx.lineCap = "butt";
      ctx.stroke();
    }
  } else if (clamped > minValue) {
    // Simple single-color fill from ARC_START toward the clamped value.
    const fillAngle = valueToAngle(clamped, minValue, maxValue);
    const col = colorFn(clamped);

    ctx.beginPath();
    ctx.arc(cx, cy, radius, ARC_START, fillAngle);
    ctx.strokeStyle = alpha(col, 0.25);
    ctx.lineWidth = trackWidth + 4;
    ctx.lineCap = "butt";
    ctx.stroke();

    ctx.beginPath();
    ctx.arc(cx, cy, radius, ARC_START, fillAngle);
    ctx.strokeStyle = alpha(col, 0.85);
    ctx.lineWidth = trackWidth;
    ctx.lineCap = "butt";
    ctx.stroke();
  }

  // ── Leading-edge dot ──
  const curAngle = valueToAngle(clamped, minValue, maxValue);
  const dotX = cx + radius * Math.cos(curAngle);
  const dotY = cy + radius * Math.sin(curAngle);
  const edgeColor = colorFn(clamped);

  ctx.beginPath();
  ctx.arc(dotX, dotY, dotRadius, 0, Math.PI * 2);
  ctx.fillStyle = edgeColor;
  ctx.shadowColor = edgeColor;
  ctx.shadowBlur = dotRadius > 3 ? 12 : 6;
  ctx.fill();
  ctx.shadowBlur = 0;

  if (innerDot) {
    ctx.beginPath();
    ctx.arc(dotX, dotY, dotRadius / 2, 0, Math.PI * 2);
    ctx.fillStyle = "#fff";
    ctx.globalAlpha = 0.9;
    ctx.fill();
    ctx.globalAlpha = 1;
  }
}
