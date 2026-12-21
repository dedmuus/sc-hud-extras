// The settings window: hotkeys, passphrase fallback, game folder, opacity.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { linkText, type HotkeyAction, type HotkeyIssue, type HudPayload, type Settings, type SettingsPayload, type UpdateStatus } from "./types";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

let actions: HotkeyAction[] = [];
let draft: Settings;
let capturing: HTMLInputElement | null = null;
let blockingErrors = false;

const MODIFIER_CODES = new Set([
  "ControlLeft", "ControlRight", "ShiftLeft", "ShiftRight", "AltLeft", "AltRight", "MetaLeft", "MetaRight",
]);

/** Turns a key press into the shortcut text the Rust side parses, for example "Ctrl+Shift+O". */
function accelerator(e: KeyboardEvent): string | null {
  if (MODIFIER_CODES.has(e.code)) return null;
  let key = e.code;
  if (key.startsWith("Key")) key = key.slice(3);
  else if (key.startsWith("Digit")) key = key.slice(5);
  const parts: string[] = [];
  if (e.ctrlKey) parts.push("Ctrl");
  if (e.altKey) parts.push("Alt");
  if (e.shiftKey) parts.push("Shift");
  if (e.metaKey) parts.push("Super");
  parts.push(key);
  return parts.join("+");
}

function renderHotkeys() {
  const box = $("hotkeys");
  box.replaceChildren();
  for (const action of actions) {
    const row = document.createElement("div");
    row.className = "hotkey-row";
    row.innerHTML = `
      <label class="hotkey-label"></label>
      <input class="field hotkey" readonly />
      <div class="issues" aria-live="polite"></div>`;
    const input = row.querySelector<HTMLInputElement>("input")!;
    const label = row.querySelector<HTMLLabelElement>("label")!;
    label.textContent = action.label;
    input.id = `hotkey-${action.id}`;
    label.htmlFor = input.id;
    input.dataset.id = action.id;
    input.value = draft.hotkeys[action.id] ?? "";
    input.addEventListener("focus", () => startCapture(input));
    input.addEventListener("blur", () => stopCapture(input));
    input.addEventListener("keydown", (e) => onCaptureKey(e, input));
    row.querySelector<HTMLElement>(".issues")!.dataset.id = action.id;
    box.appendChild(row);
  }
}

async function startCapture(input: HTMLInputElement) {
  capturing = input;
  input.classList.add("capturing");
  input.dataset.before = input.value;
  input.value = "Press keys…";
  // Registered hotkeys never reach this window, so pause them while recording.
  await invoke("suspend_hotkeys").catch(() => {});
}

async function stopCapture(input: HTMLInputElement) {
  if (capturing !== input) return;
  capturing = null;
  input.classList.remove("capturing");
  if (input.value === "Press keys…") input.value = input.dataset.before ?? "";
  await invoke("resume_hotkeys").catch(() => {});
}

function onCaptureKey(e: KeyboardEvent, input: HTMLInputElement) {
  // Plain Tab moves on, so the form stays usable from the keyboard.
  if (e.code === "Tab" && !e.ctrlKey && !e.altKey && !e.metaKey) return;
  e.preventDefault();
  if (e.code === "Escape" && !e.ctrlKey && !e.altKey && !e.shiftKey) {
    input.value = input.dataset.before ?? "";
    input.blur();
    return;
  }
  const combo = accelerator(e);
  if (!combo) return;
  input.value = combo;
  draft.hotkeys[input.dataset.id!] = combo;
  input.dataset.before = combo;
  input.blur();
  // A new key applies at once when it works; a clash stays shown until it's fixed.
  void validate().then(() => {
    if (!blockingErrors) changed();
  });
}

function showIssues(issues: HotkeyIssue[]) {
  document.querySelectorAll<HTMLElement>(".issues").forEach((box) => {
    box.replaceChildren();
    for (const issue of issues.filter((i) => i.id === box.dataset.id)) {
      const p = document.createElement("p");
      p.className = `issue ${issue.level === "error" ? "issue-error" : "issue-warning"}`;
      p.textContent = issue.message;
      box.appendChild(p);
    }
  });
  blockingErrors = issues.some((i) => i.level === "error");
}

async function validate() {
  showIssues(await invoke<HotkeyIssue[]>("check_hotkeys", { hotkeys: draft.hotkeys }));
}

