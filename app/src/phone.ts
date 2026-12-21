// Phone companion page, served by the PC app on the home network: a touch deck of game actions
// and a side of live info. It talks only to the PC app, never to the game directly. Game actions go
// through the official telemetry API, one per deliberate tap; nothing is ever sent by itself.

import type { HudPayload, Recap } from "./types";
import {
  ICONS,
  actionLabel,
  defaultDeck,
  iconFor,
  move,
  pageButtons,
  pageForContext,
  parseDeck,
  type ActionInfo,
  type Deck,
  type DeckButton,
  type DeckPage,
  type IconId,
} from "./phone/deck";
import { iconSvg } from "./phone/icons";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const TOKEN_KEY = "sc-hud-companion-token";
const PAGE_KEY = "sc-deck-page";
const AUTO_KEY = "sc-deck-auto";
const POLL_MS = 500;
/** Presses longer than this on a holdable action send a hold. */
const HOLD_AFTER_MS = 400;
const MAX_HOLD_MS = 10_000;
/** The game ignores the same action again within 200 ms. */
const REPEAT_MS = 200;

interface PhonePayload extends HudPayload {
  toggles: Record<string, boolean>;
  session: Recap | null;
}

let token = localStorage.getItem(TOKEN_KEY) ?? "";
let deck: Deck = defaultDeck();
/** The game's action list; null while the game isn't connected. */
let available: ActionInfo[] | null = null;
let connected: boolean | null = null;
let pageId = localStorage.getItem(PAGE_KEY) ?? "flight";
let auto = localStorage.getItem(AUTO_KEY) !== "off";
let editing = false;
let toggles: Record<string, boolean> = {};

// ---------- Talking to the PC ----------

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
  if (response.status === 204) return undefined as T;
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
  // The next poll loads the game's buttons, or keeps the stand-ins if the game is off.
  connected = null;
  void loadDeck();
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

async function loadDeck() {
  try {
    deck = parseDeck(await api<unknown>("/api/deck"));
  } catch {
    deck = defaultDeck();
  }
  if (!deck.pages.some((p) => p.id === pageId)) pageId = deck.pages[0].id;
  renderDeck();
}

let saveTimer = 0;
function saveDeck() {
  clearTimeout(saveTimer);
  saveTimer = window.setTimeout(async () => {
    try {
      await api("/api/deck", { method: "PUT", body: JSON.stringify(deck) });
      say("Saved on the PC", "ok");
    } catch (err) {
      say(err instanceof Error ? err.message : String(err), "bad");
    }
  }, 400);
}

let sayTimer = 0;
function say(text: string, kind: "ok" | "bad") {
  const el = $("action-error");
  el.textContent = text;
  el.className = `error ${kind}`;
  clearTimeout(sayTimer);
  if (kind === "ok") sayTimer = window.setTimeout(() => (el.textContent = ""), 1800);
}

// ---------- Deck ----------

function currentPage(): DeckPage {
  return deck.pages.find((p) => p.id === pageId) ?? deck.pages[0];
}

function setPage(id: string, byHand: boolean) {
  if (byHand) {
    auto = false;
    localStorage.setItem(AUTO_KEY, "off");
  }
  if (id === pageId && !byHand) return;
  pageId = id;
  localStorage.setItem(PAGE_KEY, id);
  renderDeck();
}

function renderPages() {
  const chips: HTMLElement[] = [];
  const autoChip = document.createElement("button");
  autoChip.type = "button";
  autoChip.className = "chip auto";
  autoChip.textContent = "Auto";
  autoChip.setAttribute("aria-pressed", String(auto));
  autoChip.title = "Switch pages by what you're doing in game";
  autoChip.addEventListener("click", () => {
    auto = !auto;
    localStorage.setItem(AUTO_KEY, auto ? "on" : "off");
    renderPages();
  });
  chips.push(autoChip);
  for (const page of deck.pages) {
    const chip = document.createElement("button");
    chip.type = "button";
    chip.className = "chip";
    chip.textContent = page.name;
    chip.setAttribute("aria-selected", String(page.id === pageId));
    chip.addEventListener("click", () => {
      if (editing && page.id === pageId) openPageSheet(page);
      else setPage(page.id, true);
    });
    chips.push(chip);
  }
  if (editing) {
    const add = document.createElement("button");
    add.type = "button";
    add.className = "chip add";
    add.textContent = "+ Page";
    add.addEventListener("click", () => {
      const page: DeckPage = { id: `p${Date.now().toString(36)}`, name: "New page", actions: [], fixed: true };
      deck.pages.push(page);
      saveDeck();
      setPage(page.id, true);
      openPageSheet(page);
    });
    chips.push(add);
  }
  $("pages").replaceChildren(...chips);
}

