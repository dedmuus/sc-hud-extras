// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { LS_PASSPHRASE_KEY, MAX_PASSPHRASE_LENGTH } from "./constants";

/**
 * The telemetry passphrase. The game rejects every call that doesn't send it (see the GameTelemetryService
 * comment in scproto/proto/sc/game/telemetry/v1/api.proto). The Rust backend adds it to each call and checks it again.
 * Never log the passphrase.
 */

/** Shown when the game rejects the passphrase. */
export const AUTH_ERROR_MESSAGE = "Wrong or missing passphrase. Copy it from Options > Comms, FOIP, VR & Head Tracking in the game.";

export type PassphraseCheck = { ok: true; value: string } | { ok: false; error: string };

/** Trims the whitespace that a paste can add, and rejects a passphrase that the game can't accept. */
export function checkPassphrase(raw: string): PassphraseCheck {
  const value = raw.trim();
  if (!value) {
    return { ok: false, error: "Enter the passphrase. Copy it from Options > Comms, FOIP, VR & Head Tracking in the game." };
  }
  // gRPC metadata carries only printable ASCII.
  if (!/^[\x20-\x7e]+$/.test(value)) {
    return { ok: false, error: "The passphrase can contain only printable ASCII characters." };
  }
  if (value.length > MAX_PASSPHRASE_LENGTH) {
    return { ok: false, error: `The passphrase is longer than ${MAX_PASSPHRASE_LENGTH} characters.` };
  }
  return { ok: true, value };
}

// The viewer keeps its settings in localStorage and has no secret store.
export function loadPassphrase(): string {
  return localStorage.getItem(LS_PASSPHRASE_KEY) ?? "";
}

export function savePassphrase(value: string): void {
  localStorage.setItem(LS_PASSPHRASE_KEY, value);
}

export interface PassphraseField {
  element: HTMLElement;
  input: HTMLInputElement;
}

/** A masked passphrase input with a Show button. */
export function createPassphraseField(inputClass: string): PassphraseField {
  const element = document.createElement("div");
  element.className = "passphrase-field";

  const input = document.createElement("input");
  input.type = "password";
  input.className = `${inputClass} passphrase-input`;
  input.placeholder = "passphrase";
  input.autocomplete = "off";
  input.spellcheck = false;
  input.setAttribute("aria-label", "Telemetry passphrase");
  input.value = loadPassphrase();

  const toggle = document.createElement("button");
  toggle.type = "button";
  toggle.className = "passphrase-toggle";
  toggle.textContent = "Show";
  toggle.setAttribute("aria-pressed", "false");
  toggle.addEventListener("click", () => {
    const show = input.type === "password";
    input.type = show ? "text" : "password";
    toggle.textContent = show ? "Hide" : "Show";
    toggle.setAttribute("aria-pressed", String(show));
  });

  element.append(input, toggle);
  return { element, input };
}
