// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { colors } from "../../theme";

const NUM_SEGMENTS = 20;

/**
 * How the fill colour reads the value:
 * - level: a reserve where full is good, such as hull, shields or fuel. Red when low.
 * - load: a strain where full is bad. Red when high.
 * - progress: a process that completes. Amber while it runs, green when done.
 */
export type SegGaugeScale = "level" | "load" | "progress";

function fillColor(scale: SegGaugeScale, v: number): string {
  switch (scale) {
    case "level":
      return v > 0.6 ? colors.nominal : v > 0.3 ? colors.caution : colors.warning;
    case "load":
      return v < 0.6 ? colors.nominal : v < 0.85 ? colors.caution : colors.warning;
    case "progress":
      return v >= 0.999 ? colors.nominal : colors.caution;
  }
}

export interface SegGauge {
  element: HTMLElement;
  /** `value` (0..1) fills the bar. `text` is the catalog text shown at the right. */
  update(value: number, text: string): void;
}

/** Segmented notched gauge — military/tactical style discrete block bar. */
export function createSegGauge(label: string, scale: SegGaugeScale = "level"): SegGauge {
  const row = document.createElement("div");
  row.className = "seg-gauge";

  const lbl = document.createElement("span");
  lbl.className = "seg-gauge-label";
  lbl.textContent = label;

  const trackWrap = document.createElement("div");
  trackWrap.className = "seg-gauge-track-wrap";

  const track = document.createElement("div");
  track.className = "seg-gauge-track";

  // Build individual segments
  const segments: HTMLElement[] = [];
  for (let i = 0; i < NUM_SEGMENTS; i++) {
    const seg = document.createElement("span");
    seg.className = "seg-gauge-seg";
    track.appendChild(seg);
    segments.push(seg);
  }

  // Tick marks row beneath the bar
  const ticks = document.createElement("div");
  ticks.className = "seg-gauge-ticks";
  for (let i = 0; i <= NUM_SEGMENTS; i++) {
    const tick = document.createElement("span");
    tick.className = i % 5 === 0 ? "seg-gauge-tick seg-gauge-tick--major" : "seg-gauge-tick";
    ticks.appendChild(tick);
  }

  trackWrap.appendChild(track);
  trackWrap.appendChild(ticks);

  const val = document.createElement("span");
  val.className = "seg-gauge-value";
  val.textContent = "\u2014";

  row.appendChild(lbl);
  row.appendChild(trackWrap);
  row.appendChild(val);

  function update(value: number, text: string): void {
    const clamped = Math.min(Math.max(value, 0), 1);
    const filled = Math.round(clamped * NUM_SEGMENTS);

    const color = fillColor(scale, clamped);

    for (let i = 0; i < NUM_SEGMENTS; i++) {
      if (i < filled) {
        segments[i].style.background = color;
        segments[i].style.boxShadow = `0 0 3px ${color}40`;
      } else {
        segments[i].style.background = "";
        segments[i].style.boxShadow = "";
      }
    }

    val.textContent = text;
  }

  return { element: row, update };
}
