// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import type { TelemetryFrame } from "../types";
import type { ConnectionStatus, HistoryView } from "./telemetry";

export type FrameCallback = (frame: TelemetryFrame) => void;
export type StatusCallback = (status: ConnectionStatus) => void;

export interface FrameSource {
  onFrame(fn: FrameCallback): () => void;
  onStatus(fn: StatusCallback): () => void;
  getLatestFrame(): TelemetryFrame | null;
  getHistoryView(): HistoryView;
}
