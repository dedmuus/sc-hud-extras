// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { createPanel, type PanelHandle, type PanelCallbacks } from "../panel";
import { createStatusGrid } from "../widgets/status-grid";
import type { TelemetryFrame } from "../../types";
import type { FrameSource } from "../../stores/frame-source";

const POWER_ITEMS = [
  { key: "powerplants", label: "Powerplants" },
  { key: "engines", label: "Engines" },
  { key: "weapons", label: "Weapons" },
  { key: "coolers", label: "Coolers" },
  { key: "life_support", label: "Life Support" },
  { key: "gravity_generators", label: "Gravity Gen" },
  { key: "sensors", label: "Sensors" },
  { key: "shield_generators", label: "Shield Gen" },
  { key: "shield_emitters", label: "Shield Emit" },
];

export function createVehiclePowerModule(frameSource: FrameSource, callbacks?: PanelCallbacks): PanelHandle {
  const powerGrid = createStatusGrid(POWER_ITEMS);

  const panel = createPanel(
    { id: "vehicle-power", title: "Power", size: "sm" },
    (_container: HTMLElement, frame: TelemetryFrame) => {
      const v = frame.vehicle;

      if (v.state.power) {
        panel.element.style.display = "";
        powerGrid.update(v.state.power as Record<string, boolean>);
      } else {
        panel.element.style.display = "none";
      }
    },
    frameSource,
    callbacks,
  );

  panel.content.appendChild(powerGrid.element);

  return panel;
}
