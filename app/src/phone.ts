// Phone companion page, served by the PC app on the home network. Reads the HUD from the app
// and sends one game action per tap. It talks only to the PC app, never to the game directly.

import type { HudPayload, Level } from "./types";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const TOKEN_KEY = "sc-hud-companion-token";
const POLL_MS = 500;
/** Presses longer than this on a holdable action send a hold. */
const HOLD_AFTER_MS = 400;
const MAX_HOLD_MS = 10_000;

let token = localStorage.getItem(TOKEN_KEY) ?? "";

async function api<T>(path: string, init: RequestInit = {}): Promise<T> {
  const used = token;
  const response = await fetch(path, {
    ...init,
    headers: { "Content-Type": "application/json", Authorization: `Bearer ${token}`, ...init.headers },
  });
  if (response.status === 401) {
    // Only if this token is still the one in use: a QR pairing may have replaced it meanwhile.
    if (token === used) showPairing();
    throw new Error("Not paired");
  }
  if (!response.ok) throw new Error((await response.text()) || response.statusText);
  return (await response.json()) as T;
}

function showPairing() {
  token = "";
  localStorage.removeItem(TOKEN_KEY);
  $("pair").hidden = false;
  $("app").hidden = true;
}

function showApp() {
  $("pair").hidden = true;
  $("app").hidden = false;
  // The next poll loads the buttons, or shows the waiting state if the game is off.
  wasConnected = null;
}

async function pairWith(body: { pin?: string; key?: string }): Promise<void> {
  try {
    const response = await fetch("/api/pair", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) });
    if (!response.ok) throw new Error((await response.text()) || "Pairing failed.");
    token = ((await response.json()) as { token: string }).token;
    localStorage.setItem(TOKEN_KEY, token);
    $("pair-error").textContent = "";
    showApp();
  } catch (err) {
    $("pair").hidden = false;
    $("app").hidden = true;
    $("pair-error").textContent = err instanceof Error ? err.message : String(err);
  }
}

$("pair-form").addEventListener("submit", (event) => {
  event.preventDefault();
  void pairWith({ pin: $<HTMLInputElement>("pair-pin").value.trim() });
});

// Opened from the QR code: the one-time key is after "#k=". Pair with it, then drop it from the
// address so a bookmark or a reload doesn't carry it.
const qrKey = new URLSearchParams(location.hash.slice(1)).get("k");
if (qrKey) {
  history.replaceState(null, "", location.pathname);
  void pairWith({ key: qrKey });
}

$("unpair").addEventListener("click", showPairing);

// ---------- HUD ----------

function setText(id: string, text: string) {
  const el = $(id);
  if (el.textContent !== text) el.textContent = text;
}

function eta(seconds: number | null): string {
  if (seconds == null) return "--:--";
  const s = Math.max(0, Math.ceil(seconds));
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}

function gauge(label: string, value: number | null, warnBelow = 40): HTMLElement {
  const el = document.createElement("div");
  el.className = "gauge";
  const v = value == null ? null : Math.max(0, Math.min(100, value));
  if (v != null && v <= warnBelow) el.classList.add(v <= warnBelow / 2 ? "danger" : "caution");
  el.style.setProperty("--v", String(v ?? 0));
  el.innerHTML = `<span class="ring"></span><b></b><small></small>`;
  el.querySelector("b")!.textContent = v == null ? "--" : `${Math.round(v)}`;
  el.querySelector("small")!.textContent = label;
  return el;
}

// The game only lists its actions while it runs, so the buttons load when the link comes up.
let wasConnected: boolean | null = null;

function render(p: HudPayload) {
  const hud = p.hud;
  const connected = p.link.status === "connected";
  if (connected !== wasConnected) {
    wasConnected = connected;
    if (connected) void loadActions();
    else showActionPlaceholder();
  }
  $("link-dot").className = `dot ${p.link.status === "connected" ? "ok" : "bad"}`;
  setText("link-text", p.link.status === "connected" ? "Connected" : "Not connected to the game");
  setText("place", hud.location[hud.location.length - 1] ?? "");

  const alerts = $("alerts");
  alerts.hidden = hud.alerts.length === 0;
  const key = hud.alerts.map((a) => a.text).join("|");
  if (alerts.dataset.key !== key) {
    alerts.dataset.key = key;
    alerts.replaceChildren(
      ...hud.alerts.map((a) => {
        const row = document.createElement("div");
        row.className = `alert ${a.level as Level}`;
        row.textContent = a.text;
        return row;
      }),
    );
  }

  const q = hud.quantum;
  $("quantum").hidden = !q;
  if (q) {
    setText("qt-dest", q.destination);
    setText("qt-eta", eta(q.etaSeconds));
  }

  const r = hud.ranges;
  $("ship").hidden = !hud.ship;
  if (hud.ship) {
    setText("ship-name", hud.ship.name || hud.ship.className);
    $("gauges").replaceChildren(gauge("Fuel", r.fuel), gauge("QT fuel", r.quantumFuel));
  }

  const v = hud.vitals;
  $("vitals").hidden = !v;
  if (v) {
    $("vital-gauges").replaceChildren(
      gauge("Health", v.health),
      gauge("O2", v.oxygen ?? r.oxygen),
      gauge("Food", v.hunger),
      gauge("Drink", v.thirst),
    );
  }

  const c = hud.contract;
  $("contract").hidden = !c;
  if (c) {
    setText("contract-title", c.title);
    setText("contract-obj", c.objective ?? "");
    setText("contract-count", c.total > 0 ? `${c.done}/${c.total}` : "");
  }

  const h = hud.hauling;
  $("hauling").hidden = !h;
  if (h) {
    setText("haul-profit", `${h.profit >= 0 ? "+" : "−"}${Math.abs(Math.round(h.profit)).toLocaleString("en-US")} aUEC`);
    const stops = h.stops.filter((s) => !s.done).slice(0, 6);
    const k = JSON.stringify(stops);
    const list = $("haul-stops");
    if (list.dataset.key !== k) {
      list.dataset.key = k;
      list.replaceChildren(
        ...stops.map((s) => {
          const li = document.createElement("li");
          const place = document.createElement("b");
          place.textContent = s.place;
          li.append(place);
          for (const a of s.actions.filter((x) => !x.done)) {
            const row = document.createElement("div");
            row.style.setProperty("--tone", a.color);
            row.className = "stop-action";
            row.textContent = `${a.letter} · ${a.pickup ? "Pick up" : "Drop"} ${a.amount}${a.scu ? " SCU" : "×"} ${a.commodity}`;
            li.append(row);
          }
          return li;
        }),
      );
    }
  }
}

