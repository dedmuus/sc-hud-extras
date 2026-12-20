// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { createFlightInstrumentsModule } from "./modules/flight-instruments";
import { createFuelPipsModule } from "./modules/fuel-pips";
import { createVehicleBoostModule } from "./modules/vehicle-boost";
import { createVehicleAnnunciatorsModule } from "./modules/vehicle-annunciators";
import { createVehicleIfcsModule } from "./modules/vehicle-ifcs";
import { createVehiclePowerModule } from "./modules/vehicle-power";
import { createVehicleWeaponsModule } from "./modules/vehicle-weapons";
import { createVehicleShieldsModule } from "./modules/vehicle-shields";
import { createVehicleQuantumModule } from "./modules/vehicle-quantum";
import { createGMeterHybridModule } from "./modules/g-meter-hybrid";
import { createVehicleInfoMfdModule } from "./modules/vehicle-info-mfd";
import { createActorVitalsModule } from "./modules/actor-vitals";
import { createActorStatusModule } from "./modules/actor-status";
import { createActorContractModule } from "./modules/actor-contract";
import { createPilotLawModule } from "./modules/pilot-law";
import { createGameSessionModule } from "./modules/game-session";
import { createGameDebugModule } from "./modules/game-debug";
import { createForceFeedbackModule } from "./modules/force-feedback";
import { createEnvironmentModule } from "./modules/environment";
import { enableDrag } from "./drag";
import type { PanelHandle, PanelCallbacks } from "./panel";
import type { FrameSource } from "../stores/frame-source";
import { telemetryStore } from "../stores/telemetry";

const STORAGE_KEY = "telemetry-viewer-layout-v9";
const LEGACY_KEY_V8 = "telemetry-viewer-layout-v8";

interface LayoutConfig {
  order: string[];
  hidden: string[];
}

interface ModuleDef {
  id: string;
  label: string;
  create: (frameSource: FrameSource, callbacks?: PanelCallbacks) => PanelHandle;
}

const MODULE_DEFS: ModuleDef[] = [
  { id: "game-session",          label: "Game Session",        create: createGameSessionModule },
  { id: "game-debug",            label: "Game Debug Info",     create: createGameDebugModule },
  { id: "vehicle-info",           label: "Vehicle Info",        create: createVehicleInfoMfdModule },
  { id: "flight-instruments",    label: "Flight Instruments",  create: createFlightInstrumentsModule },
  { id: "vehicle-fuel",          label: "Vehicle Fuel",        create: createFuelPipsModule },
  { id: "vehicle-boost",         label: "Thruster Boost",      create: createVehicleBoostModule },
  { id: "vehicle-shields",       label: "Shields & Hull",      create: createVehicleShieldsModule },
  { id: "vehicle-quantum",       label: "Quantum Drive",       create: createVehicleQuantumModule },
  { id: "vehicle-annunciators",  label: "Annunciators",        create: createVehicleAnnunciatorsModule },
  { id: "vehicle-ifcs",          label: "IFCS Toggles",        create: createVehicleIfcsModule },
  { id: "vehicle-power",         label: "Power",               create: createVehiclePowerModule },
  { id: "vehicle-weapons",       label: "Weapons",             create: createVehicleWeaponsModule },
  { id: "g-meter-hybrid",        label: "G-Meter",             create: createGMeterHybridModule },
  { id: "actor-vitals",          label: "Actor Vitals",        create: createActorVitalsModule },
  { id: "actor-status",          label: "Actor Status",        create: createActorStatusModule },
  { id: "pilot-law",             label: "Pilot & Law",         create: createPilotLawModule },
  { id: "actor-contract",        label: "Tracked Contract",    create: createActorContractModule },
  { id: "force-feedback",        label: "Force Feedback",      create: createForceFeedbackModule },
  { id: "environment",           label: "Environment",         create: createEnvironmentModule },
];

