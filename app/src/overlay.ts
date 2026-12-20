// The overlay window: polls the HUD state and draws the panels. Display only.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { BRIEF_PANELS, GROUP_LABELS, GROUP_ORDER, GROUP_SHORT, GROUP_PANELS, Layouts, SHARED_PANELS, groupFor, inCentre, nudgeOut, type LayoutGroup, type Rect } from "./overlay/layout";
import { HIDDEN_CONTEXTS, linkText, type HudPayload, type Level, type Settings, type SettingsPayload } from "./types";
import { Notes } from "./overlay/notes";
import { renderHauling } from "./overlay/hauling";
import { renderTrade } from "./overlay/trade";
import { renderHold } from "./overlay/hold";
import { renderContract, renderLocation, renderPerf, renderVitals } from "./overlay/panels";
import { arrival } from "./overlay/arrival";
import { miniContract, miniHauling, miniLocation, miniPerf, miniQuantum, miniTrade, setMini } from "./overlay/minimal";

const POLL_MS = 100;

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const hud = $("hud");
const panels = new Map<string, HTMLElement>();
document.querySelectorAll<HTMLElement>("[data-panel]").forEach((el) => panels.set(el.dataset.panel!, el));

const layouts = new Layouts();
const notes = new Notes();
let group: LayoutGroup = "foot";
/** The situation the live game is in; `group` is the one being edited in interact mode. */
let liveGroup: LayoutGroup = "foot";
/** The player chose a layout in the switcher, so stop following the game until interact ends. */
let pickedLayout = false;
let interact = false;

// ---------- Formatting ----------