function renderDeck() {
  renderPages();
  const page = currentPage();
  const buttons = pageButtons(page, available);
  const grid = $("grid");
  const tiles: HTMLElement[] = buttons.map(tile);
  // A page made only of a game category has nothing to show until the game lists its actions.
  if (!available && buttons.length === 0 && !editing) {
    for (let i = 0; i < 6; i++) tiles.push(blankTile());
  }
  if (editing) tiles.push(addTile());
  grid.replaceChildren(...tiles);
  grid.classList.toggle("editing", editing);
  // Fresh pages fade in; lit states update in place on every poll (see lightButtons).
  grid.classList.remove("enter");
  void grid.offsetWidth;
  grid.classList.add("enter");

  const note = $("deck-note");
  if (!available) {
    note.hidden = false;
    note.textContent = "Buttons unlock when Star Citizen is running. They come from the game, so they appear by themselves once it's connected.";
  } else if (buttons.length === 0 && !editing) {
    note.hidden = false;
    note.textContent = "The game offers nothing for this page right now. Tap Edit to add buttons.";
  } else {
    note.hidden = true;
  }
  lightButtons();
}

function tile(b: DeckButton): HTMLElement {
  const key = document.createElement("button");
  key.type = "button";
  key.className = "key";
  key.dataset.action = b.name;
  key.innerHTML = `<span class="glyph">${iconSvg(iconFor(b.name, deck.icons))}</span><span class="label"></span><span class="state"></span><span class="fill"></span>`;
  key.querySelector(".label")!.textContent = actionLabel(b.name);
  if (b.info?.holdable) key.dataset.hold = "";
  if (editing) {
    key.addEventListener("click", () => openButtonSheet(b.name));
    return key;
  }
  if (!b.info) {
    key.disabled = true;
    return key;
  }
  wirePress(key, b.info);
  return key;
}

function blankTile(): HTMLElement {
  const el = document.createElement("span");
  el.className = "key blank";
  el.setAttribute("aria-hidden", "true");
  return el;
}

function addTile(): HTMLElement {
  const el = document.createElement("button");
  el.type = "button";
  el.className = "key add";
  el.innerHTML = `<span class="glyph"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 5v14M5 12h14"/></svg></span><span class="label">Add</span>`;
  el.addEventListener("click", openAddSheet);
  return el;
}

/** Lights each button the way the game shows its state; buttons without data stay neutral. */
function lightButtons() {
  for (const key of document.querySelectorAll<HTMLElement>(".key[data-action]")) {
    const on = toggles[key.dataset.action!];
    key.classList.toggle("on", on === true);
    key.classList.toggle("off", on === false);
    const state = key.querySelector(".state");
    if (state) state.textContent = on === undefined ? "" : on ? "On" : "Off";
  }
}

const lastSent = new Map<string, number>();

