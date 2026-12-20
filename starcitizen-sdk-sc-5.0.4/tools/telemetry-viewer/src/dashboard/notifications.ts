// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { iconFor, labelFor, colorFor } from "./event-meta";
import { telemetryStore } from "../stores/telemetry";
import type { FrameSource } from "../stores/frame-source";
import type { TelemetryFrame } from "../types";
import { onNotice, type ViewerNotice } from "./viewer-notices";

/**
 * Notification toasts — the "an event just happened" moment.
 *
 * Toasts appear in a reserved band (the #notify grid row, pinned below the top
 * bar, outside #content so it never covers the dashboard quadrants). Each toast
 * slides in with a flash, dwells DWELL_MS with a draining countdown bar and a
 * live age readout, then fades out. Repeats of the same event coalesce into the
 * existing toast (count++, timer + flash reset) so frequent events don't spam.
 * The full scrollable history lives in the Event Log module.
 *
 * Viewer notices (viewer-notices.ts) use the same toasts, with a second line for detail.
 */

const DWELL_MS = 7000;
const MAX_VISIBLE = 4;

interface ActiveToast {
  type: string;
  el: HTMLElement;
  ageEl: HTMLElement;
  countEl: HTMLElement;
  barEl: HTMLElement;
  count: number;
  lastTime: number; // performance.now() of most recent occurrence
  timer: ReturnType<typeof setTimeout> | null;
}

function fmtAge(ms: number): string {
  const s = Math.floor(ms / 1000);
  if (s < 1) return "now";
  // Uppercase "3S" reads as "35", so the unit is a word.
  if (s < 60) return `${s} SEC`;
  return `${Math.floor(s / 60)} MIN`;
}

export function initNotifications(
  host: HTMLElement,
  frameSource: FrameSource = telemetryStore,
): () => void {
  const active: ActiveToast[] = [];

  function isLive(t: ActiveToast): boolean {
    return !t.el.classList.contains("notify-exit");
  }

  function dismiss(t: ActiveToast): void {
    if (t.timer) { clearTimeout(t.timer); t.timer = null; }
    if (!isLive(t)) return;
    t.el.classList.add("notify-exit");
    t.el.addEventListener(
      "animationend",
      () => {
        t.el.remove();
        const i = active.indexOf(t);
        if (i !== -1) active.splice(i, 1);
      },
      { once: true },
    );
  }

  function armDismiss(t: ActiveToast): void {
    if (t.timer) clearTimeout(t.timer);
    t.timer = setTimeout(() => dismiss(t), DWELL_MS);
  }

  function restartBar(t: ActiveToast): void {
    t.barEl.style.animation = "none";
    void t.barEl.offsetWidth; // force reflow so the animation restarts
    t.barEl.style.animation = `notify-countdown ${DWELL_MS}ms linear forwards`;
  }

  function flash(el: HTMLElement): void {
    el.classList.remove("notify-flash");
    void el.offsetWidth;
    el.classList.add("notify-flash");
  }

  interface ToastContent {
    label: string;
    detail?: string;
    color: string;
    icon: string;
  }

  function add(type: string, count: number, content?: ToastContent): void {
    const existing = active.find((a) => a.type === type && isLive(a));
    if (existing && content) {
      // A newer notice of the same kind replaces the text, so the toast shows the latest one.
      existing.el.style.setProperty("--event-color", content.color);
      (existing.el.querySelector(".notify-toast-label") as HTMLElement).textContent = content.label;
      const detailEl = existing.el.querySelector(".notify-toast-detail") as HTMLElement;
      detailEl.textContent = content.detail ?? "";
      detailEl.hidden = !content.detail;
    }
    if (existing) {
      existing.count += count;
      existing.lastTime = performance.now();
      existing.countEl.textContent = existing.count > 1 ? `×${existing.count}` : "";
      existing.ageEl.textContent = "now";
      flash(existing.el);
      restartBar(existing);
      armDismiss(existing);
      return;
    }

    const el = document.createElement("div");
    el.className = "notify-toast notify-enter";
    el.style.setProperty("--event-color", content?.color ?? colorFor(type));

    const body = document.createElement("div");
    body.className = "notify-toast-body";
    // The icons are the viewer's own markup. Labels can hold game text, so they go in as text.
    body.innerHTML =
      `<svg class="notify-toast-icon" viewBox="0 0 24 24">${content?.icon ?? iconFor(type)}</svg>` +
      `<span class="notify-toast-label"></span>` +
      `<span class="notify-toast-count">${count > 1 ? `×${count}` : ""}</span>` +
      `<span class="notify-toast-age">now</span>`;
    (body.querySelector(".notify-toast-label") as HTMLElement).textContent = content?.label ?? labelFor(type);

    const detail = document.createElement("div");
    detail.className = "notify-toast-detail";
    detail.textContent = content?.detail ?? "";
    detail.hidden = !content?.detail;

    const bar = document.createElement("div");
    bar.className = "notify-toast-bar";

    el.appendChild(body);
    el.appendChild(detail);
    el.appendChild(bar);
    host.insertBefore(el, host.firstChild); // newest on top

    const t: ActiveToast = {
      type,
      el,
      ageEl: body.querySelector(".notify-toast-age") as HTMLElement,
      countEl: body.querySelector(".notify-toast-count") as HTMLElement,
      barEl: bar,
      count,
      lastTime: performance.now(),
      timer: null,
    };
    active.push(t);

    requestAnimationFrame(() => {
      el.classList.remove("notify-enter");
      restartBar(t);
    });
    armDismiss(t);

    const live = active.filter(isLive);
    if (live.length > MAX_VISIBLE) dismiss(live[0]); // drop the oldest
  }

  const ageTimer = setInterval(() => {
    const now = performance.now();
    for (const t of active) {
      if (isLive(t)) t.ageEl.textContent = fmtAge(now - t.lastTime);
    }
  }, 1000);

  const unsub = frameSource.onFrame((frame: TelemetryFrame) => {
    const evs = frame.events.events;
    if (evs.length === 0) return;
    const groups = new Map<string, number>();
    for (const e of evs) groups.set(e.event_type, (groups.get(e.event_type) || 0) + 1);
    for (const [type, count] of groups) add(type, count);
  });

  const unsubNotices = onNotice((n: ViewerNotice) => {
    add(`viewer:${n.key}`, 1, { label: n.label, detail: n.detail, color: n.color, icon: n.icon });
  });

  return () => {
    unsub();
    unsubNotices();
    clearInterval(ageTimer);
    for (const t of active) if (t.timer) clearTimeout(t.timer);
  };
}
