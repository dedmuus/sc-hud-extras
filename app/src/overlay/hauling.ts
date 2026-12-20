// The hauling panel: next stop, every stop with its pick-ups and drop-offs, run profit.

import type { HaulingView } from "../types";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

export function rate(perHour: number | null, profit: number): string {
  const n = (v: number) => Math.round(v).toLocaleString("en-US");
  const total = `${profit >= 0 ? "+" : "−"}${n(Math.abs(profit))} aUEC`;
  return perHour == null ? total : `${total} · ${n(perHour)}/h`;
}

let key = "";
const MAX_STOPS = 4;

export function renderHauling(view: HaulingView | null, alertOnly: boolean): boolean {
  if (!view || alertOnly) return false;
  const profit = $("haul-profit");
  const text = view.runMs > 0 ? rate(view.perHour, view.profit) : "";
  if (profit.textContent !== text) profit.textContent = text;
  const next = $("haul-next");
  const nextText = view.next ?? "All delivered";
  if (next.textContent !== nextText) next.textContent = nextText;

  const k = JSON.stringify([view.stops, view.contracts]);
  if (k === key) return true;
  key = k;
  // Open stops only, at most four, so the panel stays short; the rest is counted.
  const open = view.stops.filter((s) => !s.done);
  const shown = open.slice(0, MAX_STOPS);
  const done = view.stops.length - open.length;
  const more = open.length - shown.length;
  const footer: HTMLElement[] = [];
  if (more > 0 || done > 0) {
    const li = document.createElement("li");
    li.className = "haul-more";
    li.textContent = [more > 0 ? `+${more} more` : "", done > 0 ? `${done} done` : ""].filter(Boolean).join(" · ");
    footer.push(li);
  }
  $("haul-stops").replaceChildren(
    ...shown.map((stop) => {
      const li = document.createElement("li");
      li.className = "haul-stop" + (stop.done ? " done" : "") + (stop.place === view.next ? " next" : "");
      const name = document.createElement("div");
      name.className = "haul-place";
      name.textContent = stop.place;
      li.append(name);
      for (const a of stop.actions) {
        const row = document.createElement("div");
        row.className = "haul-action" + (a.done ? " done" : "");
        const badge = document.createElement("span");
        badge.className = "haul-badge";
        badge.textContent = a.letter;
        badge.style.setProperty("--c", a.color);
        const what = document.createElement("span");
        what.className = "haul-what";
        what.textContent = `${a.pickup ? "Load" : "Drop"} ${a.amount}${a.scu ? " SCU" : "×"} ${a.commodity}`;
        row.append(badge, what);
        li.append(row);
      }
      return li;
    }),
    ...footer,
  );
  $("haul-legend").replaceChildren(
    ...view.contracts.map((c) => {
      const el = document.createElement("span");
      el.className = "haul-legend-item";
      const badge = document.createElement("span");
      badge.className = "haul-badge";
      badge.style.setProperty("--c", c.color);
      badge.textContent = c.letter;
      const title = document.createElement("span");
      title.textContent = c.scu ? `${c.title} · ${c.delivered}/${c.scu} SCU` : c.title;
      el.append(badge, title);
      return el;
    }),
  );
  return true;
}