// Every change saves on its own, a moment after the last click, so a burst of clicks is one save.
let saveTimer = 0;
function changed(): void {
  window.clearTimeout(saveTimer);
  saveTimer = window.setTimeout(() => void save(), 250);
}

async function save() {
  draft.manualPassphrase = $<HTMLInputElement>("passphrase").value.trim();
  draft.gameFolder = $<HTMLInputElement>("game-folder").value.trim();
  const port = Number($<HTMLInputElement>("companion-port").value);
  draft.companionPort = Number.isInteger(port) && port >= 1024 && port <= 65535 ? port : 8787;
  const status = $("save-status");
  try {
    const warnings = await invoke<HotkeyIssue[]>("save_settings", { settings: draft });
    showIssues(warnings);
    status.textContent = warnings.some((w) => w.level === "error") ? "Saved, with a problem shown on the page" : "Saved";
    status.classList.remove("flash", "error");
    void status.offsetWidth;
    status.classList.add("flash");
    void refreshProfile();
  } catch (err) {
    if (Array.isArray(err)) {
      showIssues(err as HotkeyIssue[]);
      status.textContent = "Not saved: fix the problem shown on the page";
      status.classList.remove("flash");
      status.classList.add("error");
    } else {
      status.textContent = `Not saved: ${String(err)}`;
      status.classList.remove("flash");
      status.classList.add("error");
    }
  }
}

async function refreshProfile() {
  try {
    const result = await invoke<{ found: boolean; message: string }>("profile_passphrase_status", {
      gameFolder: $<HTMLInputElement>("game-folder").value.trim(),
    });
    $("profile-status").textContent = result.message;
  } catch (err) {
    $("profile-status").textContent = `Couldn't check the game profile: ${String(err)}`;
  }
}

const TOGGLES: [string, keyof Settings][] = [
  ["follow-ship", "followShipColor"],
  ["alert-only", "alertOnly"],
  ["minimal", "minimal"],
  ["keyboard-hook", "keyboardHook"],
  ["companion", "companion"],
  ["streamer", "streamerMode"],
  ["hide-capture", "hideFromCapture"],
  ["autostart", "autostart"],
  ["follow-game", "followGame"],
  ["show-contract", "showContract"],
  ["show-location", "showLocation"],
  ["show-perf", "showPerf"],
  ["arrival-banner", "arrivalBanner"],
  ["hauling-mode", "haulingMode"],
  ["hauling-auto", "haulingAuto"],
];

function renderToggles() {
  for (const [id, key] of TOGGLES) $<HTMLInputElement>(id).checked = draft[key] as boolean;
  document.querySelectorAll<HTMLInputElement>('input[name="vitals"]').forEach((r) => {
    r.checked = r.value === draft.vitalsMode;
  });
  document.querySelectorAll<HTMLInputElement>('input[name="arrival-style"]').forEach((r) => {
    r.checked = r.value === draft.arrivalStyle;
  });
  $<HTMLInputElement>("range-warn").value = String(draft.rangeWarnPercent);
  $<HTMLInputElement>("vitals-low").value = String(draft.vitalsLowPercent);
  $<HTMLInputElement>("memory-warn").value = String(draft.memoryWarnPercent);
}

let currentShip: { key: string; name: string } | null = null;

function renderShipColors() {
  const list = $("ship-color-list");
  list.replaceChildren(
    ...Object.entries(draft.shipColors).map(([ship, color]) => {
      const li = document.createElement("li");
      const chip = document.createElement("span");
      chip.className = "chip";
      chip.style.background = color;
      const name = document.createElement("span");
      name.className = "name";
      name.textContent = ship;
      const remove = document.createElement("button");
      remove.type = "button";
      remove.textContent = "Remove";
      remove.setAttribute("aria-label", `Remove the colour for ${ship}`);
      remove.addEventListener("click", () => {
        delete draft.shipColors[ship];
        renderShipColors();
        changed();
      });
      li.append(chip, name, remove);
      return li;
    }),
  );
}

interface CompanionInfo {
  running: boolean;
  url: string | null;
  qrSvg: string | null;
  pin: string;
  paired: number;
  error: string | null;
  otherUrls?: string[];
  vpn?: boolean;
}