function wirePress(key: HTMLElement, a: ActionInfo) {
  let pressedAt = 0;
  const release = () => {
    key.classList.remove("down", "holding");
  };
  key.addEventListener("pointerdown", (event) => {
    if (event.button !== 0) return;
    pressedAt = performance.now();
    key.classList.add("down");
    if (a.holdable) key.classList.add("holding");
    navigator.vibrate?.(8);
  });
  // Scrolling or sliding off the button cancels: only a deliberate tap sends.
  key.addEventListener("pointercancel", () => {
    pressedAt = 0;
    release();
  });
  key.addEventListener("pointerleave", () => {
    pressedAt = 0;
    release();
  });
  key.addEventListener("pointerup", async () => {
    release();
    if (!pressedAt) return;
    const now = performance.now();
    const held = Math.round(now - pressedAt);
    pressedAt = 0;
    if (now - (lastSent.get(a.name) ?? -Infinity) < REPEAT_MS) return;
    lastSent.set(a.name, now);
    const holdMs = a.holdable && held > HOLD_AFTER_MS ? Math.min(held, MAX_HOLD_MS) : undefined;
    try {
      const result = await api<{ status: string }>("/api/action", { method: "POST", body: JSON.stringify({ name: a.name, holdMs }) });
      const ok = result.status.endsWith("_OK");
      flash(key, ok ? "ok" : "bad");
      if (ok) $("action-error").textContent = "";
      else say(result.status.replace("TRIGGER_GAME_ACTION_STATUS_", "").replace(/_/g, " ").toLowerCase(), "bad");
    } catch (err) {
      flash(key, "bad");
      say(err instanceof Error ? err.message : String(err), "bad");
    }
  });
}

function flash(el: HTMLElement, kind: "ok" | "bad") {
  if (kind === "bad") navigator.vibrate?.([30, 40, 30]);
  el.classList.remove("ok", "bad");
  void el.offsetWidth;
  el.classList.add(kind);
}

async function loadActions() {
  try {
    available = await api<ActionInfo[]>("/api/actions");
  } catch (err) {
    available = null;
    say(`${err instanceof Error ? err.message : String(err)}`, "bad");
  }
  renderDeck();
}

// ---------- Editing ----------

$("edit").addEventListener("click", () => {
  editing = !editing;
  $("edit").setAttribute("aria-pressed", String(editing));
  $("edit").textContent = editing ? "Done" : "Edit";
  renderDeck();
});

/** A page that follows a game category becomes a fixed list the first time it's edited by hand. */
function freeze(page: DeckPage) {
  if (page.fixed) return;
  if (available) page.actions = pageButtons(page, available).map((b) => b.name);
  page.fixed = true;
}

function openSheet(title: string, body: HTMLElement[]) {
  $("sheet-title").textContent = title;
  $("sheet-body").replaceChildren(...body);
  $("scrim").hidden = false;
  $("sheet").hidden = false;
  requestAnimationFrame(() => document.body.classList.add("sheet-open"));
}

function closeSheet() {
  document.body.classList.remove("sheet-open");
  window.setTimeout(() => {
    if (!document.body.classList.contains("sheet-open")) {
      $("sheet").hidden = true;
      $("scrim").hidden = true;
    }
  }, 240);
}

$("sheet-close").addEventListener("click", closeSheet);
$("scrim").addEventListener("click", closeSheet);

function button(text: string, onClick: () => void, className = "btn"): HTMLButtonElement {
  const b = document.createElement("button");
  b.type = "button";
  b.className = className;
  b.textContent = text;
  b.addEventListener("click", onClick);
  return b;
}

function openButtonSheet(name: string) {
  const page = currentPage();
  const icons = document.createElement("div");
  icons.className = "icon-pick";
  const current = iconFor(name, deck.icons);
  for (const id of ICONS) {
    const b = document.createElement("button");
    b.type = "button";
    b.innerHTML = iconSvg(id);
    b.setAttribute("aria-label", id);
    b.setAttribute("aria-pressed", String(id === current));
    b.addEventListener("click", () => {
      deck.icons[name] = id as IconId;
      saveDeck();
      renderDeck();
      for (const other of icons.children) other.setAttribute("aria-pressed", String(other === b));
    });
    icons.append(b);
  }
  const label = document.createElement("p");
  label.className = "hint";
  label.textContent = "Icon";
  const row = document.createElement("div");
  row.className = "sheet-row";
  const step = (dir: -1 | 1) => () => {
    freeze(page);
    page.actions = move(page.actions, page.actions.indexOf(name), dir);
    saveDeck();
    renderDeck();
  };
  row.append(
    button("Move left", step(-1)),
    button("Move right", step(1)),
    button(
      "Remove",
      () => {
        freeze(page);
        page.actions = page.actions.filter((a) => a !== name);
        saveDeck();
        renderDeck();
        closeSheet();
      },
      "btn danger",
    ),
  );
  openSheet(actionLabel(name), [label, icons, row]);
}

