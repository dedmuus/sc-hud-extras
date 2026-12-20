// Drawing for the information panels. Each function fills its panel and says whether it
// should show.

import type { ContractView, LocationView, PerfView, TitleView, VitalsMode, VitalsView } from "../types";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

function setText(el: HTMLElement, text: string) {
  if (el.textContent !== text) el.textContent = text;
}

/** `754` → `"12:34"`, `5000` → `"1:23:20"`. */
export function clock(seconds: number): string {
  const total = Math.max(0, Math.ceil(seconds));
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = String(total % 60).padStart(2, "0");
  return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${s}` : `${m}:${s}`;
}

/** Contract deadline colour: 10, 5 and 1 minutes left. */
export function deadlineLevel(msLeft: number): "info" | "good" | "caution" | "danger" {
  if (msLeft <= 60_000) return "danger";
  if (msLeft <= 300_000) return "caution";
  if (msLeft <= 600_000) return "good";
  return "info";
}

export function renderVitals(v: VitalsView | null, mode: VitalsMode, alertOnly: boolean): boolean {
  if (!v || mode === "off") return false;
  if ((mode === "low" || alertOnly) && v.low.length === 0) return false;
  const values: Record<string, number | null> = {
    health: v.health,
    oxygen: v.oxygen,
    hunger: v.hunger,
    thirst: v.thirst,
  };
  const onlyLow = mode === "low" || alertOnly;
  document.querySelectorAll<HTMLElement>("[data-vital]").forEach((row) => {
    const id = row.dataset.vital!;
    const low = v.low.includes(id);
    const num = row.querySelector<HTMLElement>(".num")!;
    if (id === "temp") {
      row.hidden = v.bodyTemp == null || (onlyLow && !low);
      if (v.bodyTemp != null) setText(num, `${v.bodyTemp.toFixed(1)}°C`);
    } else {
      const value = values[id];
      row.hidden = value == null || (onlyLow && !low);
      if (value != null) {
        setText(num, `${Math.round(value)}%`);
        row.querySelector<HTMLElement>(".meter i")!.style.width = `${value.toFixed(1)}%`;
      }
    }
    row.classList.toggle("low", low);
  });
  return true;
}

export function renderContract(c: ContractView | null, nowMs: number, alertOnly: boolean): boolean {
  if (!c) return false;
  const timer = $("contract-timer");
  let level: ReturnType<typeof deadlineLevel> = "info";
  if (c.endsAtMs != null) {
    const left = c.endsAtMs - nowMs;
    level = deadlineLevel(left);
    setText(timer, clock(left / 1000));
  } else {
    setText(timer, "");
  }
  for (const l of ["good", "caution", "danger"]) timer.classList.toggle(l, level === l);
  if (alertOnly && level !== "danger" && level !== "caution") return false;
  setText($("contract-title"), c.title);
  setText($("contract-obj"), c.objective ?? "");
  setText($("contract-progress"), c.total > 0 ? `${c.done}/${c.total} objectives` : "");
  return true;
}

export function renderLocation(p: LocationView | null, streamer: boolean): boolean {
  if (!p) return false;
  const path = $("loc-path");
  const key = p.path.join("›");
  if (path.dataset.key !== key) {
    path.dataset.key = key;
    path.replaceChildren();
    p.path.forEach((name, i) => {
      if (i > 0) {
        const sep = document.createElement("span");
        sep.className = "sep";
        sep.textContent = "›";
        path.append(sep);
      }
      path.append(name);
    });
  }
  const badges: [string, string][] = [];
  if (p.jurisdiction) badges.push(["", p.jurisdiction]);
  if (p.armistice) badges.push(["good", "Armistice"]);
  if (p.crimeStat > 0) badges.push(["bad", `CrimeStat ${p.crimeStat}`]);
  const box = $("loc-badges");
  const badgeKey = badges.map((b) => b.join(":")).join("|");
  if (box.dataset.key !== badgeKey) {
    box.dataset.key = badgeKey;
    box.replaceChildren(
      ...badges.map(([cls, text]) => {
        const el = document.createElement("span");
        el.className = `badge ${cls}`;
        el.textContent = text;
        return el;
      }),
    );
  }
  return p.path.length > 0 || badges.length > 0 || streamer;
}

export function renderPerf(p: PerfView | null): boolean {
  if (!p) return false;
  const parts = [`<b>${Math.round(p.fps)}</b> fps`];
  if (p.gpuMs != null) parts.push(`gpu <b>${p.gpuMs.toFixed(1)}</b> ms`);
  if (p.pingMs != null) parts.push(`ping <b>${Math.round(p.pingMs)}</b>`);
  if (p.packetLoss) parts.push(`loss <b>${p.packetLoss.toFixed(1)}</b>%`);
  if (p.serverFps != null) parts.push(`server <b>${Math.round(p.serverFps)}</b> fps`);
  if (p.vramUsedMb != null && p.vramBudgetMb) parts.push(`vram <b>${(p.vramUsedMb / 1024).toFixed(1)}</b>/${(p.vramBudgetMb / 1024).toFixed(1)} GB`);
  if (p.shard) parts.push(escapeHtml(p.shard));
  const html = parts.join(" · ");
  const line = $("perf-line");
  if (line.innerHTML !== html) line.innerHTML = html;
  return true;
}

let lastTitle = -1;

export function renderTitle(t: TitleView | null, card: HTMLElement): boolean {
  if (!t) return false;
  setText($("title-place"), t.place);
  setText($("title-sub"), t.sub);
  if (t.seq !== lastTitle) {
    lastTitle = t.seq;
    card.classList.remove("enter");
    void card.offsetWidth;
    card.classList.add("enter");
  }
  return true;
}

function escapeHtml(text: string): string {
  return text.replace(/[&<>"']/g, (ch) => `&#${ch.charCodeAt(0)};`);
}
