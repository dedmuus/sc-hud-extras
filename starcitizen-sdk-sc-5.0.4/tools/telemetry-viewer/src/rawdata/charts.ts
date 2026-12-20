// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import uPlot from "uplot";
import "uplot/dist/uPlot.min.css";
import { telemetryStore, type TimestampedFrame, type HistoryView } from "../stores/telemetry";
import { getValueByPath } from "./tree";
import { colors, alpha, fontMono } from "../theme";

const HISTORY_SIZE = 900;

// Shared timestamp cache updated each RAF frame; used by the axis values callback.
let cachedNowSec = 0;

type RemovePinCallback = (path: string) => void;

interface ChartEntry {
  path: string;
  container: HTMLElement;
  titleEl: HTMLElement;
  currentEl: HTMLElement;
  minEl: HTMLElement;
  maxEl: HTMLElement;
  plotWrap: HTMLElement;
  plot: uPlot | null;
  resizeObserver: ResizeObserver;
  outTimes: Float64Array;
  outValues: Float64Array;
  runningMin: number;
  runningMax: number;
}

export function extractSeries(
  history: TimestampedFrame[],
  path: string,
): [number[], number[]] {
  const times: number[] = [];
  const values: number[] = [];

  for (const entry of history) {
    if (!entry || !entry.frame) continue;
    const val = getValueByPath(entry.frame, path);
    if (typeof val === "number") {
      times.push(entry.time / 1000); // Convert ms to seconds for uPlot
      values.push(val);
    }
  }

  return [times, values];
}

export function extractSeriesInto(
  view: HistoryView,
  path: string,
  outTimes: Float64Array,
  outValues: Float64Array,
): number {
  let count = 0;
  for (let i = 0; i < view.length; i++) {
    const entry = view.buffer[(view.writePos + i) % view.buffer.length];
    if (!entry || !entry.frame) continue;
    const val = getValueByPath(entry.frame, path);
    if (typeof val === "number") {
      outTimes[count] = entry.time / 1000;
      outValues[count] = val;
      count++;
    }
  }
  return count;
}

export function createChartOpts(width: number): uPlot.Options {
  return {
    width: Math.max(width, 100),
    height: 120,
    cursor: {
      show: true,
      drag: { x: false, y: false },
    },
    select: {
      show: false,
      left: 0,
      top: 0,
      width: 0,
      height: 0,
    },
    legend: {
      show: false,
    },
    axes: [
      {
        stroke: colors.textMuted,
        grid: { stroke: alpha(colors.textSecondary, 0.06), width: 1 },
        ticks: { stroke: alpha(colors.textSecondary, 0.10), width: 1 },
        font: `10px ${fontMono}`,
        values: (_self: uPlot, splits: number[]) => {
          if (splits.length === 0) return [];
          return splits.map((v) => {
            const ago = cachedNowSec - v;
            return "-" + ago.toFixed(0) + "s";
          });
        },
      },
      {
        stroke: colors.textMuted,
        grid: { stroke: alpha(colors.textSecondary, 0.06), width: 1 },
        ticks: { stroke: alpha(colors.textSecondary, 0.10), width: 1 },
        font: `10px ${fontMono}`,
        size: 50,
      },
    ],
    series: [
      {}, // x-axis series (time)
      {
        stroke: colors.accent,
        width: 1.5,
        fill: alpha(colors.accent, 0.06),
      },
    ],
    scales: {
      x: {
        time: false,
      },
    },
  };
}

