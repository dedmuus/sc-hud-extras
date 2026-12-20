// The overlay window: polls the HUD state and draws the panels. Display only.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { load, type Store } from "@tauri-apps/plugin-store";
import { HIDDEN_CONTEXTS, linkText, type HudPayload, type Settings, type SettingsPayload } from "./types";

const POLL_MS = 100;
const LAYOUT_KEY = "panels";

/** Default positions in % of the screen. The banner is anchored at its top centre. */
const DEFAULT_LAYOUT: Record<string, { x: number; y: number }> = {
  banner: { x: 50, y: 9 },
  quantum: { x: 74, y: 34 },
  latch: { x: 3, y: 12 },
};

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const hud = $("hud");
const panels = new Map<string, HTMLElement>();
document.querySelectorAll<HTMLElement>("[data-panel]").forEach((el) => panels.set(el.dataset.panel!, el));

let layout: Record<string, { x: number; y: number }> = { ...DEFAULT_LAYOUT };
let store: Store | null = null;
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
  if (el.hidden === !visible) return;
  el.hidden = !visible;
}

// ---------- Drawing ----------

let lastBannerSeq = -1;

function render(payload: HudPayload) {
  const { hud: snap, link } = payload;

  hud.classList.toggle("faded", HIDDEN_CONTEXTS.has(snap.context) && !interact);
  hud.classList.toggle("hidden", payload.hidden && !interact);

  // Quantum panel (seated) and on-foot timer (latched).
  const q = snap.quantum;
  const live = q?.source === "live" ? q : null;
  const latch = q?.source === "latch" ? q : null;

  show("quantum", live != null);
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

  show("latch", latch != null);
  const latchEl = panels.get("latch")!;
  latchEl.classList.toggle("heads-up", latch?.headsUp === true);
  $("latch-note").hidden = !(latch?.headsUp === true);
  if (latch) {
    setText("latch-dest", latch.destination);
    setText("latch-eta", formatEta(latch.etaSeconds));
  }

  // Arrival banner.
  const banner = snap.banner;
  const bannerEl = panels.get("banner")!;
  show("banner", banner != null);
  if (banner) {
    const warn = banner.kind === "check_position";
    bannerEl.classList.toggle("warn", warn);
    setText("banner-label", warn ? `${banner.place}` : "Arrived at");
    setText("banner-text", warn ? banner.text : banner.place);
    setText("banner-sub", warn ? "" : banner.confirmed ? "Location confirmed" : "");
    if (banner.seq !== lastBannerSeq) {
      lastBannerSeq = banner.seq;
      bannerEl.classList.remove("enter");
      void bannerEl.offsetWidth; // restart the animation
      bannerEl.classList.add("enter");
    }
  }

  if (interact) {
    const status = $("link-status");
    status.textContent = linkText(link);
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

// ---------- Interact mode and layout ----------

function applyLayout() {
  for (const [name, el] of panels) {
    const pos = layout[name] ?? DEFAULT_LAYOUT[name];
    el.style.left = `${pos.x}%`;
    el.style.top = `${pos.y}%`;
  }
}

async function loadLayout() {
  try {
    store = await load("layout.json");
    const saved = await store.get<Record<string, { x: number; y: number }>>(LAYOUT_KEY);
    if (saved) layout = { ...DEFAULT_LAYOUT, ...saved };
  } catch (err) {
    console.error("[overlay] could not load layout", err);
  }
  applyLayout();
}

async function saveLayout() {
  try {
    await store?.set(LAYOUT_KEY, layout);
    await store?.save();
  } catch (err) {
    console.error("[overlay] could not save layout", err);
  }
}

function setInteract(on: boolean) {
  interact = on;
  document.body.classList.toggle("interact", on);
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
  } else if (name === "latch") {
    setText("latch-dest", "Destination");
    setText("latch-eta", "2:41");
  } else if (name === "banner") {
    setText("banner-label", "Arrived at");
    setText("banner-text", "Destination");
    setText("banner-sub", "");
  }
}

function enableDragging() {
  for (const [name, el] of panels) {
    el.addEventListener("pointerdown", (down) => {
      if (!interact || down.button !== 0) return;
      down.preventDefault();
      el.setPointerCapture(down.pointerId);
      el.classList.add("dragging");
      const start = layout[name] ?? DEFAULT_LAYOUT[name];
      const startX = down.clientX;
      const startY = down.clientY;
      const move = (ev: PointerEvent) => {
        const x = start.x + ((ev.clientX - startX) / window.innerWidth) * 100;
        const y = start.y + ((ev.clientY - startY) / window.innerHeight) * 100;
        layout[name] = { x: clamp(x, 0, 99), y: clamp(y, 0, 99) };
        applyLayout();
      };
      const up = () => {
        el.classList.remove("dragging");
        el.removeEventListener("pointermove", move);
        el.removeEventListener("pointerup", up);
        el.removeEventListener("pointercancel", up);
        void saveLayout();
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

function applySettings(settings: Settings) {
  hud.style.setProperty("--hud-opacity", String(settings.opacity));
  setText("interact-key", settings.hotkeys["interact"] ?? "");
}

// ---------- Start ----------

async function main() {
  await loadLayout();
  enableDragging();

  try {
    applySettings((await invoke<SettingsPayload>("get_settings")).settings);
  } catch (err) {
    console.error("[overlay] get_settings failed", err);
  }

  await listen<boolean>("interact-mode", (e) => setInteract(e.payload));
  await listen<Settings>("settings-changed", (e) => applySettings(e.payload));
  await listen("layout-reset", () => {
    layout = { ...DEFAULT_LAYOUT };
    applyLayout();
    void saveLayout();
  });

  $("done").addEventListener("click", () => void invoke("set_interact", { on: false }));
  $("open-settings").addEventListener("click", () => void invoke("open_settings"));

  const initial = await invoke<HudPayload>("get_hud");
  setInteract(initial.interact);
  render(initial);
  setInterval(() => void poll(), POLL_MS);
}

void main();