const DEFAULT_LAYOUT: LayoutConfig = {
  order: [
    "game-session", "game-debug", "vehicle-info", "vehicle-shields", "vehicle-quantum", "vehicle-boost", "vehicle-fuel", "g-meter-hybrid",
    "flight-instruments", "vehicle-annunciators", "vehicle-ifcs", "vehicle-power", "force-feedback",
    "actor-vitals", "actor-status", "pilot-law", "actor-contract", "environment", "vehicle-weapons",
  ],
  hidden: [],
};

function loadConfig(): LayoutConfig {
  // v9 (current flat model)
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (raw) {
      const parsed = JSON.parse(raw);
      if (parsed && Array.isArray(parsed.order) && Array.isArray(parsed.hidden)) {
        return parsed as LayoutConfig;
      }
    }
  } catch {
    // ignore
  }

  // Migrate v8 (three ordered columns) → v9 flat order (left, middle, right)
  try {
    const rawV8 = localStorage.getItem(LEGACY_KEY_V8);
    if (rawV8) {
      const parsed = JSON.parse(rawV8);
      if (parsed && Array.isArray(parsed.columns) && parsed.columns.length === 3
          && parsed.columns.every((c: unknown) => Array.isArray(c))) {
        const migrated: LayoutConfig = {
          order: (parsed.columns as string[][]).flat(),
          hidden: Array.isArray(parsed.hidden) ? parsed.hidden : [],
        };
        saveConfig(migrated);
        // One-shot: drop the legacy blob so a later v9 reset falls back to the
        // current default instead of resurrecting the old arrangement.
        localStorage.removeItem(LEGACY_KEY_V8);
        return migrated;
      }
    }
  } catch {
    // ignore
  }

  return structuredClone(DEFAULT_LAYOUT);
}

function saveConfig(config: LayoutConfig): void {
  localStorage.setItem(STORAGE_KEY, JSON.stringify(config));
}

