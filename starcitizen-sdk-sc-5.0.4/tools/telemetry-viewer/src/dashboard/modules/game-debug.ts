// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { createPanel, type PanelHandle, type PanelCallbacks } from "../panel";
import type { TelemetryFrame } from "../../types";
import type { FrameSource } from "../../stores/frame-source";
import { makeReading, setValueWithUnits, type ValuePart } from "../widgets/reading";
import { fieldBare, fieldText, setFieldValue } from "../../fields";
import { createChip } from "../widgets/chip";
import { fitCanvasDPR } from "../widgets/hidpi";
import { colors, alpha } from "../../theme";

/**
 * Client, network, and server statistics from the game's debug display info.
 * The game sends them only while server.game.telemetry.debug.displayinfo is on, and refreshes them about once per second.
 * The FPS history and the LOW warning follow the StarDeck Game key (sc-streamdeck keys/game.rs):
 * under 30 FPS for 3 seconds reads LOW.
 */

const HISTORY_MS = 60_000;
const LOW_FPS = 30;
const LOW_MS = 3_000;
const SPARK_H = 44;

/** FPS samples over the last minute, one per second, with the time the frame rate went low. */
class FpsHistory {
  samples: { time: number; fps: number }[] = [];
  private lowSince: number | null = null;

  add(fps: number, now: number): void {
    const last = this.samples[this.samples.length - 1];
    // The game refreshes the statistics about once per second, and the viewer sees each value many times.
    if (!last || now - last.time >= 1000) this.samples.push({ time: now, fps });
    while (this.samples.length > 0 && now - this.samples[0].time > HISTORY_MS) this.samples.shift();
    this.lowSince = fps < LOW_FPS ? (this.lowSince ?? now) : null;
  }

  clear(): void {
    this.samples = [];
    this.lowSince = null;
  }

  isLow(now: number): boolean {
    return this.lowSince != null && now - this.lowSince >= LOW_MS;
  }
}

function drawSparkline(canvas: HTMLCanvasElement, ctx: CanvasRenderingContext2D, history: FpsHistory, low: boolean): void {
  const w = Math.max(canvas.getBoundingClientRect().width, 80) | 0;
  const h = SPARK_H;
  fitCanvasDPR(canvas, ctx, w, h);
  ctx.clearRect(0, 0, w, h);
  ctx.fillStyle = colors.glass;
  ctx.fillRect(0, 0, w, h);

  const samples = history.samples;
  if (samples.length < 2) return;
  const max = Math.max(...samples.map((s) => s.fps), LOW_FPS + 10);
  const y = (fps: number) => h - 3 - (fps / max) * (h - 6);

  // The 30 FPS line.
  ctx.strokeStyle = alpha(colors.warning, 0.35);
  ctx.setLineDash([3, 3]);
  ctx.beginPath();
  ctx.moveTo(0, y(LOW_FPS));
  ctx.lineTo(w, y(LOW_FPS));
  ctx.stroke();
  ctx.setLineDash([]);

  const newest = samples[samples.length - 1].time;
  ctx.strokeStyle = low ? colors.warning : colors.accent;
  ctx.lineWidth = 1.5;
  ctx.beginPath();
  samples.forEach((s, i) => {
    const x = w - ((newest - s.time) / HISTORY_MS) * w;
    if (i === 0) ctx.moveTo(x, y(s.fps));
    else ctx.lineTo(x, y(s.fps));
  });
  ctx.stroke();
}

const NONE = "---";

function formatRate(bitsPerSecond: number): ValuePart[] {
  if (bitsPerSecond >= 1e6) return [`${(bitsPerSecond / 1e6).toFixed(2)} `, { unit: "Mbit/s" }];
  if (bitsPerSecond >= 1e3) return [`${(bitsPerSecond / 1e3).toFixed(1)} `, { unit: "kbit/s" }];
  return [`${bitsPerSecond} `, { unit: "bit/s" }];
}

// The universe clock runs far ahead of the real date, so show the full UTC date and time.
function formatUniverseTime(unixMs: number): string {
  if (unixMs <= 0) return NONE;
  const iso = new Date(unixMs).toISOString();
  return `${iso.slice(0, 10)} ${iso.slice(11, 19)}`;
}

/** A row of compact readings: the panel has many values, so each one is shorter than a standard reading. */
function row(...readings: { cell: HTMLElement }[]): HTMLElement {
  const el = document.createElement("div");
  el.className = "reading-pair reading-pair--compact";
  for (const reading of readings) el.appendChild(reading.cell);
  return el;
}

