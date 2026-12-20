// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { iconFor, labelFor, colorFor, clockStr } from "./dashboard/event-meta";
import type { FrameSource } from "./stores/frame-source";
import type { TelemetryFrame } from "./types";

/**
 * Event Log tab — full-height scrolling history of discrete game events.
 * Newest on top, capped scrollback, new rows flash on insert. This is the
 * detailed record; the bottom events bar handles the transient "it happened"
 * notification.
 */

const MAX_ROWS = 500;

export function initEventLog(container: HTMLElement, frameSource: FrameSource): void {
  const view = document.createElement("div");
  view.className = "eventlog-view";

  const list = document.createElement("div");
  list.className = "eventlog-list";

  const empty = document.createElement("div");
  empty.className = "event-log-empty";
  empty.textContent = "No events yet";
  list.appendChild(empty);

  view.appendChild(list);
  container.appendChild(view);

  function addRow(type: string, count: number): void {
    if (empty.parentElement) empty.remove();

    const row = document.createElement("div");
    row.className = "event-log-row event-log-row-new";
    row.style.setProperty("--event-color", colorFor(type));

    const time = document.createElement("span");
    time.className = "event-log-time";
    time.textContent = clockStr(new Date());

    const icon = document.createElement("span");
    icon.className = "event-log-icon";
    icon.innerHTML = `<svg viewBox="0 0 24 24">${iconFor(type)}</svg>`;
    icon.style.color = colorFor(type);

    const label = document.createElement("span");
    label.className = "event-log-label";
    label.textContent = labelFor(type);

    row.appendChild(time);
    row.appendChild(icon);
    row.appendChild(label);

    if (count > 1) {
      const countEl = document.createElement("span");
      countEl.className = "event-log-count";
      countEl.textContent = `×${count}`;
      row.appendChild(countEl);
    }

    list.insertBefore(row, list.firstChild);
    requestAnimationFrame(() => row.classList.remove("event-log-row-new"));

    while (list.childElementCount > MAX_ROWS) {
      const last = list.lastElementChild;
      if (!last) break;
      last.remove();
    }
  }

  frameSource.onFrame((frame: TelemetryFrame) => {
    const evs = frame.events.events;
    if (evs.length === 0) return;
    const groups = new Map<string, number>();
    for (const e of evs) groups.set(e.event_type, (groups.get(e.event_type) || 0) + 1);
    for (const [type, count] of groups) addRow(type, count);
  });
}