let lastQr = "";
function showCompanion(info: CompanionInfo) {
  $("companion-box").hidden = !info.running || !info.url;
  // The phone link starts on Save (it doesn't need the game). Until then, say so.
  const wanted = $<HTMLInputElement>("companion").checked;
  const wait = $("companion-wait");
  wait.hidden = !wanted || (info.running && !!info.url) || !!info.error;
  wait.textContent = info.running
    ? "Looking for this PC's address on your home network…"
    : "Starting the phone link… The QR code and PIN appear here; the game doesn't need to be running.";
  if ((info.qrSvg ?? "") !== lastQr) {
    lastQr = info.qrSvg ?? "";
    // The SVG is made by the app's own QR encoder from its own address.
    $("companion-qr").innerHTML = lastQr;
  }
  $("companion-url").textContent = info.url ?? "";
  const others = $("companion-others");
  others.hidden = !info.running || !info.otherUrls?.length;
  others.textContent = info.otherUrls?.length ? `If that address doesn't load, try: ${info.otherUrls.join(", ")}` : "";
  $("companion-vpn").hidden = !info.running || !info.vpn;
  $("companion-help").hidden = !info.running;
  $("companion-pin").textContent = info.pin;
  $("companion-paired").textContent = info.paired === 1 ? "1 phone paired." : `${info.paired} phones paired.`;
  const error = $("companion-error");
  error.hidden = !info.error;
  error.textContent = info.error ?? "";
}

async function refreshCompanion() {
  try {
    showCompanion(await invoke<CompanionInfo>("companion_info"));
  } catch (err) {
    console.error("[settings] companion_info failed", err);
  }
}

// ---------- Hub pages ----------

const PAGE_NAMES: Record<string, string> = {
  home: "Home", sessions: "Sessions", connection: "Connection", hotkeys: "Hotkeys", look: "Look",
  panels: "Panels", modes: "Modes", phone: "Phone", startup: "Startup", updates: "Updates", about: "About",
};

function showPage(page: string): void {
  if (!(page in PAGE_NAMES)) page = "home";
  let i = 0;
  document.querySelectorAll<HTMLElement>("[data-page]").forEach((el) => {
    el.hidden = el.dataset.page !== page;
    if (!el.hidden) el.style.setProperty("--i", String(Math.min(i++, 4)));
  });
  document.querySelectorAll<HTMLElement>("[data-go]").forEach((el) => el.classList.toggle("active", el.dataset.go === page));
  $("page-title").textContent = PAGE_NAMES[page];
  showQuickKeys();
  if (page === "sessions") $<HTMLIFrameElement>("recap-frame").src = "recap.html?embed&" + Date.now();
  document.querySelector(".scroll")?.scrollTo(0, 0);
}

function wireHub(): void {
  document.querySelectorAll<HTMLElement>("[data-go]").forEach((el) =>
    el.addEventListener("click", () => showPage(el.dataset.go ?? "home")),
  );
  void listen<string>("hub-page", (e) => showPage(e.payload));
  showPage(location.hash.slice(1) || "home");
  document.querySelectorAll<HTMLElement>("[data-quick]").forEach((el) =>
    el.addEventListener("click", async () => {
      const name = el.dataset.quick!;
      await invoke("quick_toggle", { name });
      // Keep the unsaved settings in step, so Save doesn't undo the switch.
      if (name !== "hidden") (draft as unknown as Record<string, boolean>)[name] = !(draft as unknown as Record<string, boolean>)[name];
      void refreshLink();
    }),
  );
  $("edit-layout").addEventListener("click", () => {
    void getCurrentWindow().minimize();
    void invoke("quick_toggle", { name: "layout" });
  });
  // Two clicks: the first asks, so a stray click doesn't throw away a layout.
  const reset = $<HTMLButtonElement>("reset-layout");
  let armed = 0;
  reset.addEventListener("click", () => {
    if (!armed) {
      reset.textContent = "Click again to reset";
      armed = window.setTimeout(() => {
        armed = 0;
        reset.textContent = "Reset panel positions";
      }, 4000);
      return;
    }
    window.clearTimeout(armed);
    armed = 0;
    reset.textContent = "Panel positions reset";
    void invoke("quick_toggle", { name: "resetLayout" });
    window.setTimeout(() => (reset.textContent = "Reset panel positions"), 2000);
  });
}

function showQuickKeys(): void {
  document.querySelectorAll<HTMLElement>("kbd[data-key]").forEach((el) => {
    const key = draft.hotkeys[el.dataset.key!] ?? "";
    el.textContent = key.replace(/^Numpad/, "Num ");
    el.hidden = !key;
  });
}

