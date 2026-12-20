// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { createPanel, type PanelHandle, type PanelCallbacks } from "../panel";
import { makeReading } from "../widgets/reading";
import type { TelemetryFrame } from "../../types";
import type { FrameSource } from "../../stores/frame-source";
import { fieldText, setFieldValue } from "../../fields";

export function createActorStatusModule(frameSource: FrameSource, callbacks?: PanelCallbacks): PanelHandle {
  const wrapper = document.createElement("div");

  const locomotionReading = makeReading("LOCOMOTION");
  const crewRoleReading = makeReading("CREW ROLE");
  const operatorModeReading = makeReading("OPERATOR MODE");
  const uecReading = makeReading("UEC");
  const locationReading = makeReading("LOCATION");
  locationReading.value.classList.add("instr-reading-value--text");

  // The player handle, CrimeStat, jurisdiction, and armistice zone are in the Pilot & Law panel.
  wrapper.appendChild(locomotionReading.cell);
  wrapper.appendChild(crewRoleReading.cell);
  wrapper.appendChild(operatorModeReading.cell);
  wrapper.appendChild(uecReading.cell);
  wrapper.appendChild(locationReading.cell);

  const readings = {
    locomotion: locomotionReading.value,
    crewRole: crewRoleReading.value,
    operatorMode: operatorModeReading.value,
    uec: uecReading.value,
    location: locationReading.value,
  };

  const panel = createPanel(
    { id: "actor-status", title: "Actor Status", size: "sm", disabledOverlay: "NO PLAYER" },
    (_container: HTMLElement, frame: TelemetryFrame) => {
      const state = frame.actor.state;

      // A frame without an actor means no player exists, not a lost connection.
      if (!frame.has_actor) {
        panel.setDisabled(true);
        return;
      }
      panel.setDisabled(false);

      readings.locomotion.textContent = fieldText(frame, "locomotion");
      readings.crewRole.textContent = fieldText(frame, "crew_role");
      setFieldValue(readings.uec, frame, "uec");
      readings.operatorMode.textContent = fieldText(frame, "operator_mode");

      const location = state.location;
      const hierarchy = location?.hierarchy ?? [];
      readings.location.textContent = hierarchy.map((l) => l.display_name).join(" › ") || "---";
      readings.location.title = hierarchy.map((l) => l.id).join(" › ");
    },
    frameSource,
    callbacks,
  );

  panel.content.appendChild(wrapper);

  return panel;
}
