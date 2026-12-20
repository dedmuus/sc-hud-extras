// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { createPanel, type PanelHandle, type PanelCallbacks } from "../panel";
import { createStatusGrid } from "../widgets/status-grid";
import type { TelemetryFrame, Availability } from "../../types";
import type { FrameSource } from "../../stores/frame-source";

const IFCS_TOGGLE_ITEMS = [
  { key: "ifcs_coupled", label: "Coupled" },
  { key: "ifcs_esp", label: "ESP" },
  { key: "ifcs_gravity_compensation", label: "Grav Comp" },
  { key: "ifcs_g_safe", label: "G-Safe" },
  { key: "ifcs_cruise_mode", label: "Cruise" },
  { key: "ifcs_spacebreak_enables_boost", label: "Spacebrake Boost" },
  { key: "ifcs_speed_limiter", label: "Speed Limiter" },
  { key: "ifcs_proximity_assist", label: "Prox Assist" },
  { key: "ifcs_proximity_assist_landing", label: "Prox Landing" },
  { key: "ifcs_stability", label: "Stability" },
  { key: "ifcs_core", label: "Core" },
  { key: "advanced_hud_enabled_scm", label: "HUD SCM" },
  { key: "advanced_hud_enabled_nav", label: "HUD NAV" },
  { key: "advanced_hud_labels", label: "HUD Labels" },
  { key: "course_prediction", label: "Course Pred" },
  { key: "ifcs_wind_compensation", label: "Wind Comp" },
  { key: "ifcs_g_safe_disabled_by_boost", label: "G-Safe Boost Off" },
  { key: "ifcs_command_behaviour", label: "Cmd Behaviour" },
];

export function createVehicleIfcsModule(frameSource: FrameSource, callbacks?: PanelCallbacks): PanelHandle {
  const ifcsGrid = createStatusGrid(IFCS_TOGGLE_ITEMS);

  const panel = createPanel(
    { id: "vehicle-ifcs", title: "IFCS Toggles", size: "sm", disabledOverlay: "NO FLIGHT DATA" },
    (_container: HTMLElement, frame: TelemetryFrame) => {
      const v = frame.vehicle;

      if (v.state.flight) {
        panel.setDisabled(false);
        const ifcsValues: Record<string, string | boolean> = {};
        const settings = v.state.flight.settings;
        for (const item of IFCS_TOGGLE_ITEMS) {
          const val = (settings as Record<string, Availability | boolean>)[item.key];
          if (typeof val === "boolean") {
            ifcsValues[item.key] = val;
          } else if (val && typeof val === "object") {
            ifcsValues[item.key] = !val.enabled ? "unavailable" : val.active ? true : "inactive";
          }
        }
        ifcsGrid.update(ifcsValues);
      } else {
        panel.setDisabled(true);
      }
    },
    frameSource,
    callbacks,
  );

  panel.content.appendChild(ifcsGrid.element);

  return panel;
}