function showQuick(p: HudPayload): void {
  const state: Record<string, boolean> = {
    hidden: !p.hidden, minimal: p.minimal, alertOnly: p.alertOnly, haulingMode: p.haulingMode,
    showNotes: p.showNotes, streamerMode: p.streamer,
  };
  document.querySelectorAll<HTMLElement>("[data-quick]").forEach((el) => {
    const on = state[el.dataset.quick!];
    el.classList.toggle("on", on);
    el.querySelector("span")!.textContent = el.dataset.quick === "hidden" ? (on ? "Shown" : "Hidden") : on ? "On" : "Off";
  });
}

async function refreshLink() {
  try {
    const payload = await invoke<HudPayload>("get_hud");
    const ship = payload.hud.ship;
    const key = ship ? ship.className || ship.name : null;
    if (key !== (currentShip?.key ?? null)) {
      currentShip = ship && key ? { key, name: ship.name } : null;
      $("ship-name").textContent = currentShip ? `${currentShip.name} (${currentShip.key})` : "None (sit in a ship)";
      $<HTMLInputElement>("ship-color").disabled = !currentShip;
      $<HTMLButtonElement>("ship-color-set").disabled = !currentShip;
      if (currentShip) $<HTMLInputElement>("ship-color").value = draft.shipColors[key!] ?? payload.color;
    }
    $("fullscreen-hint").hidden = !payload.fullscreenHint;
    $("game-status").textContent = payload.link.mock
      ? "Mock mode: the game check is off."
      : payload.gameRunning
        ? "Star Citizen is running."
        : "Star Citizen isn't running.";
    $("link-status").textContent = linkText(payload.link);
    $("home-link").textContent = linkText(payload.link);
    $("home-game").textContent = $("game-status").textContent ?? "";
    for (const id of ["link-dot", "home-dot"]) {
      const dot = $(id);
      dot.classList.toggle("ok", payload.link.status === "connected");
      dot.classList.toggle("bad", payload.link.status === "unauthenticated" || payload.link.status === "no_passphrase");
    }
    showQuick(payload);
  } catch {
    // The next tick tries again.
  }
}

function showOpacity(value: number) {
  $("opacity-value").textContent = `${Math.round(value * 100)}%`;
  const fill = ((value - 0.2) / 0.8) * 100;
  $("opacity").style.setProperty("--fill", `${fill.toFixed(1)}%`);
}

function wireTitleBar() {
  const win = getCurrentWindow();
  $("win-min").addEventListener("click", () => void win.minimize());
  $("win-close").addEventListener("click", () => void win.close());
  document.addEventListener("keydown", (e) => {
    if (e.code === "Escape" && !capturing && !(e.target instanceof HTMLInputElement)) void win.close();
  });
}

// Updates: the check at start needs the player's yes (it uses the internet); installing is
// always a click here.
function showUpdate(u: UpdateStatus): void {
  $("update-current").textContent = u.current;
  $("about-version").textContent = `v${u.current}`;
  const state = u.installing
    ? "Downloading and installing… the app restarts when done."
    : u.checking
      ? "Checking…"
      : u.error
        ? u.error
        : u.available
          ? `Version ${u.available} is available.`
          : u.upToDate
            ? "You have the newest version."
            : "Not checked yet.";
  $("update-state").textContent = state;
  $("update-install").hidden = !u.available || u.installing;
  ($<HTMLButtonElement>("update-now")).disabled = u.checking || u.installing;
  const notes = $("update-notes");
  notes.hidden = !u.available || !u.notes;
  notes.textContent = u.notes ?? "";
}

function wireUpdates(): void {
  const box = $<HTMLInputElement>("update-check");
  box.checked = draft.updateCheck === "on";
  $("update-consent").hidden = draft.updateCheck !== "ask";
  const decide = (on: boolean) => {
    draft.updateCheck = on ? "on" : "off";
    box.checked = on;
    $("update-consent").hidden = true;
    changed();
  };
  box.addEventListener("change", () => decide(box.checked));
  $("update-allow").addEventListener("click", () => decide(true));
  $("update-deny").addEventListener("click", () => decide(false));
  $("update-now").addEventListener("click", async () => {
    showUpdate({ ...(await invoke<UpdateStatus>("update_status")), checking: true });
    showUpdate(await invoke<UpdateStatus>("check_updates"));
  });
  $("update-install").addEventListener("click", async () => {
    showUpdate({ ...(await invoke<UpdateStatus>("update_status")), installing: true });
    try {
      await invoke("install_update");
    } catch {
      // The status carries the error.
    }
    showUpdate(await invoke<UpdateStatus>("update_status"));
  });
  void invoke<UpdateStatus>("update_status").then(showUpdate);
}

