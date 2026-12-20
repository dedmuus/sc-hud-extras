// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { createSparkline, type Sparkline } from "./sparkline";
import type { FrameSource } from "../../stores/frame-source";

export interface GaugeOpts {
  telemetryPath?: string;
}

export function createGauge(label: string, opts?: GaugeOpts, frameSource?: FrameSource): {
  element: HTMLElement;
  update(value: number, displayValue?: string): void;
} {
  const container = document.createElement("div");
  container.className = "gauge-container";

  const row = document.createElement("div");
  row.className = "gauge-row";

  const labelSpan = document.createElement("span");
  labelSpan.className = "gauge-label";
  labelSpan.textContent = label;

  const track = document.createElement("div");
  track.className = "gauge-track";

  const fill = document.createElement("div");
  fill.className = "gauge-fill";
  track.appendChild(fill);

  const valueSpan = document.createElement("span");
  valueSpan.className = "gauge-value";
  valueSpan.textContent = "0.00";

  row.appendChild(labelSpan);
  row.appendChild(track);
  row.appendChild(valueSpan);

  let sparkline: Sparkline | null = null;

  if (opts?.telemetryPath) {
    const btn = document.createElement("button");
    btn.className = "gauge-chart-btn";
    btn.innerHTML = `<svg width="12" height="12" viewBox="0 0 12 12" fill="none" xmlns="http://www.w3.org/2000/svg"><rect x="1" y="6" width="2" height="5" rx="0.5" fill="currentColor"/><rect x="5" y="3" width="2" height="8" rx="0.5" fill="currentColor"/><rect x="9" y="1" width="2" height="10" rx="0.5" fill="currentColor"/></svg>`;
    btn.title = "Toggle sparkline";

    sparkline = createSparkline(opts.telemetryPath, frameSource!);

    btn.addEventListener("click", () => {
      sparkline!.toggle();
      btn.classList.toggle("active", sparkline!.isOpen());
    });

    row.appendChild(btn);
    container.appendChild(row);
    container.appendChild(sparkline.element);
  } else {
    container.appendChild(row);
  }

  function update(value: number, displayValue?: string): void {
    const clamped = Math.min(Math.max(value, 0), 1);
    const pct = clamped * 100;
    fill.style.width = pct + "%";

    // Hue interpolation: 120 (green) -> 60 (yellow) -> 0 (red)
    const hue = (1 - clamped) * 120;
    fill.style.background = `hsl(${hue}, 80%, 50%)`;

    valueSpan.textContent = displayValue ?? value.toFixed(2);
  }

  return { element: container, update };
}
