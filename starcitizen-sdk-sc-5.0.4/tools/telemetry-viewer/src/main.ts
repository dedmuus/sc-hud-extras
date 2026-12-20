// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import "@fontsource/saira-condensed/400.css";
import "@fontsource/saira-condensed/500.css";
import "@fontsource/saira-condensed/600.css";
import "@fontsource/saira-condensed/700.css";
import { telemetryStore } from "./stores/telemetry";
import { invoke } from "@tauri-apps/api/core";
import { initTopbar } from "./header";
import { initRawData } from "./rawdata/rawdata";
import { initDashboard } from "./dashboard/dashboard";
import { initLaunchScreen } from "./launch";
import { initNotifications } from "./dashboard/notifications";
import { initViewerWatchers } from "./dashboard/watchers";
import { initEventLog } from "./eventlog";
import { initActions } from "./actions/actions";
import { checkPassphrase, loadPassphrase } from "./passphrase";

// SVG icon paths (stroke-based, 24x24 viewBox)
const ICONS = {
  dashboard: `<path d="M4 5a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5zm10 0a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v3a1 1 0 0 1-1 1h-4a1 1 0 0 1-1-1V5zM4 15a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1v-4zm10-1a1 1 0 0 0-1 1v4a1 1 0 0 0 1 1h4a1 1 0 0 0 1-1v-4a1 1 0 0 0-1-1h-4z"/>`,
  rawdata: `<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8l-6-6z"/><polyline points="14 2 14 8 20 8"/><line x1="8" y1="13" x2="16" y2="13"/><line x1="8" y1="17" x2="16" y2="17"/>`,
  eventlog: `<line x1="9" y1="6" x2="20" y2="6"/><line x1="9" y1="12" x2="20" y2="12"/><line x1="9" y1="18" x2="20" y2="18"/><circle cx="4.5" cy="6" r="1.2"/><circle cx="4.5" cy="12" r="1.2"/><circle cx="4.5" cy="18" r="1.2"/>`,
  actions: `<polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/>`,
};

interface NavTab {
  id: string;
  icon: string;
  title: string;
  init: (container: HTMLElement) => void;
}

document.addEventListener("DOMContentLoaded", async () => {
  // Load Saira Condensed before the canvas panels draw: canvas text doesn't trigger the font download,
  // and the weapons panel caches text widths. Canvas text uses the regular and bold weights.
  try {
    await Promise.all([document.fonts.load('16px "Saira Condensed"'), document.fonts.load('bold 16px "Saira Condensed"')]);
  } catch (err) {
    console.error("Failed to load the Saira Condensed font:", err);
  }

  try {
    await telemetryStore.init();
  } catch (err) {
    console.error("Failed to initialize telemetry store:", err);
  }

  const app = document.getElementById("app")!;
  const sidebar = document.getElementById("sidebar")!;
  const topbar = document.getElementById("topbar")!;
  const content = document.getElementById("content")!;
  const notify = document.getElementById("notify")!;

  // Event notification toasts (reserved band below the top bar).
  initNotifications(notify, telemetryStore);
  initViewerWatchers(telemetryStore);

  // Wire header DOM events to the store
  document.addEventListener("header-connect", ((e: CustomEvent) => {
    const check = checkPassphrase(loadPassphrase());
    if (!check.ok) {
      console.error("[connect] no usable passphrase:", check.error);
      return;
    }
    telemetryStore.connect(e.detail.address, check.value).catch((err: unknown) => {
      console.error("[connect] failed:", err);
    });
  }) as EventListener);

  // The player changed the passphrase in the top bar. The backend's connect closes the open stream
  // and reconnects with the new value, without a trip through the launch screen.
  document.addEventListener("header-passphrase", ((e: CustomEvent) => {
    const status = telemetryStore.status;
    if (status.state !== "connected") return;
    telemetryStore.connect(status.address, e.detail.passphrase).catch((err: unknown) => {
      console.error("[connect] reconnect failed:", err);
    });
  }) as EventListener);

  document.addEventListener("header-disconnect", () => {
    telemetryStore.disconnect().catch((err: unknown) => {
      console.error("[disconnect] failed:", err);
    });
  });

  // Launch screen — revealed first, hides #app until connected
  initLaunchScreen(
    () => { app.classList.remove("hidden"); },
    () => { app.classList.add("hidden"); },
  );

  // Initialize topbar with connection controls
  initTopbar(topbar);

  // Define navigation tabs
  const tabs: NavTab[] = [
    { id: "dashboard", icon: ICONS.dashboard, title: "Dashboard", init: initDashboard },
    { id: "eventlog", icon: ICONS.eventlog, title: "Event Log", init: (container: HTMLElement) => initEventLog(container, telemetryStore) },
    { id: "rawdata", icon: ICONS.rawdata, title: "Raw Data", init: (container: HTMLElement) => initRawData(container, telemetryStore) },
    { id: "actions", icon: ICONS.actions, title: "Actions", init: initActions },
  ];

  const navButtons: Map<string, HTMLButtonElement> = new Map();
  const contentPanels: Map<string, HTMLDivElement> = new Map();

  // Build sidebar nav buttons
  for (const tab of tabs) {
    const btn = document.createElement("button");
    btn.className = "nav-btn";
    btn.title = tab.title;
    btn.dataset.tab = tab.id;
    btn.innerHTML = `<svg viewBox="0 0 24 24">${tab.icon}</svg>`;
    sidebar.appendChild(btn);
    navButtons.set(tab.id, btn);

    // Create content panel
    const panel = document.createElement("div");
    panel.id = tab.id + "-content";
    panel.className = "tab-content";
    panel.style.display = "none";
    content.appendChild(panel);
    contentPanels.set(tab.id, panel);
  }

  // Add spacer to push future bottom icons down
  const spacer = document.createElement("div");
  spacer.className = "nav-spacer";
  sidebar.appendChild(spacer);

  // Tab switching
  const topbarActions = document.getElementById("topbar-actions");

  function activateTab(tabId: string): void {
    for (const [id, btn] of navButtons) {
      btn.classList.toggle("active", id === tabId);
    }
    for (const [id, panel] of contentPanels) {
      panel.style.display = id === tabId ? "block" : "none";
    }
    // Dashboard edit controls only apply to the Dashboard tab.
    if (topbarActions) topbarActions.style.display = tabId === "dashboard" ? "" : "none";
  }

  sidebar.addEventListener("click", (e) => {
    const btn = (e.target as HTMLElement).closest(".nav-btn") as HTMLElement | null;
    if (btn?.dataset.tab) {
      activateTab(btn.dataset.tab);
    }
  });

  // Initialize tab content
  for (const tab of tabs) {
    const panel = contentPanels.get(tab.id)!;
    tab.init(panel);
  }

  // Default to Dashboard
  activateTab("dashboard");

  // F12 toggles debug console
  document.addEventListener("keydown", (e) => {
    if (e.key === "F12") {
      e.preventDefault();
      invoke("toggle_console");
    }
  });
});
