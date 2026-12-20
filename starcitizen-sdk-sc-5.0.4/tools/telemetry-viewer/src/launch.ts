// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { invoke } from "@tauri-apps/api/core";
import { telemetryStore } from "./stores/telemetry";
import type { ConnectionStatus } from "./stores/telemetry";
import { LS_KEY, DEFAULT_ADDRESS } from "./constants";
import {
  AUTH_ERROR_MESSAGE,
  checkPassphrase,
  createPassphraseField,
  loadPassphrase,
  savePassphrase,
} from "./passphrase";

export function initLaunchScreen(onConnected: () => void, onDisconnected: () => void): void {
  const root = document.getElementById("launch-screen")!;

  // Container
  const container = document.createElement("div");
  container.className = "launch-container";

  // Title
  const title = document.createElement("div");
  title.className = "launch-title";
  title.textContent = "SC Telemetry";

  // Subtitle
  const subtitle = document.createElement("div");
  subtitle.className = "launch-subtitle";
  subtitle.textContent = "Viewer";

  // Divider
  const divider = document.createElement("div");
  divider.className = "launch-divider";

  // Form
  const form = document.createElement("div");
  form.className = "launch-form";

  const input = document.createElement("input");
  input.type = "text";
  input.className = "launch-input";
  input.value = localStorage.getItem(LS_KEY) ?? DEFAULT_ADDRESS;
  input.placeholder = "host:port";
  input.spellcheck = false;

  const passphrase = createPassphraseField("launch-input");
  const passphraseInput = passphrase.input;
  const passphraseToggle = passphrase.element.querySelector("button")!;

  const hint = document.createElement("div");
  hint.className = "launch-hint";
  hint.textContent = "Passphrase: in the game, Options > Comms, FOIP, VR & Head Tracking";

  const btn = document.createElement("button");
  btn.className = "launch-btn";
  btn.textContent = "Connect";

  form.appendChild(input);
  form.appendChild(passphrase.element);
  form.appendChild(hint);
  form.appendChild(btn);

  // Status
  const status = document.createElement("div");
  status.className = "launch-status";

  const dot = document.createElement("span");
  dot.className = "launch-status-dot";

  const statusText = document.createElement("span");
  statusText.className = "launch-status-text";

  status.appendChild(dot);
  status.appendChild(statusText);

  // Error
  const error = document.createElement("div");
  error.className = "launch-error";

  container.appendChild(title);
  container.appendChild(subtitle);
  container.appendChild(divider);
  container.appendChild(form);
  container.appendChild(status);
  container.appendChild(error);
  root.appendChild(container);

  let connecting = false;

  function setFormEnabled(enabled: boolean): void {
    input.disabled = !enabled;
    passphraseInput.disabled = !enabled;
    passphraseToggle.disabled = !enabled;
    btn.disabled = !enabled;
  }

  function focusPassphrase(): void {
    passphraseInput.focus();
    passphraseInput.select();
  }

  function showStatus(text: string, state: "connecting" | "connected"): void {
    status.classList.add("visible");
    statusText.textContent = text;
    dot.className = "launch-status-dot " + state;
  }

  function hideStatus(): void {
    status.classList.remove("visible");
  }

  function showError(msg: string): void {
    error.textContent = msg;
  }

  function clearError(): void {
    error.textContent = "";
  }

  function reveal(): void {
    root.style.display = "none";
    onConnected();
  }

  function showLaunch(): void {
    connecting = false;
    setFormEnabled(true);
    hideStatus();
    clearError();
    // The top bar can change the passphrase while the launch screen is hidden.
    passphraseInput.value = loadPassphrase();
    root.style.display = "";
    input.focus();
    onDisconnected();
  }

  // Return to launch screen on disconnect
  telemetryStore.onStatus((s: ConnectionStatus) => {
    if (s.state !== "disconnected") return;
    if (root.style.display === "none") showLaunch();
    if (s.reason === "unauthenticated") {
      // Wait for the player to paste the passphrase: don't reconnect with the rejected one.
      showError(AUTH_ERROR_MESSAGE);
      focusPassphrase();
    }
  });

  function doConnect(): void {
    const address = input.value.trim();
    if (!address || connecting) return;

    // Don't call the game before the player has entered a passphrase.
    const check = checkPassphrase(passphraseInput.value);
    if (!check.ok) {
      showError(check.error);
      focusPassphrase();
      return;
    }
    passphraseInput.value = check.value;

    connecting = true;
    clearError();
    setFormEnabled(false);
    showStatus("Connecting\u2026", "connecting");

    localStorage.setItem(LS_KEY, address);
    savePassphrase(check.value);

    // The Rust connect command emits telemetry-connected and the first
    // telemetry-frame BEFORE returning. So when the invoke Promise resolves,
    // we know frames are flowing and can reveal immediately.
    telemetryStore.connect(address, check.value).then(() => {
      reveal();
    }).catch((err) => {
      connecting = false;
      setFormEnabled(true);
      hideStatus();
      showError(String(err));
    });
  }

  btn.addEventListener("click", doConnect);
  for (const field of [input, passphraseInput]) {
    field.addEventListener("keydown", (e) => {
      if (e.key === "Enter") doConnect();
    });
  }

  // Auto-focus the input
  input.focus();

  // Auto-connect if launched with --connect / --endpoint (CLI). Lets the app
  // come up already streaming for quick iteration.
  invoke<string | null>("get_autoconnect")
    .then((addr) => {
      if (addr) {
        input.value = addr;
        // doConnect() asks for the passphrase if none is stored.
        doConnect();
      }
    })
    .catch(() => { /* command unavailable — ignore */ });
}
