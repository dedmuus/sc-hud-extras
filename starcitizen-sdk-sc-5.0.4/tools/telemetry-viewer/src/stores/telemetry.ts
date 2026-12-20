// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import type { TelemetryFrame } from "../types";
import { AUTH_RETRY_DELAY_MS } from "../constants";

export interface TimestampedFrame {
  time: number;
  frame: TelemetryFrame;
}

/** Why the connection ended. "unauthenticated": the game rejected the passphrase. */
export type DisconnectReason = "closed" | "error" | "unauthenticated";

/** Payload of the telemetry-disconnected event (Rust `JsStreamEnd`). */
interface StreamEnd {
  reason: DisconnectReason;
  message: string | null;
}

export type ConnectionStatus =
  | { state: "disconnected"; reason?: DisconnectReason }
  | { state: "connecting"; address: string }
  | { state: "connected"; address: string };

type FrameCallback = (frame: TelemetryFrame) => void;
type StatusCallback = (status: ConnectionStatus) => void;

const HISTORY_SIZE = 900; // 30 seconds at 30 Hz

export interface HistoryView {
  readonly buffer: readonly (TimestampedFrame | undefined)[];
  readonly writePos: number;
  readonly length: number;
}

class TelemetryStore {
  private latestFrame: TelemetryFrame | null = null;
  private history: TimestampedFrame[] = [];
  status: ConnectionStatus = { state: "disconnected" };

  private historyIndex = 0;
  private historyFull = false;
  private _historyView: HistoryView | null = null;
  private frameListeners: Set<FrameCallback> = new Set();
  private statusListeners: Set<StatusCallback> = new Set();
  private unlisteners: UnlistenFn[] = [];
  private polling = false;
  // When the game last rejected the passphrase.
  private authFailedAt = 0;

  async init(): Promise<void> {
    this.history = new Array(HISTORY_SIZE);
    this.historyIndex = 0;
    this.historyFull = false;

    // Connected/disconnected use app.emit() (rare, one-shot events — safe)
    const unlistenConnected = await listen<string>("telemetry-connected", (event) => {
      this.setStatus({ state: "connected", address: event.payload });
      this.startPolling();
    });

    const unlistenDisconnected = await listen<StreamEnd>("telemetry-disconnected", (event) => {
      if (event.payload.reason === "unauthenticated") {
        this.reportUnauthenticated();
        return;
      }
      this.stopPolling();
      this.setStatus({ state: "disconnected", reason: event.payload.reason });
      this.latestFrame = null;
    });

    this.unlisteners.push(unlistenConnected, unlistenDisconnected);
  }

  /**
   * Poll for frames using requestAnimationFrame + invoke("get_latest_frame").
   * This keeps the browser's event loop in control — RAF only fires when the
   * browser is ready to render, so rendering and user interaction never starve.
   * This replaces the previous app.emit("telemetry-frame") push model which
   * caused WebView2's ExecuteScriptAsync queue to block RAF and rendering.
   */
  private startPolling(): void {
    if (this.polling) return;
    this.polling = true;

    const poll = () => {
      if (!this.polling) return;

      invoke<TelemetryFrame | null>("get_latest_frame")
        .then((frame) => {
          if (frame) {
            // Frame validation — skip malformed frames
            if (!frame.vehicle || !frame.actor || !frame.events || !frame.force_feedback) {
              console.warn("[telemetry] skipping malformed frame:", Object.keys(frame));
              if (this.polling) requestAnimationFrame(poll);
              return;
            }
            this.latestFrame = frame;
            this.history[this.historyIndex] = { time: Date.now(), frame };
            this.historyIndex = (this.historyIndex + 1) % HISTORY_SIZE;
            if (this.historyIndex === 0) this.historyFull = true;

            for (const fn of this.frameListeners) {
              try {
                fn(frame);
              } catch (err) {
                console.error("[telemetry] listener threw:", err);
              }
            }
          }
          if (this.polling) requestAnimationFrame(poll);
        })
        .catch((err) => {
          console.error("[telemetry] poll error:", err);
          if (this.polling) requestAnimationFrame(poll);
        });
    };
    requestAnimationFrame(poll);
  }

  private stopPolling(): void {
    this.polling = false;
  }

  async connect(address: string, passphrase: string): Promise<void> {
    this.setStatus({ state: "connecting", address });
    // After 5 wrong passphrases in one second, the game rejects every call for the rest of that second.
    const wait = this.authFailedAt + AUTH_RETRY_DELAY_MS - Date.now();
    if (wait > 0) await new Promise((resolve) => window.setTimeout(resolve, wait));
    try {
      await invoke("connect", { address, passphrase });
    } catch (err) {
      this.setStatus({ state: "disconnected" });
      throw err;
    }
  }

  /**
   * Call when the game answers UNAUTHENTICATED. The game also sends it to every open stream when the player
   * makes a new passphrase. Closes the connection and waits for the player to enter a passphrase:
   * never retry with the same one.
   */
  reportUnauthenticated(): void {
    // The stream and a unary call can both fail for the same passphrase.
    if (this.status.state === "disconnected") return;
    this.authFailedAt = Date.now();
    this.stopPolling();
    this.latestFrame = null;
    this.setStatus({ state: "disconnected", reason: "unauthenticated" });
    // Drop the connection, so that no other call sends the rejected passphrase.
    invoke("disconnect").catch((err: unknown) => console.error("[telemetry] disconnect failed:", err));
  }

  async disconnect(): Promise<void> {
    this.stopPolling();
    await invoke("disconnect");
    this.setStatus({ state: "disconnected" });
    this.latestFrame = null;
  }

  private getOrCreateHistoryView(): HistoryView {
    if (!this._historyView) {
      const store = this;
      this._historyView = {
        buffer: this.history,
        get writePos() { return store.historyFull ? store.historyIndex : 0; },
        get length() { return store.historyFull ? HISTORY_SIZE : store.historyIndex; },
      };
    }
    return this._historyView;
  }

  getLatestFrame(): TelemetryFrame | null {
    return this.latestFrame;
  }

  getHistoryLength(): number {
    return this.historyFull ? HISTORY_SIZE : this.historyIndex;
  }

  getHistoryView(): HistoryView {
    return this.getOrCreateHistoryView();
  }

  onFrame(fn: FrameCallback): () => void {
    this.frameListeners.add(fn);
    return () => {
      this.frameListeners.delete(fn);
    };
  }

  onStatus(fn: StatusCallback): () => void {
    this.statusListeners.add(fn);
    return () => {
      this.statusListeners.delete(fn);
    };
  }

  /** @deprecated Use getHistoryView() + extractSeriesInto() instead. */
  getOrderedHistory(): TimestampedFrame[] {
    if (!this.historyFull) {
      return this.history.slice(0, this.historyIndex);
    }
    return [
      ...this.history.slice(this.historyIndex),
      ...this.history.slice(0, this.historyIndex),
    ];
  }

  private setStatus(status: ConnectionStatus): void {
    this.status = status;
    for (const fn of this.statusListeners) {
      try {
        fn(status);
      } catch (err) {
        console.error("[telemetry] statusListener threw:", err);
      }
    }
  }
}

export const telemetryStore = new TelemetryStore();

export type { FrameSource, FrameCallback, StatusCallback } from "./frame-source";