export function initDashboard(container: HTMLElement): void {
  let config = loadConfig();
  let editActive = false;

  // Ensure every known module id appears in order or hidden; append new ones.
  const allConfigIds = new Set(config.order.concat(config.hidden));
  for (const def of MODULE_DEFS) {
    if (!allConfigIds.has(def.id)) {
      config.order.push(def.id);
    }
  }
  // Remove stale ids (modules deleted from code).
  const validIds = new Set(MODULE_DEFS.map((d) => d.id));
  config.order = config.order.filter((id) => validIds.has(id));
  config.hidden = config.hidden.filter((id) => validIds.has(id));

  // Lazily create modules — start with all null
  const modules = new Map<string, PanelHandle | null>();
  for (const def of MODULE_DEFS) {
    modules.set(def.id, null);
  }

  // Edit controls live in the top bar; created here so all edit-mode logic
  // stays in one place. Shown only on the Dashboard tab (main.ts toggles it).
  const actions = document.getElementById("topbar-actions")!;

  const editBtn = document.createElement("button");
  editBtn.className = "edit-toggle";
  editBtn.textContent = "\u270E Edit";

  // Add Module dropdown (hidden until edit mode)
  const addModuleWrap = document.createElement("div");
  addModuleWrap.className = "add-module-wrap";
  addModuleWrap.style.display = "none";

  const addModuleBtn = document.createElement("button");
  addModuleBtn.textContent = "+ Add Module";
  addModuleWrap.appendChild(addModuleBtn);

  const addModuleDropdown = document.createElement("div");
  addModuleDropdown.className = "add-module-dropdown";
  addModuleDropdown.style.display = "none";
  addModuleWrap.appendChild(addModuleDropdown);

  actions.appendChild(addModuleWrap);
  actions.appendChild(editBtn);

  // Single auto-flow container (CSS multi-column). Module count per row is
  // decided by CSS `columns: <min-width>`; JS just maintains the flat order.
  const flow = document.createElement("div");
  flow.className = "dashboard-flow";
  container.appendChild(flow);

  function renderFlow(): void {
    const desiredIds = config.order.filter((id) => !config.hidden.includes(id));
    const currentIds = Array.from(flow.children).map((el) => (el as HTMLElement).dataset.moduleId);
    if (JSON.stringify(currentIds) === JSON.stringify(desiredIds)) return;
    flow.innerHTML = "";
    for (const id of desiredIds) {
      let mod = modules.get(id) ?? null;
      if (!mod) {
        const def = MODULE_DEFS.find((d) => d.id === id);
        if (!def) continue;
        mod = def.create(telemetryStore, panelCallbacks);
        modules.set(id, mod);
      }
      flow.appendChild(mod.element);
    }
  }

  // Drag and drop (single flat list; DOM order === config.order)
  const dragHandle = enableDrag(flow, (order: string[]) => {
    // Preserve hidden ids (not present in the DOM) by appending them.
    const visible = new Set(order);
    config.order = order.concat(config.order.filter((id) => !visible.has(id)));
    saveConfig(config);
  });

  const panelCallbacks: PanelCallbacks = {
    onRemove(id: string) {
      if (!config.hidden.includes(id)) {
        config.hidden.push(id);
      }
      const mod = modules.get(id);
      if (mod) {
        mod.destroy();
        modules.set(id, null);
      }
      saveConfig(config);
      updateAddModuleDropdown();
    },
  };

  // Initial render — must run AFTER panelCallbacks is declared: renderFlow()
  // lazily creates modules via def.create(telemetryStore, panelCallbacks), so
  // calling it earlier hits the `const panelCallbacks` temporal dead zone.
  renderFlow();

  // Add Module dropdown logic
  function updateAddModuleDropdown(): void {
    addModuleDropdown.innerHTML = "";
    const hiddenDefs = MODULE_DEFS.filter((d) => config.hidden.includes(d.id));

    if (hiddenDefs.length === 0) {
      addModuleWrap.style.display = "none";
      return;
    }

    if (editActive) {
      addModuleWrap.style.display = "";
    }

    for (const def of hiddenDefs) {
      const item = document.createElement("button");
      item.className = "add-module-item";
      item.textContent = def.label;
      item.addEventListener("click", () => {
        // Unhide the module
        config.hidden = config.hidden.filter((h) => h !== def.id);

        // Ensure it has a position in the flat order (append if missing).
        if (!config.order.includes(def.id)) {
          config.order.push(def.id);
        }

        saveConfig(config);
        renderFlow();

        // Re-apply edit mode to newly rendered module (created on demand by renderFlow)
        const mod = modules.get(def.id);
        if (mod) {
          mod.setEditMode(true);
        }
        dragHandle.setEditMode(true);

        updateAddModuleDropdown();
        addModuleDropdown.style.display = "none";
      });
      addModuleDropdown.appendChild(item);
    }
  }

  addModuleBtn.addEventListener("click", (e) => {
    e.stopPropagation();
    const isOpen = addModuleDropdown.style.display !== "none";
    addModuleDropdown.style.display = isOpen ? "none" : "";
  });

  // Close dropdown when clicking outside
  document.addEventListener("click", () => {
    addModuleDropdown.style.display = "none";
  });
  addModuleWrap.addEventListener("click", (e) => e.stopPropagation());

  // Edit mode toggle
  function setEditMode(active: boolean): void {
    editActive = active;
    editBtn.classList.toggle("active", active);
    editBtn.textContent = active ? "\u2714 Done" : "\u270E Edit";

    dragHandle.setEditMode(active);

    for (const [, mod] of modules) {
      if (mod) mod.setEditMode(active);
    }

    if (active) {
      updateAddModuleDropdown();
    } else {
      addModuleWrap.style.display = "none";
      addModuleDropdown.style.display = "none";
    }
  }

  editBtn.addEventListener("click", () => {
    setEditMode(!editActive);
  });
}