/** Every action the game offers; while it's off, the names the default deck knows. */
function allActions(): ActionInfo[] {
  if (available) return available;
  const names = new Set(defaultDeck().pages.flatMap((p) => p.actions));
  return [...names].map((name) => ({ name, category: "Known actions", holdable: false }));
}

function openAddSheet() {
  const page = currentPage();
  const search = document.createElement("input");
  search.type = "search";
  search.className = "field";
  search.placeholder = "Search";
  const list = document.createElement("div");
  list.className = "add-list";
  const draw = () => {
    const q = search.value.trim().toLowerCase();
    const onPage = new Set(pageButtons(page, available).map((b) => b.name));
    const groups = new Map<string, ActionInfo[]>();
    for (const a of allActions()) {
      if (q && !actionLabel(a.name).toLowerCase().includes(q) && !a.name.includes(q)) continue;
      const g = a.category || "Other";
      groups.set(g, [...(groups.get(g) ?? []), a]);
    }
    const out: HTMLElement[] = [];
    for (const [category, actions] of [...groups].sort(([x], [y]) => x.localeCompare(y))) {
      const h = document.createElement("h3");
      h.textContent = actionLabel(category);
      out.push(h);
      for (const a of actions) {
        const b = document.createElement("button");
        b.type = "button";
        b.className = "add-item";
        b.innerHTML = `${iconSvg(iconFor(a.name, deck.icons))}<span></span><b></b>`;
        b.querySelector("span")!.textContent = actionLabel(a.name);
        const added = onPage.has(a.name);
        b.querySelector("b")!.textContent = added ? "On page" : "Add";
        b.disabled = added;
        b.addEventListener("click", () => {
          freeze(page);
          page.actions = [...page.actions, a.name];
          saveDeck();
          renderDeck();
          draw();
        });
        out.push(b);
      }
    }
    if (!out.length) {
      const none = document.createElement("p");
      none.className = "hint";
      none.textContent = "Nothing matches.";
      out.push(none);
    }
    list.replaceChildren(...out);
  };
  search.addEventListener("input", draw);
  draw();
  const hint = document.createElement("p");
  hint.className = "hint";
  hint.textContent = available
    ? "Every action the game lets apps press. Combat actions aren't among them."
    : "The game isn't running, so only the actions this app already knows are listed.";
  openSheet(`Add to ${page.name}`, [search, hint, list]);
}

function openPageSheet(page: DeckPage) {
  const name = document.createElement("input");
  name.className = "field";
  name.value = page.name;
  name.maxLength = 24;
  name.setAttribute("aria-label", "Page name");
  name.addEventListener("change", () => {
    page.name = name.value.trim() || page.name;
    saveDeck();
    renderDeck();
  });
  const index = () => deck.pages.indexOf(page);
  const row = document.createElement("div");
  row.className = "sheet-row";
  row.append(
    button("Move left", () => {
      deck.pages = move(deck.pages, index(), -1);
      saveDeck();
      renderDeck();
    }),
    button("Move right", () => {
      deck.pages = move(deck.pages, index(), 1);
      saveDeck();
      renderDeck();
    }),
  );
  const del = button(
    "Delete page",
    () => {
      if (deck.pages.length < 2) return;
      deck.pages = deck.pages.filter((p) => p !== page);
      pageId = deck.pages[0].id;
      saveDeck();
      renderDeck();
      closeSheet();
    },
    "btn danger",
  );
  del.disabled = deck.pages.length < 2;
  let armed = false;
  const reset = button(
    "Reset the whole deck",
    () => {
      if (!armed) {
        armed = true;
        reset.textContent = "Tap again to reset";
        return;
      }
      deck = defaultDeck();
      pageId = deck.pages[0].id;
      saveDeck();
      renderDeck();
      closeSheet();
    },
    "btn ghost",
  );
  const tail = document.createElement("div");
  tail.className = "sheet-row";
  tail.append(del, reset);
  const hint = document.createElement("p");
  hint.className = "hint";
  hint.textContent = "The deck is saved on the PC, so every paired phone gets the same pages.";
  openSheet("Page", [name, row, tail, hint]);
}

// ---------- Views ----------

