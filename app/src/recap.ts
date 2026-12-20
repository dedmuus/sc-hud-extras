// The session recap window. The only place the wallet balance is shown.

import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { RecapPayload } from "./types";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

const LABELS: Record<string, string> = {
  contracts: "Contracts",
  trading: "Trading",
  refinery: "Refinery",
  upkeep: "Upkeep (fuel, repairs, fines, claims)",
  other: "Other",
};

export function money(n: number): string {
  const sign = n > 0 ? "+" : n < 0 ? "−" : "";
  return sign + Math.abs(Math.round(n)).toLocaleString("en-US");
}

export function hours(ms: number): string {
  const m = Math.round(ms / 60_000);
  if (m < 60) return `${m} min`;
  return `${Math.floor(m / 60)} h ${String(m % 60).padStart(2, "0")} min`;
}

function row(label: string, value: string, cls = "") {
  const dt = document.createElement("dt");
  dt.textContent = label;
  const dd = document.createElement("dd");
  dd.textContent = value;
  dd.className = cls;
  return [dt, dd];
}

async function main() {
  const win = getCurrentWindow();
  $("win-min").addEventListener("click", () => void win.minimize());
  $("win-close").addEventListener("click", () => void win.close());
  document.addEventListener("keydown", (e) => {
    if (e.code === "Escape") void win.close();
  });

  const { live, recap, playtime, streamer } = await invoke<RecapPayload>("get_recap");

  if (playtime) {
    $("playtime").textContent = hours(playtime.totalMs);
    const since = playtime.sinceMs ? new Date(playtime.sinceMs).toLocaleDateString() : "";
    $("playtime-note").textContent =
      `${playtime.sessions} sessions in the game's own logs` + (since ? `, since ${since}. Older play isn't in the logs.` : ".");
  } else {
    $("playtime").textContent = "Unknown";
    $("playtime-note").textContent = "The game's logs weren't found. Set the game folder in Settings.";
  }

  if (!recap) {
    $("recap-empty").hidden = false;
    $("recap-when").textContent = "No session yet";
    return;
  }
  const start = new Date(recap.startedMs);
  $("recap-when").textContent =
    (live ? "Session in progress · started " : "") +
    `${start.toLocaleDateString()} ${start.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })} · ${hours(recap.playedMs)}`;

  const net = Object.values(recap.earnings).reduce((a, b) => a + b, 0);
  const netEl = $("net");
  netEl.textContent = money(net);
  netEl.classList.toggle("gain", net > 0);
  netEl.classList.toggle("loss", net < 0);
  const list = $("earnings");
  for (const key of Object.keys(LABELS)) {
    const value = recap.earnings[key];
    if (value === undefined) continue;
    list.append(...row(LABELS[key], money(value), value > 0 ? "gain" : value < 0 ? "loss" : ""));
  }
  if (list.childElementCount === 0) list.append(...row("No money changed hands", ""));
  $("wallet").textContent =
    streamer || recap.balanceEnd == null
      ? ""
      : `Wallet: ${recap.balanceStart?.toLocaleString("en-US")} → ${recap.balanceEnd.toLocaleString("en-US")} aUEC`;

  const stats: [string, number][] = [
    ["Contracts done", recap.contractsCompleted],
    ["Failed", recap.contractsFailed],
    ["Abandoned", recap.contractsAbandoned],
    ["Quantum jumps", recap.jumps],
    ["Downed", recap.downs],
    ["Deaths", recap.deaths],
  ];
  $("stats").replaceChildren(
    ...stats.map(([label, value]) => {
      const el = document.createElement("div");
      el.className = "stat";
      el.innerHTML = `<span class="stat-value"></span><span class="stat-label"></span>`;
      el.querySelector(".stat-value")!.textContent = String(value);
      el.querySelector(".stat-label")!.textContent = label;
      return el;
    }),
  );

  const entries = Object.entries(recap.activity).sort((a, b) => b[1] - a[1]);
  const most = Math.max(1, ...entries.map(([, ms]) => ms));
  $("activity").replaceChildren(
    ...entries.map(([name, ms]) => {
      const el = document.createElement("div");
      el.className = "bar";
      el.innerHTML = `<span class="bar-label"></span><span class="bar-track"><i></i></span><span class="bar-value"></span>`;
      el.querySelector(".bar-label")!.textContent = name;
      el.querySelector(".bar-value")!.textContent = hours(ms);
      el.querySelector<HTMLElement>(".bar-track i")!.style.width = `${((ms / most) * 100).toFixed(1)}%`;
      return el;
    }),
  );
}

void main();
