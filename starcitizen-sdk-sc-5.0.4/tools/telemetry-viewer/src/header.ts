// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { telemetryStore } from "./stores/telemetry";
import type { ConnectionStatus } from "./stores/telemetry";
import { LS_KEY, DEFAULT_ADDRESS } from "./constants";
import { checkPassphrase, createPassphraseField, loadPassphrase, savePassphrase } from "./passphrase";

export function initTopbar(container: HTMLElement): void {
  // App title
  const title = document.createElement("span");
  title.className = "topbar-title";
  title.textContent = "Telemetry";

  const sep = document.createElement("div");
  sep.className = "topbar-separator";

  // Connection cluster
  const cluster = document.createElement("div");
  cluster.className = "conn-cluster";

  const indicator = document.createElement("span");
  indicator.className = "conn-indicator disconnected";

  const label = document.createElement("span");
  label.className = "conn-label";
  label.textContent = "Offline";

  const addressInput = document.createElement("input");
  addressInput.type = "text";
  addressInput.className = "address-input";
  addressInput.value = localStorage.getItem(LS_KEY) ?? DEFAULT_ADDRESS;
  addressInput.placeholder = "host:port";
  addressInput.spellcheck = false;

  const actionBtn = document.createElement("button");
  actionBtn.className = "conn-btn connect";
  actionBtn.textContent = "Connect";

  const errorMsg = document.createElement("span");
  errorMsg.className = "conn-error";

  // Passphrase editor: a new passphrase closes the stream and reconnects with it.
  const passphraseBtn = document.createElement("button");
  passphraseBtn.className = "conn-btn connect";
  passphraseBtn.textContent = "Passphrase";
  passphraseBtn.setAttribute("aria-expanded", "false");

  const popover = document.createElement("div");
  popover.className = "passphrase-popover";
  popover.hidden = true;
  const passphraseField = createPassphraseField("address-input");
  const popoverRow = document.createElement("div");
  popoverRow.className = "passphrase-popover-row";
  const applyBtn = document.createElement("button");
  applyBtn.className = "conn-btn connect";
  applyBtn.textContent = "Apply";
  const popoverError = document.createElement("span");
  popoverError.className = "conn-error";
  popoverRow.append(applyBtn, popoverError);
  popover.append(passphraseField.element, popoverRow);

  function setPopoverOpen(open: boolean): void {
    popover.hidden = !open;
    passphraseBtn.setAttribute("aria-expanded", String(open));
    popoverError.textContent = "";
    if (open) {
      passphraseField.input.value = loadPassphrase();
      passphraseField.input.focus();
      passphraseField.input.select();
    }
  }

  function applyPassphrase(): void {
    const check = checkPassphrase(passphraseField.input.value);
    if (!check.ok) {
      popoverError.textContent = check.error;
      return;
    }
    const changed = check.value !== loadPassphrase();
    savePassphrase(check.value);
    setPopoverOpen(false);
    if (changed) {
      container.dispatchEvent(new CustomEvent("header-passphrase", {
        detail: { passphrase: check.value }, bubbles: true,
      }));
    }
  }

  passphraseBtn.addEventListener("click", () => setPopoverOpen(popover.hidden));
  applyBtn.addEventListener("click", applyPassphrase);
  passphraseField.input.addEventListener("keydown", (e) => {
    if (e.key === "Enter") applyPassphrase();
    if (e.key === "Escape") setPopoverOpen(false);
  });

  cluster.appendChild(indicator);
  cluster.appendChild(label);
  cluster.appendChild(addressInput);
  cluster.appendChild(actionBtn);
  cluster.appendChild(passphraseBtn);
  cluster.appendChild(errorMsg);
  cluster.appendChild(popover);

  // Right-aligned slot for tab-specific actions (e.g. the dashboard Edit button).
  const actions = document.createElement("div");
  actions.className = "topbar-actions";
  actions.id = "topbar-actions";

  container.appendChild(title);
  container.appendChild(sep);
  container.appendChild(cluster);
  container.appendChild(actions);

  // Handle enter key on input
  addressInput.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && telemetryStore.status.state !== "connected") {
      container.dispatchEvent(new CustomEvent("header-connect", {
        detail: { address: addressInput.value.trim() }, bubbles: true,
      }));
    }
  });

  // Button handler
  actionBtn.addEventListener("click", () => {
    errorMsg.textContent = "";
    if (telemetryStore.status.state === "connected") {
      container.dispatchEvent(new CustomEvent("header-disconnect", { bubbles: true }));
    } else {
      container.dispatchEvent(new CustomEvent("header-connect", {
        detail: { address: addressInput.value.trim() }, bubbles: true,
      }));
    }
  });

  // React to status changes
  telemetryStore.onStatus((status: ConnectionStatus) => {
    // Update indicator
    indicator.className = "conn-indicator " + status.state;

    // Update label
    label.className = "conn-label " + status.state;
    if (status.state === "connected") {
      label.textContent = status.address;
    } else if (status.state === "connecting") {
      label.textContent = "Connecting";
    } else {
      label.textContent = "Offline";
    }

    // Update button
    if (status.state === "connected") {
      actionBtn.textContent = "Disconnect";
      actionBtn.className = "conn-btn disconnect";
    } else {
      actionBtn.textContent = "Connect";
      actionBtn.className = "conn-btn connect";
    }

    // Update input — once connected the colored label already shows the
    // endpoint, so hide the input to avoid showing the address twice.
    addressInput.disabled = status.state === "connected";
    addressInput.style.display = status.state === "connected" ? "none" : "";

    // Clear error on success
    if (status.state === "connected") {
      errorMsg.textContent = "";
    } else {
      setPopoverOpen(false);
    }
  });
}