export function createGameDebugModule(frameSource: FrameSource, callbacks?: PanelCallbacks): PanelHandle {
  const chipRow = document.createElement("div");
  chipRow.className = "boost-status-row";
  const perfChip = createChip("PERF");
  chipRow.appendChild(perfChip.element);

  const spark = document.createElement("canvas");
  spark.className = "fps-sparkline";
  spark.style.height = `${SPARK_H}px`;
  const sparkCtx = spark.getContext("2d")!;
  const history = new FpsHistory();
  const fpsMin = makeReading("MIN 60 S");
  const fpsMax = makeReading("MAX 60 S");
  const fpsAvg = makeReading("AVG 60 S");

  const fps = makeReading("FPS");
  const frameTime = makeReading("FRAME MS");
  const mainThread = makeReading("MAIN MS");
  const renderThread = makeReading("RENDER MS");
  const gpu = makeReading("GPU MS");
  const vram = makeReading("VRAM MB USED / BUDGET");
  const ping = makeReading("PING MS");
  const loss = makeReading("LOSS");
  const netIn = makeReading("NET IN");
  const netOut = makeReading("NET OUT");
  const serverFps = makeReading("SERVER FPS");
  const hitches = makeReading("HITCHES");
  const serverFrame = makeReading("SERVER MS MIN / MAX");
  const shard = makeReading("SHARD");
  shard.value.classList.add("instr-reading-value--text");
  const universeTime = makeReading("UNIVERSE TIME UTC");
  universeTime.value.classList.add("instr-reading-value--text");

  const panel = createPanel(
    { id: "game-debug", title: "Game Debug Info", size: "sm", disabledOverlay: "DEBUG INFO OFF" },
    (_container: HTMLElement, frame: TelemetryFrame) => {
      const debug = frame.game.debug;
      if (!debug) {
        history.clear();
        panel.setDisabled(true);
        return;
      }
      panel.setDisabled(false);

      const now = Date.now();
      if (debug.fps > 0) history.add(debug.fps, now);
      const low = history.isLow(now);
      perfChip.set(low ? "warning" : "nominal", low ? "LOW" : "OK");
      fps.value.classList.toggle("countdown--critical", low);
      const values = history.samples.map((sample) => sample.fps);
      fpsMin.value.textContent = values.length ? Math.min(...values).toFixed(0) : NONE;
      fpsMax.value.textContent = values.length ? Math.max(...values).toFixed(0) : NONE;
      fpsAvg.value.textContent = values.length ? (values.reduce((a, b) => a + b, 0) / values.length).toFixed(0) : NONE;
      drawSparkline(spark, sparkCtx, history, low);

      // The labels carry the units, so these show the catalog text without them.
      fps.value.textContent = fieldBare(frame, "fps");
      frameTime.value.textContent = fieldBare(frame, "frame_ms");
      mainThread.value.textContent = fieldBare(frame, "main_ms");
      renderThread.value.textContent = fieldBare(frame, "render_ms");
      gpu.value.textContent = fieldBare(frame, "gpu_ms");
      // The budget has no catalog field.
      vram.value.textContent = debug.vram ? `${fieldBare(frame, "vram")} / ${debug.vram.budget_mb}` : NONE;

      const net = debug.network;
      const offlineHint = net ? "" : "Not connected to a game server";
      ping.value.textContent = fieldBare(frame, "ping");
      ping.value.title = offlineHint;
      setFieldValue(loss.value, frame, "packet_loss");
      setValueWithUnits(netIn.value, ...(net ? formatRate(net.bits_per_second_in) : [NONE]));
      setValueWithUnits(netOut.value, ...(net ? formatRate(net.bits_per_second_out) : [NONE]));

      const server = debug.server;
      serverFps.value.textContent = fieldBare(frame, "server_fps");
      hitches.value.textContent = server ? String(server.hitch_count) : NONE;
      serverFrame.value.textContent = server
        ? `${server.min_frame_time_ms.toFixed(1)} / ${server.max_frame_time_ms.toFixed(1)}`
        : NONE;
      serverFps.value.title = server ? "" : "The game server has not reported its statistics";

      // The id can arrive without a display name, so fall back to the id.
      shard.value.textContent = debug.shard_name || debug.shard_id || NONE;
      shard.value.title = debug.shard_id ?? "";

      universeTime.value.textContent = formatUniverseTime(debug.universe_time_unix_ms);
    },
    frameSource,
    callbacks,
  );

  panel.content.appendChild(chipRow);
  panel.content.appendChild(row(fps, frameTime, gpu));
  panel.content.appendChild(spark);
  panel.content.appendChild(row(fpsMin, fpsAvg, fpsMax));
  panel.content.appendChild(row(mainThread, renderThread, vram));
  panel.content.appendChild(row(ping, loss, netIn, netOut));
  panel.content.appendChild(row(serverFps, hitches, serverFrame));
  panel.content.appendChild(row(shard, universeTime));

  return panel;
}
