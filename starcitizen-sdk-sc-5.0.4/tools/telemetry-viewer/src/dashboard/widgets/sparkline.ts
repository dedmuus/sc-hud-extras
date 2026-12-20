// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import uPlot from "uplot";
import type { FrameSource } from "../../stores/frame-source";
import { extractSeriesInto } from "../../rawdata/charts";
import { colors, alpha } from "../../theme";

export interface Sparkline {
  element: HTMLElement;
  toggle(): void;
  isOpen(): boolean;
  destroy(): void;
}

export function createSparkline(telemetryPath: string, frameSource: FrameSource): Sparkline {
  const wrapper = document.createElement("div");
  wrapper.className = "sparkline-wrap";
  wrapper.style.display = "none";

  let plot: uPlot | null = null;
  let rafId: number | null = null;
  let open = false;

  const HISTORY_SIZE = 900;
  const outTimes = new Float64Array(HISTORY_SIZE);
  const outValues = new Float64Array(HISTORY_SIZE);

  let isVisible = false;
  const visObs = new IntersectionObserver((entries) => {
    isVisible = entries[0]?.isIntersecting ?? false;
  }, { threshold: 0 });
  visObs.observe(wrapper);

  function tick(): void {
    if (!open || !plot) return;
    if (isVisible) {
      const view = frameSource.getHistoryView();
      const count = extractSeriesInto(view, telemetryPath, outTimes, outValues);
      if (count > 0) {
        plot.setData([outTimes.subarray(0, count), outValues.subarray(0, count)]);
      }
    }
    rafId = requestAnimationFrame(tick);
  }

  function initPlot(): void {
    if (plot) return;
    const width = wrapper.clientWidth || 200;
    const opts: uPlot.Options = {
      width: Math.max(width, 80),
      height: 64,
      cursor: { show: false },
      select: { show: false, left: 0, top: 0, width: 0, height: 0 },
      legend: { show: false },
      axes: [
        { show: false },
        { show: false },
      ],
      series: [
        {},
        {
          stroke: colors.accent,
          width: 1,
          fill: alpha(colors.accent, 0.06),
        },
      ],
      scales: { x: { time: false } },
    };
    plot = new uPlot(opts, [[], []], wrapper);
  }

  function start(): void {
    wrapper.style.display = "block";
    // Defer uPlot creation until the container has dimensions
    requestAnimationFrame(() => {
      initPlot();
      tick();
    });
  }

  function stop(): void {
    wrapper.style.display = "none";
    if (rafId != null) {
      cancelAnimationFrame(rafId);
      rafId = null;
    }
  }

  return {
    element: wrapper,
    toggle(): void {
      open = !open;
      if (open) start();
      else stop();
    },
    isOpen(): boolean {
      return open;
    },
    destroy(): void {
      stop();
      visObs.disconnect();
      if (plot) {
        plot.destroy();
        plot = null;
      }
    },
  };
}