async function main() {
  wireTitleBar();
  const payload = await invoke<SettingsPayload>("get_settings");
  actions = payload.actions;
  draft = structuredClone(payload.settings);

  $<HTMLInputElement>("passphrase").value = draft.manualPassphrase;
  $<HTMLInputElement>("game-folder").value = draft.gameFolder;
  $<HTMLInputElement>("companion-port").value = String(draft.companionPort);
  $<HTMLInputElement>("uex-prices").checked = draft.uexPrices;
  const opacity = $<HTMLInputElement>("opacity");
  opacity.value = String(draft.opacity);
  showOpacity(draft.opacity);
  opacity.addEventListener("input", () => {
    draft.opacity = Number(opacity.value);
    showOpacity(draft.opacity);
    void invoke("set_opacity", { opacity: draft.opacity });
  });
  opacity.addEventListener("change", () => changed());

  renderHotkeys();
  renderToggles();
  renderShipColors();
  // UEX prices use the internet: ask before turning them on.
  const uex = $<HTMLInputElement>("uex-prices");
  uex.addEventListener("change", () => {
    if (uex.checked) {
      uex.checked = false;
      $("uex-consent").hidden = false;
    } else {
      draft.uexPrices = false;
      changed();
    }
  });
  document.querySelectorAll<HTMLInputElement>('input[name="arrival-style"]').forEach((r) =>
    r.addEventListener("change", () => {
      draft.arrivalStyle = r.value as Settings["arrivalStyle"];
      changed();
    }),
  );
  wireUpdates();
  wireHub();
  $("uex-allow").addEventListener("click", () => {
    draft.uexPrices = true;
    uex.checked = true;
    $("uex-consent").hidden = true;
    changed();
  });
  $("uex-deny").addEventListener("click", () => {
    $("uex-consent").hidden = true;
  });
  for (const [id, key] of TOGGLES) {
    $<HTMLInputElement>(id).addEventListener("change", (e) => {
      (draft[key] as boolean) = (e.target as HTMLInputElement).checked;
      changed();
    });
  }
  document.querySelectorAll<HTMLInputElement>('input[name="vitals"]').forEach((r) =>
    r.addEventListener("change", () => {
      draft.vitalsMode = r.value as Settings["vitalsMode"];
      changed();
    }),
  );
  for (const [id, key] of [["range-warn", "rangeWarnPercent"], ["memory-warn", "memoryWarnPercent"], ["vitals-low", "vitalsLowPercent"]] as const) {
    $<HTMLInputElement>(id).addEventListener("change", (e) => {
      const value = Number((e.target as HTMLInputElement).value);
      if (Number.isFinite(value)) draft[key] = value;
      changed();
    });
  }
  $("ship-color-set").addEventListener("click", () => {
    if (!currentShip) return;
    draft.shipColors[currentShip.key] = $<HTMLInputElement>("ship-color").value;
    renderShipColors();
    changed();
  });
  // Hotkeys and the tray can flip modes while this window is open.
  await listen<Settings>("settings-changed", (e) => {
    draft.alertOnly = e.payload.alertOnly;
    draft.minimal = e.payload.minimal;
    draft.streamerMode = e.payload.streamerMode;
    draft.haulingMode = e.payload.haulingMode;
    draft.showNotes = e.payload.showNotes;
    renderToggles();
  });
  await validate();

  $("reset-hotkeys").addEventListener("click", () => {
    for (const action of actions) draft.hotkeys[action.id] = action.default;
    renderHotkeys();
    void validate();
    changed();
  });
  // Text fields save when you press Enter or leave them.
  for (const id of ["passphrase", "game-folder", "companion-port"]) $(id).addEventListener("change", () => changed());

  void refreshProfile();
  void refreshLink();
  setInterval(() => void refreshLink(), 1000);
  void refreshCompanion();
  setInterval(() => void refreshCompanion(), 1000);
  $("companion-new-pin").addEventListener("click", () => void invoke<CompanionInfo>("companion_new_pin").then(showCompanion));
  $("companion-unpair").addEventListener("click", () => void invoke<CompanionInfo>("companion_unpair_all").then(showCompanion));
}

void main();