for (const tab of document.querySelectorAll<HTMLElement>(".views [data-view]")) {
  tab.addEventListener("click", () => {
    $("panes").dataset.view = tab.dataset.view!;
    for (const t of document.querySelectorAll(".views [data-view]")) t.setAttribute("aria-selected", String(t === tab));
  });
}

const fullscreen = $("fullscreen");
fullscreen.hidden = !document.documentElement.requestFullscreen;
fullscreen.addEventListener("click", () => {
  if (document.fullscreenElement) void document.exitFullscreen();
  else void document.documentElement.requestFullscreen().catch(() => undefined);
});

// ---------- Info ----------

function setText(id: string, text: string) {
  const el = $(id);
  if (el.textContent !== text) el.textContent = text;
}

function clock(seconds: number | null): string {
  if (seconds == null) return "--:--";
  const s = Math.max(0, Math.ceil(seconds));
  const h = Math.floor(s / 3600);
  const mm = String(Math.floor((s % 3600) / 60)).padStart(h ? 2 : 1, "0");
  const ss = String(s % 60).padStart(2, "0");
  return h ? `${h}:${mm}:${ss}` : `${mm}:${ss}`;
}

function distance(m: number | null): string {
  if (m == null) return "";
  if (m >= 1e9) return `${(m / 1e9).toFixed(1)} Gm`;
  if (m >= 1e6) return `${(m / 1e6).toFixed(1)} Mm`;
  if (m >= 1e3) return `${(m / 1e3).toFixed(1)} km`;
  return `${Math.round(m)} m`;
}

function money(n: number): string {
  return `${n >= 0 ? "+" : "−"}${Math.abs(Math.round(n)).toLocaleString("en-US")}`;
}

function meter(label: string, value: number | null, sub = ""): HTMLElement {
  const el = document.createElement("div");
  el.className = "meter";
  const v = value == null ? null : Math.max(0, Math.min(100, value));
  if (v != null && v <= 30) el.classList.add(v <= 15 ? "danger" : "caution");
  el.style.setProperty("--v", String(v ?? 0));
  el.innerHTML = `<span class="m-label"></span><b class="figure"></b><span class="bar"></span><small></small>`;
  el.querySelector(".m-label")!.textContent = label;
  el.querySelector("b")!.textContent = v == null ? "--" : `${Math.round(v)}%`;
  el.querySelector("small")!.textContent = sub;
  return el;
}

function stat(label: string, value: string): HTMLElement {
  const el = document.createElement("div");
  el.className = "stat";
  el.innerHTML = `<b class="figure"></b><span></span>`;
  el.querySelector("b")!.textContent = value;
  el.querySelector("span")!.textContent = label;
  return el;
}

function keyed(el: HTMLElement, key: string, build: () => HTMLElement[]) {
  if (el.dataset.key === key) return;
  el.dataset.key = key;
  el.replaceChildren(...build());
}