function formatEta(seconds: number | null): string {
  if (seconds == null || !Number.isFinite(seconds)) return "--:--";
  const total = Math.max(0, Math.ceil(seconds));
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = String(total % 60).padStart(2, "0");
  return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${s}` : `${m}:${s}`;
}

function formatClock(date: Date): string {
  return date.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", second: "2-digit" });
}

function setText(id: string, text: string) {
  const el = $(id);
  if (el.textContent !== text) el.textContent = text;
}

/** Shows or hides a panel. In interact mode, hidden panels stay visible (dimmed) to be moved. */
function show(name: string, visible: boolean) {
  const el = panels.get(name)!;
  // A panel switched off for this layout stays hidden (shown ghosted while editing).
  const hide = !visible || layouts.isOff(group, name);
  if (el.hidden === hide) return;
  el.hidden = hide;
}

function setLevel(el: HTMLElement, level: Level | null) {
  el.classList.toggle("lvl-caution", level === "caution");
  el.classList.toggle("lvl-danger", level === "danger");
}

const URGENT: ReadonlySet<Level> = new Set(["caution", "danger"]);

// ---------- Drawing ----------

let lastArrivalKey = "";
let recentArrival: { place: string; at: number } | null = null;

function render(payload: HudPayload) {
  const { hud: snap, link, alertOnly } = payload;

  if (hud.style.getPropertyValue("--hud") !== payload.color) hud.style.setProperty("--hud", payload.color);
  hud.classList.toggle("faded", HIDDEN_CONTEXTS.has(snap.context) && !interact);
  hud.classList.toggle("hidden", payload.hidden && !interact);
  const minimal = payload.minimal;
  $("toggle-minimal").classList.toggle("active", minimal);
  hud.classList.toggle("minimal", minimal);

  const nowGroup = groupFor(snap.context, snap.operatorMode);
  if (nowGroup !== liveGroup) {
    liveGroup = nowGroup;
    // Follow the game, unless the player picked a layout to edit.
    if (!interact || !pickedLayout) editGroup(liveGroup);
  }

  // Alerts.
  const alertList = $("alert-list");
  const alertText = (a: (typeof snap.alerts)[number]) => (minimal && a.short ? a.short : a.text);
  const alertKey = snap.alerts.map((a) => `${a.level}:${alertText(a)}`).join("|");
  if (alertList.dataset.key !== alertKey) {
    alertList.dataset.key = alertKey;
    alertList.replaceChildren(
      ...snap.alerts.map((a) => {
        const row = document.createElement("div");
        row.className = `alert ${a.level}`;
        row.textContent = alertText(a);
        return row;
      }),
    );
  }
  setLevel(panels.get("alerts")!, snap.alerts[0]?.level ?? "caution");
  show("alerts", snap.alerts.length > 0);

  // Quantum panel (seated) and on-foot timer (latched).
  const q = snap.quantum;
  const live = q?.source === "live" ? q : null;
  const latch = q?.source === "latch" ? q : null;

  show("quantum", live != null && !alertOnly);
  if (live) {
    setText("qt-phase", live.phase === "aligning" ? "Aligning" : "Traveling");
    setText("qt-dest", live.destination);
    setText("qt-eta", formatEta(live.etaSeconds));
    setText(
      "qt-arrive",
      live.etaSeconds != null ? formatClock(new Date(Date.now() + live.etaSeconds * 1000)) : "--:--:--",
    );
    setText("qt-dist", snap.distanceText ?? "---");
    const aligning = live.phase === "aligning";
    $("qt-bar").hidden = !aligning;
    if (aligning) {
      const progress = Math.min(1, Math.max(0, Math.min(live.spool, live.calibration)));
      $("qt-bar-fill").style.width = `${(progress * 100).toFixed(1)}%`;
    }
  }

  const headsUp = latch?.headsUp === true;
  show("latch", latch != null && (!alertOnly || headsUp));
  const latchEl = panels.get("latch")!;
  latchEl.classList.toggle("heads-up", headsUp);
  $("latch-note").hidden = !headsUp;
  if (latch) {
    setText("latch-dest", latch.destination);
    setText("latch-eta", formatEta(latch.etaSeconds));
  }

  // Arrival: one banner per arrival, Simple or Cinematic.
  if (snap.banner) recentArrival = { place: snap.banner.place, at: Date.now() };
  if (recentArrival && Date.now() - recentArrival.at > 60_000) recentArrival = null;
  const shownArrival = payload.arrivalBanner
    ? arrival(snap.banner, snap.title, payload.arrivalStyle, alertOnly, recentArrival?.place ?? null)
    : null;
  const simple = shownArrival?.style === "simple" ? shownArrival : null;
  const cinematic = shownArrival?.style === "cinematic" ? shownArrival : null;
  const bannerEl = panels.get("banner")!;
  const titleEl = panels.get("title")!;
  show("banner", simple != null);
  show("title", cinematic != null);
  if (simple) {
    bannerEl.classList.toggle("warn", simple.warn);
    setText("banner-label", simple.label);
    setText("banner-text", simple.text);
    setText("banner-sub", simple.sub);
  }
  if (cinematic) {
    titleEl.classList.toggle("warn", cinematic.warn);
    setText("title-place", cinematic.text);
    setText("title-sub", cinematic.sub);
  }
  if (shownArrival && shownArrival.key !== lastArrivalKey) {
    lastArrivalKey = shownArrival.key;
    const el = simple ? bannerEl : titleEl;
    el.classList.remove("enter");
    void el.offsetWidth; // restart the animation
    el.classList.add("enter");
  }

  // Toasts, newest at the bottom.
  const toasts = snap.toasts.filter((t) => !alertOnly || URGENT.has(t.level));
  const list = $("toast-list");
  const shown = new Set(toasts.map((t) => String(t.id)));
  for (const el of [...list.querySelectorAll<HTMLElement>(".toast")]) {
    if (!shown.has(el.dataset.id!)) el.remove();
  }
  for (const t of toasts) {
    if (list.querySelector(`[data-id="${t.id}"]`)) continue;
    const el = document.createElement("div");
    el.className = `toast ${t.level}`;
    el.dataset.id = String(t.id);
    el.textContent = t.text;
    list.appendChild(el);
  }
  show("toasts", toasts.length > 0);

  show("hint", payload.fullscreenHint);
  const haulingOn = payload.haulingMode || (payload.haulingAuto && snap.hauling != null);
  const haulingShown = haulingOn && renderHauling(snap.hauling, alertOnly);
  show("hauling", haulingShown);
  if (haulingShown) {
    const hold = document.getElementById("haul-hold")!;
    hold.hidden = !renderHold(hold, snap.hold);
  }
  show("notes", payload.showNotes && (!alertOnly || interact));
  show("timers", notes.renderTimers(Date.now()) || interact);

  const onFoot = snap.context === "on_foot" || snap.context === "eva";
  // Trading happens at a terminal, on foot. The trade list takes the contract card's place.
  const tradeShown = onFoot && renderTrade(payload.trade, payload.uexError, alertOnly);
  show("trade", tradeShown);
  show("vitals", renderVitals(snap.vitals, onFoot ? payload.vitalsMode : "off", alertOnly));
  // While the hauling list shows, it covers the contracts; a deadline still raises an alert.
  show("contract", !haulingShown && !tradeShown && payload.showContract && renderContract(snap.contract, snap.gameTimeMs, alertOnly));
  show("location", payload.showLocation && !alertOnly && renderLocation(snap.place, payload.streamer));
  show("perf", payload.showPerf && !alertOnly && renderPerf(snap.perf));
  renderMinimal(payload, minimal);

  unstack();
  keepOnScreen();

  if (interact) {
    const status = $("link-status");
    const mode = [alertOnly ? "Alert-only" : "", payload.streamer ? "Streamer mode" : ""].filter(Boolean).join(" · ");
    status.title = `${linkText(link)}${mode ? ` · ${mode}` : ""}`;
    status.classList.toggle("bad", link.status !== "connected");
  }
}

let polling = false;
async function poll() {
  if (polling) return;
  polling = true;
  try {
    render(await invoke<HudPayload>("get_hud"));
  } catch (err) {
    console.error("[overlay] get_hud failed", err);
  } finally {
    polling = false;
  }
}

/**
 * Panels grow (a long stop list, the hold grid), so a visible panel that would overlap one
 * above it in the same column is moved down just below it. Saved positions don't change.
 */
function unstack() {
  const visible = [...panels.entries()]
    .filter(([name, el]) => !el.hidden && !BRIEF_PANELS.has(name) && name !== "toasts" && !el.classList.contains("dragging"))
    .map(([, el]) => el);
  for (const el of visible) el.style.translate = "";
  const boxes = visible.map((el) => ({ el, r: el.getBoundingClientRect() })).sort((a, b) => a.r.top - b.r.top);
  const GAP = 8;
  for (let i = 0; i < boxes.length; i++) {
    const b = boxes[i];
    let shift = 0;
    for (let j = 0; j < i; j++) {
      const a = boxes[j];
      const sameColumn = a.r.left < b.r.right && b.r.left < a.r.right;
      const bottom = a.r.bottom + GAP;
      if (sameColumn && b.r.top + shift < bottom) shift = bottom - b.r.top;
    }
    if (shift > 0) {
      b.el.style.translate = `0 ${shift}px`;
      b.r = new DOMRect(b.r.left, b.r.top + shift, b.r.width, b.r.height);
    }
  }
}

/** The one-line versions of the panels, used while minimal mode is on. */
function renderMinimal(payload: HudPayload, minimal: boolean) {
  const snap = payload.hud;
  const p = (name: string) => panels.get(name)!;
  const q = snap.quantum;
  const eta = (s: number | null) => formatEta(s);
  setMini(p("quantum"), minimal && q?.source === "live" ? miniQuantum(q, eta(q.etaSeconds)) : null);
  setMini(p("contract"), minimal && snap.contract ? miniContract(snap.contract, $("contract-timer").textContent ?? "") : null);
  setMini(p("hauling"), minimal && snap.hauling ? miniHauling(snap.hauling) : null);
  setMini(p("perf"), minimal && snap.perf ? miniPerf(snap.perf) : null);
  setMini(p("trade"), minimal && payload.trade ? miniTrade(payload.trade) : null);
  if (minimal && snap.place) {
    const { place, marks } = miniLocation(snap.place);
    setMini(p("location"), [
      document.createTextNode(place),
      ...marks.map(([cls, text]) => {
        const el = document.createElement("span");
        el.className = `mark ${cls}`;
        el.textContent = text;
        return el;
      }),
    ]);
  } else {
    setMini(p("location"), null);
  }
}

// ---------- Interact mode and layout ----------

function applyLayout() {
  for (const [name, el] of panels) {
    // While editing, only the chosen situation's panels show.
    el.classList.toggle("off-profile", interact && !GROUP_PANELS[group].has(name));
    const off = layouts.isOff(group, name);
    el.classList.toggle("switched-off", off);
    if (off) el.hidden = true;
    const toggle = el.querySelector<HTMLButtonElement>(":scope > .panel-switch");
    if (toggle) {
      toggle.textContent = off ? "Off" : "On";
      toggle.setAttribute("aria-pressed", String(!off));
    }
    const pos = layouts.get(group, name);
    el.style.left = `${pos.x}%`;
    el.style.top = `${pos.y}%`;
  }
}

/** Panels anchored at their centre or right edge position themselves; the rest stay on screen. */
const SELF_ANCHORED = new Set(["banner", "title", "toasts"]);

/** Pulls a panel back in if a saved spot made for a wider screen pushes it off the right edge. */
function keepOnScreen() {
  for (const [name, el] of panels) {
    if (el.hidden || SELF_ANCHORED.has(name) || el.classList.contains("dragging")) continue;
    const want = (layouts.get(group, name).x / 100) * window.innerWidth;
    const fit = Math.max(0, Math.min(want, window.innerWidth - el.offsetWidth - 4));
    el.style.left = fit === want ? `${layouts.get(group, name).x}%` : `${fit}px`;
  }
}

/** A panel's box in % of the screen. */
function rectOf(el: HTMLElement): Rect {
  const r = el.getBoundingClientRect();
  return {
    left: (r.left / window.innerWidth) * 100,
    right: (r.right / window.innerWidth) * 100,
    top: (r.top / window.innerHeight) * 100,
    bottom: (r.bottom / window.innerHeight) * 100,
  };
}

/** Picks which situation's layout interact mode edits. */
function editGroup(next: LayoutGroup) {
  group = next;
  for (const b of document.querySelectorAll<HTMLButtonElement>("#profiles button")) {
    const g = b.dataset.group as LayoutGroup;
    b.classList.toggle("active", g === group);
    b.classList.toggle("live", g === liveGroup);
  }
  setText("profile-name", GROUP_LABELS[group]);
  applyLayout();
}

function buildProfiles() {
  const box = $("profiles");
  for (const g of GROUP_ORDER) {
    const b = document.createElement("button");
    b.type = "button";
    b.dataset.group = g;
    b.textContent = GROUP_SHORT[g];
    b.title = `Edit the ${GROUP_LABELS[g]} layout`;
    b.addEventListener("click", () => {
      pickedLayout = true;
      editGroup(g);
    });
    box.appendChild(b);
  }
}

function setInteract(on: boolean) {
  interact = on;
  // Open on the situation you're in now; back to it when done.
  pickedLayout = false;
  editGroup(liveGroup);
  document.body.classList.toggle("interact", on);
  if (!on && document.activeElement instanceof HTMLElement) document.activeElement.blur();
  $("interact-bar").hidden = !on;
  // Show sample text in empty panels so they can be placed.
  if (on) {
    for (const [name, el] of panels) {
      if (el.hidden) fillSample(name);
    }
  }
  void poll();
}

function fillSample(name: string) {
  if (name === "quantum") {
    setText("qt-dest", "Destination");
    setText("qt-eta", "1:23");
    setText("qt-arrive", formatClock(new Date(Date.now() + 83_000)));
    setText("qt-dist", "16.6 Gm");
  } else if (name === "hauling") {
    setText("haul-next", "Next stop");
  } else if (name === "latch") {
    setText("latch-dest", "Destination");
    setText("latch-eta", "2:41");
  } else if (name === "banner") {
    setText("banner-label", "Arrived at");
    setText("banner-text", "Destination");
    setText("banner-sub", "");
  } else if (name === "alerts") {
    const list = $("alert-list");
    if (!list.childElementCount) {
      const row = document.createElement("div");
      row.className = "alert caution";
      row.textContent = "Alerts";
      list.replaceChildren(row);
      list.dataset.key = "sample";
    }
  } else if (name === "toasts") {
    const list = $("toast-list");
    if (!list.querySelector(".toast")) {
      const el = document.createElement("div");
      el.className = "toast";
      el.dataset.id = "sample";
      el.textContent = "Event pop-ups";
      list.appendChild(el);
    }
  }
}

function enableDragging() {
  const zone = $("centre-zone");
  for (const [name, el] of panels) {
    el.addEventListener("pointerdown", (down) => {
      if (!interact || down.button !== 0) return;
      if ((down.target as HTMLElement).closest("input, button, form, li")) return;
      down.preventDefault();
      el.setPointerCapture(down.pointerId);
      el.classList.add("dragging");
      const brief = BRIEF_PANELS.has(name);
      if (!brief) zone.classList.add("show");
      const start = layouts.get(group, name);
      const startX = down.clientX;
      const startY = down.clientY;
      const move = (ev: PointerEvent) => {
        const x = start.x + ((ev.clientX - startX) / window.innerWidth) * 100;
        const y = start.y + ((ev.clientY - startY) / window.innerHeight) * 100;
        layouts.set(group, name, { x: clamp(x, 0, 99), y: clamp(y, 0, 99) });
        applyLayout();
        if (!brief) el.classList.toggle("in-centre", inCentre(rectOf(el)));
      };
      const up = () => {
        el.classList.remove("dragging", "in-centre");
        zone.classList.remove("show");
        el.removeEventListener("pointermove", move);
        el.removeEventListener("pointerup", up);
        el.removeEventListener("pointercancel", up);
        // Persistent panels keep the middle of the screen clear: nudge them out of it.
        if (!brief) {
          const pos = layouts.get(group, name);
          const out = nudgeOut(pos, rectOf(el));
          if (out !== pos) {
            layouts.set(group, name, { x: clamp(out.x, 0, 99), y: clamp(out.y, 0, 99) });
            applyLayout();
          }
        }
        void layouts.save();
      };
      el.addEventListener("pointermove", move);
      el.addEventListener("pointerup", up);
      el.addEventListener("pointercancel", up);
    });
  }
}

function clamp(v: number, lo: number, hi: number) {
  return Math.min(hi, Math.max(lo, v));
}

let currentSettings: Settings | null = null;

function applySettings(settings: Settings) {
  currentSettings = settings;
  hud.style.setProperty("--hud-opacity", String(settings.opacity));
  setText("interact-key", settings.hotkeys["interact"] ?? "");
}

// ---------- Start ----------

async function main() {
  await layouts.load();
  await notes.load();
  await listen("notes-tick", () => void notes.tickNext());
  applyLayout();
  enableDragging();

  try {
    applySettings((await invoke<SettingsPayload>("get_settings")).settings);
  } catch (err) {
    console.error("[overlay] get_settings failed", err);
  }

  await listen<boolean>("interact-mode", (e) => setInteract(e.payload));
  await listen<Settings>("settings-changed", (e) => applySettings(e.payload));
  await listen("layout-reset", async () => {
    await layouts.reset();
    applyLayout();
  });

  buildProfiles();
  // Every panel gets an on/off switch while editing.
  for (const [name, el] of panels) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "panel-switch";
    b.title = SHARED_PANELS.has(name) ? "Show or hide this in every layout" : "Show or hide this in this layout";
    b.addEventListener("click", (e) => {
      e.stopPropagation();
      layouts.toggleOff(group, name);
      applyLayout();
      void layouts.save();
      void poll();
    });
    el.appendChild(b);
  }
  // Shared panels say so while editing: moving them moves them in every profile.
  for (const name of SHARED_PANELS) {
    const tag = document.createElement("span");
    tag.className = "shared-tag";
    tag.textContent = "All profiles";
    panels.get(name)?.appendChild(tag);
  }
  $("toggle-minimal").addEventListener("click", () => void invoke("toggle_minimal"));
  $("done").addEventListener("click", () => void invoke("set_interact", { on: false }));
  // In interact mode the overlay has the keyboard. The keyboard hook normally handles the
  // interact key; if it's off, a bare key like Numpad0 still closes interact mode from here.
  document.addEventListener("keydown", (e) => {
    const key = currentSettings?.hotkeys["interact"] ?? "";
    if (!e.repeat && key === e.code && !e.ctrlKey && !e.altKey && !e.shiftKey && !e.metaKey) {
      e.preventDefault();
      void invoke("set_interact", { on: false });
    }
  });
  $("open-settings").addEventListener("click", () => void invoke("open_settings"));

  const initial = await invoke<HudPayload>("get_hud");
  setInteract(initial.interact);
  render(initial);
  setInterval(() => void poll(), POLL_MS);
}

void main();
