// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { colors } from "../theme";

/**
 * Shared metadata for game events — labels, colors, and 24x24 stroke icons.
 * Used by the notification toasts and the Event Log so they stay consistent.
 */

const EVENT_LABELS: Record<string, string> = {
  actor_spawn: "spawn",
  actor_dead: "dead",
  actor_enter_seat: "enter seat",
  actor_leave_seat: "leave seat",
  actor_respawn: "respawn",
  actor_downed: "downed",
};

const EVENT_COLORS: Record<string, string> = {
  actor_spawn: colors.nominal,
  actor_dead: colors.warning,
  actor_enter_seat: colors.info,
  actor_leave_seat: "#6e7681",
  actor_respawn: colors.nominal,
  actor_downed: colors.warning,
};

// fill:none, stroke:currentColor line icons — match the nav/panel iconography.
const ICONS: Record<string, string> = {
  actor_spawn: `<circle cx="12" cy="12" r="8"/><path d="M12 8v8"/><path d="M8 12h8"/>`,
  actor_dead: `<path d="M12 3a7 7 0 0 0-4 12.7V18a1 1 0 0 0 1 1h6a1 1 0 0 0 1-1v-2.3A7 7 0 0 0 12 3z"/><circle cx="9.5" cy="11" r="1.1"/><circle cx="14.5" cy="11" r="1.1"/>`,
  actor_enter_seat: `<path d="M5 20h14"/><path d="M12 4v10"/><path d="M8 10l4 4 4-4"/>`,
  actor_leave_seat: `<path d="M5 20h14"/><path d="M12 14V4"/><path d="M8 8l4-4 4 4"/>`,
  actor_respawn: `<path d="M21 12a9 9 0 1 1-2.64-6.36"/><path d="M21 3v6h-6"/>`,
  actor_downed: `<path d="M12 3 2.5 20h19L12 3z"/><path d="M12 10v4"/><path d="M12 17h.01"/>`,
  _default: `<circle cx="12" cy="12" r="8"/>`,
};

export function labelFor(type: string): string {
  return EVENT_LABELS[type] ?? type.replace(/^actor_/, "").replace(/_/g, " ");
}

export function colorFor(type: string): string {
  if (EVENT_COLORS[type]) return EVENT_COLORS[type];
  let hash = 0;
  for (let i = 0; i < type.length; i++) hash = (hash * 31 + type.charCodeAt(i)) | 0;
  return `hsl(${(hash >>> 0) % 360}, 55%, 50%)`;
}

export function iconFor(type: string): string {
  return ICONS[type] ?? ICONS._default;
}

function pad2(n: number): string {
  return n < 10 ? "0" + n : "" + n;
}

export function clockStr(d: Date): string {
  return `${pad2(d.getHours())}:${pad2(d.getMinutes())}:${pad2(d.getSeconds())}`;
}