function render(p: PhonePayload) {
  const hud = p.hud;
  const isConnected = p.link.status === "connected";
  if (isConnected !== connected) {
    connected = isConnected;
    if (isConnected) void loadActions();
    else {
      available = null;
      renderDeck();
    }
  }
  toggles = p.toggles ?? {};
  lightButtons();

  $("link-dot").className = `dot ${isConnected ? "ok" : "bad"}`;
  setText("link-text", isConnected ? "Connected" : p.gameRunning ? "Game starting…" : "Game not running");
  setText("place", hud.location[hud.location.length - 1] ?? "");

  if (auto && isConnected) {
    const want = pageForContext(hud.context, hud.operatorMode, deck.pages);
    if (want && want !== pageId) setPage(want, false);
  }

  const alerts = $("alerts");
  alerts.hidden = hud.alerts.length === 0;
  keyed(alerts, hud.alerts.map((a) => `${a.level}${a.text}`).join("|"), () =>
    hud.alerts.map((a) => {
      const row = document.createElement("div");
      row.className = `alert ${a.level}`;
      row.textContent = a.text;
      return row;
    }),
  );
  const count = $("alert-count");
  count.hidden = hud.alerts.length === 0;
  count.textContent = String(hud.alerts.length);

  const q = hud.quantum;
  $("quantum").hidden = !q;
  if (q) {
    setText("qt-phase", q.phase === "aligning" ? "Aligning" : "In transit");
    setText("qt-dest", q.destination);
    setText("qt-eta", clock(q.etaSeconds));
    $("qt-dist-row").hidden = q.distanceM == null;
    setText("qt-dist", distance(q.distanceM));
  }

  const c = hud.contract;
  $("contract").hidden = !c;
  if (c) {
    setText("contract-title", c.title);
    setText("contract-obj", c.objective ?? "");
    setText("contract-count", c.total > 0 ? `${c.done}/${c.total}` : "");
    const left = c.endsAtMs != null ? (c.endsAtMs - hud.gameTimeMs) / 1000 : null;
    $("contract-ends-row").hidden = left == null;
    setText("contract-ends", clock(left));
  }

  const h = hud.hauling;
  $("hauling").hidden = !h;
  if (h) {
    setText("haul-profit", `${money(h.profit)} aUEC`);
    setText("haul-next", h.next ?? "Done");
    const stops = h.stops.filter((s) => !s.done).slice(0, 4);
    keyed($("haul-stops"), JSON.stringify(stops), () =>
      stops.map((s) => {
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

  const where = hud.place;
  $("where").hidden = !where || where.path.length === 0;
  if (where && where.path.length) {
    setText("where-place", where.path[where.path.length - 1]);
    setText("where-path", where.path.slice(0, -1).join(" › "));
    keyed($("where-chips"), `${where.jurisdiction}|${where.armistice}|${where.crimeStat}`, () => {
      const chips: HTMLElement[] = [];
      const chip = (text: string, tone = "") => {
        const el = document.createElement("span");
        el.className = `tag ${tone}`;
        el.textContent = text;
        chips.push(el);
      };
      if (where.jurisdiction) chip(where.jurisdiction);
      if (where.armistice) chip("Armistice zone", "good");
      if (where.crimeStat > 0) chip(`CrimeStat ${where.crimeStat}`, "danger");
      return chips;
    });
  }

  const r = hud.ranges;
  $("ship").hidden = !hud.ship;
  if (hud.ship) {
    setText("ship-name", hud.ship.name || hud.ship.className);
    keyed($("ship-meters"), JSON.stringify(r), () => [
      meter("Fuel", r.fuel, r.fuelRangeM != null ? `${distance(r.fuelRangeM)} range` : r.fuelSeconds != null ? `${clock(r.fuelSeconds)} left` : ""),
      meter("Quantum fuel", r.quantumFuel, r.quantumRangeM != null ? `${distance(r.quantumRangeM)} range` : ""),
    ]);
  }

  const v = hud.vitals;
  $("vitals").hidden = !v;
  if (v) {
    keyed($("vital-meters"), JSON.stringify(v), () => [
      meter("Health", v.health),
      meter("Oxygen", v.oxygen ?? r.oxygen, r.oxygenSeconds != null ? `${clock(r.oxygenSeconds)} left` : ""),
      meter("Food", v.hunger),
      meter("Drink", v.thirst),
    ]);
  }

  const s = p.session;
  $("session").hidden = !s;
  if (s) {
    const net = Object.values(s.earnings).reduce((sum, n) => sum + (n ?? 0), 0);
    keyed($("session-stats"), JSON.stringify([s.playedMs, net, s.contractsCompleted, s.jumps, s.deaths]), () => [
      stat("Played", clock(s.playedMs / 1000)),
      stat("aUEC", money(net)),
      stat("Contracts", String(s.contractsCompleted)),
      stat("QT jumps", String(s.jumps)),
      stat("Deaths", String(s.deaths)),
    ]);
  }

  const anything = [q, c, h, where?.path.length, hud.ship, v, s].some(Boolean);
  $("info-note").hidden = anything;
}

async function poll() {
  if (!token) return;
  try {
    render(await api<PhonePayload>("/api/hud"));
  } catch (err) {
    setText("link-text", err instanceof Error ? err.message : "Lost the PC app");
    $("link-dot").className = "dot bad";
  }
}

renderDeck();
setInterval(() => void poll(), POLL_MS);
void poll();
if (!qrKey) {
  if (token) showApp();
  else showPairing();
}