async function poll() {
  if (!token) return;
  try {
    render(await api<HudPayload>("/api/hud"));
  } catch (err) {
    setText("link-text", err instanceof Error ? err.message : "Lost the PC app");
    $("link-dot").className = "dot bad";
  }
}

// ---------- Game actions ----------

interface ActionInfo {
  name: string;
  category: string;
  holdable: boolean;
}

/** "v_toggle_landing_system" → "Toggle landing system". */
export function actionLabel(name: string): string {
  const words = name.replace(/^v_|^pl_|^ui_/, "").replace(/_/g, " ").trim();
  return words.charAt(0).toUpperCase() + words.slice(1);
}

/** Greyed sample buttons while the game isn't running, so the page isn't empty. */
function showActionPlaceholder() {
  const grid = document.createElement("div");
  grid.className = "action-grid placeholder";
  grid.setAttribute("aria-hidden", "true");
  for (let i = 0; i < 6; i++) {
    const b = document.createElement("span");
    b.className = "action";
    grid.append(b);
  }
  $("action-groups").replaceChildren(grid);
  $("action-error").textContent = "";
  $("action-wait").hidden = false;
}

async function loadActions() {
  $("action-wait").hidden = true;
  const box = $("action-groups");
  try {
    const actions = await api<ActionInfo[]>("/api/actions");
    const groups = new Map<string, ActionInfo[]>();
    for (const a of actions) groups.set(a.category || "Other", [...(groups.get(a.category || "Other") ?? []), a]);
    box.replaceChildren(
      ...[...groups].map(([category, list]) => {
        const group = document.createElement("div");
        group.className = "action-group";
        const title = document.createElement("h3");
        title.textContent = category;
        const grid = document.createElement("div");
        grid.className = "action-grid";
        grid.append(...list.map(actionButton));
        group.append(title, grid);
        return group;
      }),
    );
    $("action-error").textContent = actions.length ? "" : "The game offers no actions right now.";
  } catch (err) {
    $("action-error").textContent = `${err instanceof Error ? err.message : String(err)} Tap to retry.`;
    $("action-error").onclick = () => void loadActions();
  }
}

function actionButton(a: ActionInfo): HTMLButtonElement {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "action";
  button.textContent = actionLabel(a.name);
  if (a.holdable) button.dataset.hold = "hold";
  let pressedAt = 0;
  button.addEventListener("pointerdown", () => {
    pressedAt = performance.now();
    button.classList.add("down");
  });
  button.addEventListener("pointercancel", () => button.classList.remove("down"));
  button.addEventListener("pointerup", async () => {
    button.classList.remove("down");
    if (!pressedAt) return;
    const held = Math.round(performance.now() - pressedAt);
    pressedAt = 0;
    const holdMs = a.holdable && held > HOLD_AFTER_MS ? Math.min(held, MAX_HOLD_MS) : undefined;
    try {
      const result = await api<{ status: string }>("/api/action", { method: "POST", body: JSON.stringify({ name: a.name, holdMs }) });
      flash(button, result.status.endsWith("_OK") ? "ok" : "bad");
      $("action-error").textContent = result.status.endsWith("_OK") ? "" : result.status.replace("TRIGGER_GAME_ACTION_STATUS_", "").replace(/_/g, " ").toLowerCase();
    } catch (err) {
      flash(button, "bad");
      $("action-error").textContent = err instanceof Error ? err.message : String(err);
    }
  });
  return button;
}

function flash(el: HTMLElement, kind: "ok" | "bad") {
  el.classList.remove("ok", "bad");
  void el.offsetWidth;
  el.classList.add(kind);
}

setInterval(() => void poll(), POLL_MS);
void poll();
if (!qrKey) {
  if (token) showApp();
  else showPairing();
}
