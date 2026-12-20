// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import uPlot from "uplot";
import { createPanel, type PanelHandle, type PanelCallbacks } from "../panel";
import { createGauge } from "../widgets/gauge";
import { extractSeriesInto, createChartOpts } from "../../rawdata/charts";
import { telemetryStore } from "../../stores/telemetry";
import type { HistoryView } from "../../stores/telemetry";
import { getValueByPath } from "../../rawdata/tree";
import type { TelemetryFrame } from "../../types";
import { fieldText } from "../../fields";
import type { FrameSource } from "../../stores/frame-source";

interface ForceFeedbackChannel {
  label: string;
  key: string;
  /** Catalog field id that formats the value text. */
  field: string;
  telemetryPath: string;
}

const CHANNELS: ForceFeedbackChannel[] = [
  { label: "Pitch Resist", key: "angular.x.resistance", field: "ff_ang_x_res", telemetryPath: "force_feedback.angular.x.resistance" },
  { label: "Pitch Damp", key: "angular.x.damping", field: "ff_ang_x_damp", telemetryPath: "force_feedback.angular.x.damping" },
  { label: "Roll Resist", key: "angular.y.resistance", field: "ff_ang_y_res", telemetryPath: "force_feedback.angular.y.resistance" },
  { label: "Roll Damp", key: "angular.y.damping", field: "ff_ang_y_damp", telemetryPath: "force_feedback.angular.y.damping" },
  { label: "Yaw Resist", key: "angular.z.resistance", field: "ff_ang_z_res", telemetryPath: "force_feedback.angular.z.resistance" },
  { label: "Yaw Damp", key: "angular.z.damping", field: "ff_ang_z_damp", telemetryPath: "force_feedback.angular.z.damping" },
  { label: "Lateral Resist", key: "linear.x.resistance", field: "ff_lin_x_res", telemetryPath: "force_feedback.linear.x.resistance" },
  { label: "Lateral Damp", key: "linear.x.damping", field: "ff_lin_x_damp", telemetryPath: "force_feedback.linear.x.damping" },
  { label: "Long. Resist", key: "linear.y.resistance", field: "ff_lin_y_res", telemetryPath: "force_feedback.linear.y.resistance" },
  { label: "Long. Damp", key: "linear.y.damping", field: "ff_lin_y_damp", telemetryPath: "force_feedback.linear.y.damping" },
  { label: "Vert. Resist", key: "linear.z.resistance", field: "ff_lin_z_res", telemetryPath: "force_feedback.linear.z.resistance" },
  { label: "Vert. Damp", key: "linear.z.damping", field: "ff_lin_z_damp", telemetryPath: "force_feedback.linear.z.damping" },
  { label: "Gunfire", key: "gunfire", field: "ff_gunfire", telemetryPath: "force_feedback.gunfire" },
  { label: "Stick Shaker", key: "stick_shaker", field: "ff_stick_shaker", telemetryPath: "force_feedback.stick_shaker" },
];

const FS_CHART_HEIGHT = 160;

interface FsTile {
  valueEl: HTMLElement;
  plotWrap: HTMLElement;
  plot: uPlot | null;
  resizeObserver: ResizeObserver | null;
  field: string;
  telemetryPath: string;
  outTimes: Float64Array;
  outValues: Float64Array;
}

