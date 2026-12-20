// The settings window: hotkeys, passphrase fallback, game folder, opacity.

import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { linkText, type HotkeyAction, type HotkeyIssue, type HudPayload, type Settings, type SettingsPayload } from "./types";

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
  void validate();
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
  $<HTMLButtonElement>("save").disabled = blockingErrors;
}

async function validate() {
  showIssues(await invoke<HotkeyIssue[]>("check_hotkeys", { hotkeys: draft.hotkeys }));
}

async function save() {
  draft.manualPassphrase = $<HTMLInputElement>("passphrase").value.trim();
  draft.gameFolder = $<HTMLInputElement>("game-folder").value.trim();
  const status = $("save-status");
  try {
    const warnings = await invoke<HotkeyIssue[]>("save_settings", { settings: draft });
    showIssues(warnings);
    status.textContent = warnings.some((w) => w.level === "error") ? "Saved, with problems above." : "Saved.";
    void refreshProfile();
  } catch (err) {
    if (Array.isArray(err)) {
      showIssues(err as HotkeyIssue[]);
      status.textContent = "Not saved: fix the problems above.";
    } else {
      status.textContent = `Not saved: ${String(err)}`;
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

async function refreshLink() {
  try {
    const payload = await invoke<HudPayload>("get_hud");
    $("link-status").textContent = linkText(payload.link);
    const dot = $("link-dot");
    dot.classList.toggle("ok", payload.link.status === "connected");
    dot.classList.toggle("bad", payload.link.status === "unauthenticated" || payload.link.status === "no_passphrase");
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

async function main() {
  wireTitleBar();
  const payload = await invoke<SettingsPayload>("get_settings");
  actions = payload.actions;
  draft = structuredClone(payload.settings);

  $<HTMLInputElement>("passphrase").value = draft.manualPassphrase;
  $<HTMLInputElement>("game-folder").value = draft.gameFolder;
  const opacity = $<HTMLInputElement>("opacity");
  opacity.value = String(draft.opacity);
  showOpacity(draft.opacity);
  opacity.addEventListener("input", () => {
    draft.opacity = Number(opacity.value);
    showOpacity(draft.opacity);
    void invoke("set_opacity", { opacity: draft.opacity });
  });

  renderHotkeys();
  await validate();

  $("reset-hotkeys").addEventListener("click", () => {
    for (const action of actions) draft.hotkeys[action.id] = action.default;
    renderHotkeys();
    void validate();
    $("save-status").textContent = "Defaults filled in. Save to apply.";
  });
  $("save").addEventListener("click", () => void save());
  $("game-folder").addEventListener("change", () => void refreshProfile());

  void refreshProfile();
  void refreshLink();
  setInterval(() => void refreshLink(), 1000);
}

void main();