export function createChartPane(): {
  element: HTMLElement;
  updatePins(pinned: string[]): void;
  setRemovePinCallback(fn: RemovePinCallback): void;
} {
  const container = document.createElement("div");
  container.className = "chart-pane";

  const charts = new Map<string, ChartEntry>();
  let removePinCallback: RemovePinCallback | null = null;
  let rafId: number | null = null;
  let isVisible = true;
  let loopRunning = false;

  function startLoop(): void {
    if (loopRunning) return;
    loopRunning = true;
    rafId = requestAnimationFrame(updateCharts);
  }

  function stopLoop(): void {
    loopRunning = false;
    if (rafId !== null) {
      cancelAnimationFrame(rafId);
      rafId = null;
    }
  }

  function createChartContainer(path: string): ChartEntry {
    const chartContainer = document.createElement("div");
    chartContainer.className = "chart-container";

    // Header row
    const header = document.createElement("div");
    header.className = "chart-header";

    const titleEl = document.createElement("span");
    titleEl.className = "chart-title";
    titleEl.textContent = path;

    const removeBtn = document.createElement("button");
    removeBtn.className = "chart-remove-btn";
    removeBtn.textContent = "\u00D7"; // x symbol
    removeBtn.title = "Remove chart";
    removeBtn.addEventListener("click", () => {
      if (removePinCallback) {
        removePinCallback(path);
      }
    });

    header.appendChild(titleEl);
    header.appendChild(removeBtn);

    // Stats row
    const stats = document.createElement("div");
    stats.className = "chart-stats";

    const currentEl = document.createElement("span");
    currentEl.textContent = "cur: --";

    const minEl = document.createElement("span");
    minEl.textContent = "min: --";

    const maxEl = document.createElement("span");
    maxEl.textContent = "max: --";

    stats.appendChild(currentEl);
    stats.appendChild(minEl);
    stats.appendChild(maxEl);

    // Plot wrapper
    const plotWrap = document.createElement("div");
    plotWrap.className = "chart-plot-wrap";

    chartContainer.appendChild(header);
    chartContainer.appendChild(stats);
    chartContainer.appendChild(plotWrap);

    container.appendChild(chartContainer);

    // Create uPlot instance
    const width = plotWrap.clientWidth || 300;
    const opts = createChartOpts(width);
    const data: uPlot.AlignedData = [[], []];
    const plot = new uPlot(opts, data, plotWrap);

    // ResizeObserver for responsive width
    const resizeObserver = new ResizeObserver((entries) => {
      for (const entry of entries) {
        const newWidth = entry.contentRect.width;
        if (newWidth > 0 && plot) {
          plot.setSize({ width: Math.floor(newWidth), height: 120 });
        }
      }
    });
    resizeObserver.observe(plotWrap);

    const chartEntry: ChartEntry = {
      path,
      container: chartContainer,
      titleEl,
      currentEl,
      minEl,
      maxEl,
      plotWrap,
      plot,
      resizeObserver,
      outTimes: new Float64Array(HISTORY_SIZE),
      outValues: new Float64Array(HISTORY_SIZE),
      runningMin: Infinity,
      runningMax: -Infinity,
    };

    return chartEntry;
  }

  function destroyChart(entry: ChartEntry): void {
    entry.resizeObserver.disconnect();
    if (entry.plot) {
      entry.plot.destroy();
      entry.plot = null;
    }
    entry.container.remove();
  }

  function updateCharts(): void {
    if (!isVisible) {
      if (loopRunning) rafId = requestAnimationFrame(updateCharts);
      return;
    }

    cachedNowSec = Date.now() / 1000;
    const view = telemetryStore.getHistoryView();

    for (const [path, entry] of charts) {
      if (!entry.plot) continue;
      const count = extractSeriesInto(view, path, entry.outTimes, entry.outValues);
      if (count > 0) {
        const times = entry.outTimes.subarray(0, count);
        const values = entry.outValues.subarray(0, count);
        const current = values[count - 1];

        // Recompute min/max from typed array subview (no allocation)
        let min = values[0];
        let max = values[0];
        for (let j = 1; j < count; j++) {
          if (values[j] < min) min = values[j];
          if (values[j] > max) max = values[j];
        }
        entry.currentEl.textContent = "cur: " + formatStat(current);
        entry.minEl.textContent = "min: " + formatStat(min);
        entry.maxEl.textContent = "max: " + formatStat(max);
        entry.plot.setData([times, values]);
      }
    }

    if (loopRunning) rafId = requestAnimationFrame(updateCharts);
  }

  function formatStat(val: number): string {
    if (Number.isInteger(val)) return val.toString();
    return val.toFixed(3);
  }

  // Visibility tracking using IntersectionObserver
  const visibilityObserver = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        isVisible = entry.isIntersecting;
      }
    },
    { threshold: 0 },
  );
  visibilityObserver.observe(container);

  return {
    element: container,

    updatePins(pinned: string[]): void {
      const pinnedSet = new Set(pinned);

      // Remove charts that are no longer pinned
      for (const [path, entry] of charts) {
        if (!pinnedSet.has(path)) {
          destroyChart(entry);
          charts.delete(path);
        }
      }

      // Add charts for newly pinned fields
      for (const path of pinned) {
        if (!charts.has(path)) {
          const entry = createChartContainer(path);
          charts.set(path, entry);
        }
      }

      if (charts.size > 0) startLoop();
      else stopLoop();
    },

    setRemovePinCallback(fn: RemovePinCallback): void {
      removePinCallback = fn;
    },
  };
}
