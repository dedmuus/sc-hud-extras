// Minimal mode: every panel shrinks to one compact line of its most useful values.

import type { ContractView, HaulingView, LocationView, PerfView, QuantumView, TradeView } from "../types";

export function miniQuantum(q: QuantumView, eta: string): string {
  return `→ ${q.destination} · ${eta}`;
}

export function miniContract(c: ContractView, timer: string): string {
  return [timer, c.total > 0 ? `${c.done}/${c.total}` : ""].filter(Boolean).join(" · ") || c.title;
}

/** The next thing to do: "B: Drop 8 SCU · Area18". */
export function miniHauling(view: HaulingView): string {
  for (const stop of view.stops) {
    const action = stop.actions.find((a) => !a.done);
    if (!stop.done && action) {
      const amount = action.scu ? `${action.amount} SCU` : `${action.amount}× ${action.commodity}`;
      return `${action.letter}: ${action.pickup ? "Pick up" : "Drop"} ${amount} · ${stop.place}`;
    }
  }
  return "All delivered";
}

export function miniPerf(p: PerfView): string {
  return [`${Math.round(p.fps)} fps`, p.pingMs != null ? `${Math.round(p.pingMs)} ms` : ""].filter(Boolean).join(" · ");
}

export function miniTrade(t: TradeView): string {
  const best = t.ideas[0];
  return best ? `${best.commodity} +${Math.round(best.margin).toLocaleString("en-US")}/SCU → ${best.sellAt}` : "No trades here";
}

/** The place, plus armistice and CrimeStat marks. */
export function miniLocation(p: LocationView): { place: string; marks: [string, string][] } {
  const marks: [string, string][] = [];
  if (p.armistice) marks.push(["good", "⛨"]);
  if (p.crimeStat > 0) marks.push(["bad", `CS${p.crimeStat}`]);
  return { place: p.path[p.path.length - 1] ?? "", marks };
}

/**
 * Puts the compact line into a panel; while it is set, the panel shows only that line in
 * minimal mode. `null` clears it, so the panel shows in full.
 */
export function setMini(panel: HTMLElement, content: string | Node[] | null) {
  let el = panel.querySelector<HTMLElement>(":scope > .mini");
  if (content == null) {
    panel.classList.remove("has-mini");
    return;
  }
  if (!el) {
    el = document.createElement("div");
    el.className = "mini";
    panel.append(el);
  }
  panel.classList.add("has-mini");
  if (typeof content === "string") {
    if (el.textContent !== content) el.textContent = content;
  } else {
    el.replaceChildren(...content);
  }
}