export function createForceFeedbackModule(frameSource: FrameSource, callbacks?: PanelCallbacks): PanelHandle {
  let fsOverlay: HTMLElement | null = null;
  let fsTiles: FsTile[] = [];
  let fsRafId: number | null = null;
  let fsEscHandler: ((e: KeyboardEvent) => void) | null = null;

  function openFullscreen(): void {
    if (fsOverlay) return;

    const overlay = document.createElement("div");
    overlay.className = "vib-fullscreen";

    // Header
    const header = document.createElement("div");
    header.className = "vib-fs-header";

    const title = document.createElement("span");
    title.className = "panel-title";
    title.textContent = "FORCE FEEDBACK";
    header.appendChild(title);

    const closeBtn = document.createElement("button");
    closeBtn.className = "vib-fs-close";
    closeBtn.textContent = "\u2715";
    closeBtn.addEventListener("click", closeFullscreen);
    header.appendChild(closeBtn);

    overlay.appendChild(header);

    // Grid
    const grid = document.createElement("div");
    grid.className = "vib-fs-grid";

    const HISTORY_SIZE = 900;
    for (const ch of CHANNELS) {
      const tile = document.createElement("div");
      tile.className = "vib-fs-tile";

      const tileHeader = document.createElement("div");
      tileHeader.className = "vib-fs-tile-header";

      const label = document.createElement("span");
      label.className = "vib-fs-tile-label";
      label.textContent = ch.label;

      const value = document.createElement("span");
      value.className = "vib-fs-tile-value";
      value.textContent = "--";

      tileHeader.appendChild(label);
      tileHeader.appendChild(value);

      const plotWrap = document.createElement("div");
      plotWrap.className = "vib-fs-tile-plot";

      tile.appendChild(tileHeader);
      tile.appendChild(plotWrap);
      grid.appendChild(tile);

      const tileEntry: FsTile = {
        valueEl: value,
        plotWrap,
        plot: null,
        resizeObserver: null,
        field: ch.field,
        telemetryPath: ch.telemetryPath,
        outTimes: new Float64Array(HISTORY_SIZE),
        outValues: new Float64Array(HISTORY_SIZE),
      };
      fsTiles.push(tileEntry);
    }

    overlay.appendChild(grid);
    document.body.appendChild(overlay);
    fsOverlay = overlay;

    // Now that elements are in the DOM, create uPlot instances
    for (const tile of fsTiles) {
      const width = tile.plotWrap.clientWidth || 300;
      const opts = createChartOpts(width);
      opts.height = FS_CHART_HEIGHT;
      const plot = new uPlot(opts, [[], []], tile.plotWrap);
      tile.plot = plot;

      const ro = new ResizeObserver((entries) => {
        for (const entry of entries) {
          const w = entry.contentRect.width;
          if (w > 0 && plot) {
            plot.setSize({ width: Math.floor(w), height: FS_CHART_HEIGHT });
          }
        }
      });
      ro.observe(tile.plotWrap);
      tile.resizeObserver = ro;
    }

    // RAF update loop
    function updateLoop(): void {
      const view: HistoryView = telemetryStore.getHistoryView();
      for (const tile of fsTiles) {
        const count = extractSeriesInto(view, tile.telemetryPath, tile.outTimes, tile.outValues);
        if (count > 0) {
          if (tile.plot) tile.plot.setData([tile.outTimes.subarray(0, count), tile.outValues.subarray(0, count)]);
          const current = tile.outValues[count - 1];
          // The chart plots the history; the text is the catalog text of the newest frame.
          const latest = telemetryStore.getLatestFrame();
          tile.valueEl.textContent = latest ? fieldText(latest, tile.field) : current.toFixed(2);
        }
      }
      fsRafId = requestAnimationFrame(updateLoop);
    }
    fsRafId = requestAnimationFrame(updateLoop);

    // Escape key handler
    fsEscHandler = (e: KeyboardEvent) => {
      if (e.key === "Escape") closeFullscreen();
    };
    document.addEventListener("keydown", fsEscHandler);
  }

  function closeFullscreen(): void {
    if (fsRafId !== null) {
      cancelAnimationFrame(fsRafId);
      fsRafId = null;
    }

    for (const tile of fsTiles) {
      if (tile.resizeObserver) tile.resizeObserver.disconnect();
      if (tile.plot) tile.plot.destroy();
    }
    fsTiles = [];

    if (fsEscHandler) {
      document.removeEventListener("keydown", fsEscHandler);
      fsEscHandler = null;
    }

    if (fsOverlay) {
      fsOverlay.remove();
      fsOverlay = null;
    }
  }

  const gauges = CHANNELS.map((ch) =>
    createGauge(ch.label, { telemetryPath: ch.telemetryPath }, frameSource)
  );

  const panel = createPanel(
    { id: "force-feedback", title: "Force Feedback", size: "lg" },
    (_container: HTMLElement, frame: TelemetryFrame) => {
      for (let i = 0; i < CHANNELS.length; i++) {
        const value = getValueByPath(frame.force_feedback, CHANNELS[i].key);
        gauges[i].update(typeof value === "number" ? value : 0, fieldText(frame, CHANNELS[i].field));
      }
    },
    frameSource,
    callbacks,
  );

  for (const gauge of gauges) {
    panel.content.appendChild(gauge.element);
  }

  // Add expand button to panel header, grouped with the collapse toggle
  const header = panel.header;
  const toggle = header.querySelector(".panel-toggle");
  if (toggle) {
    const btnGroup = document.createElement("div");
    btnGroup.className = "panel-header-actions";

    const expandBtn = document.createElement("button");
    expandBtn.className = "panel-expand-btn";
    expandBtn.title = "Fullscreen force feedback charts";
    expandBtn.innerHTML = `<svg width="14" height="14" viewBox="0 0 14 14" fill="none" xmlns="http://www.w3.org/2000/svg"><path d="M1 5V1h4M9 1h4v4M13 9v4H9M5 13H1V9" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
    expandBtn.addEventListener("click", openFullscreen);

    btnGroup.appendChild(expandBtn);
    // Move existing toggle into the group
    btnGroup.appendChild(toggle);
    header.appendChild(btnGroup);
  }

  const originalDestroy = panel.destroy;
  panel.destroy = () => {
    closeFullscreen();
    originalDestroy();
  };

  return panel;
}
