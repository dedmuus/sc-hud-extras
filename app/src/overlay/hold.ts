// The hold plan: each cargo grid seen from above, one square per stack, coloured by the
// contract that goes there. The last delivery sits deepest; a stack never mixes contracts.

import type { HoldPlan } from "../types";

let key = "";

export function renderHold(el: HTMLElement, hold: HoldPlan | null): boolean {
  if (!hold) return false;
  const k = JSON.stringify(hold);
  if (k === key) return true;
  key = k;
  const colors = new Map(hold.legend.map(([letter, color]) => [letter, color]));
  const racks = hold.racks.map((rack) => {
    const grid = document.createElement("div");
    grid.className = "hold-rack";
    grid.style.gridTemplateColumns = `repeat(${rack.width}, 1fr)`;
    grid.title = `${rack.length * rack.width * rack.height} SCU`;
    for (const stack of rack.stacks) {
      const cell = document.createElement("span");
      cell.className = "hold-cell";
      if (stack) {
        cell.style.background = colors.get(stack) ?? "currentColor";
        cell.textContent = stack;
      }
      grid.append(cell);
    }
    return grid;
  });
  const head = document.createElement("div");
  head.className = "hold-head";
  const free = hold.overflow > 0 ? `${hold.overflow} SCU won't fit` : `${hold.free} SCU free`;
  head.textContent = `${hold.ship} · ${free}`;
  if (hold.overflow > 0) head.classList.add("warn");
  const row = document.createElement("div");
  row.className = "hold-racks";
  row.append(...racks);
  el.replaceChildren(head, row);
  return true;
}
