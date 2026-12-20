// Best trades from the terminal the player is at, from UEX prices (opt-in, uses the internet).

import type { TradeView } from "../types";

const $ = (id: string) => document.getElementById(id) as HTMLElement;
const money = (n: number) => Math.round(n).toLocaleString("en-US");

let key = "";

/** Fills the trade panel. Returns false when there is nothing to show. */
export function renderTrade(view: TradeView | null, error: string | null, alertOnly: boolean): boolean {
  if (alertOnly || !view || view.ideas.length === 0) return false;
  const next = JSON.stringify([view, error]);
  if (next === key) return true;
  key = next;
  $("trade-terminal").textContent = view.terminal;
  $("trade-list").replaceChildren(
    ...view.ideas.map((idea) => {
      const li = document.createElement("li");
      const name = document.createElement("span");
      name.className = "trade-name";
      name.textContent = idea.commodity;
      const margin = document.createElement("span");
      margin.className = "trade-margin";
      margin.textContent = `+${money(idea.margin)}/SCU`;
      const where = document.createElement("span");
      where.className = "trade-where";
      where.textContent = `${money(idea.buy)} → ${money(idea.sell)} at ${idea.sellAt}`;
      li.append(name, margin, where);
      return li;
    }),
  );
  const age = view.fetchedMs ? Math.round((Date.now() - view.fetchedMs) / 60000) : 0;
  $("trade-foot").textContent = error ? `UEX · last update failed` : `UEX community prices · ${age} min old`;
  return true;
}
