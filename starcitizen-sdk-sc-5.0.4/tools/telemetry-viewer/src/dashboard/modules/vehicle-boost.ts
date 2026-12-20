// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { createPanel, type PanelHandle, type PanelCallbacks } from "../panel";
import type { TelemetryFrame } from "../../types";
import type { FrameSource } from "../../stores/frame-source";
import { createSegGauge, type SegGauge } from "../widgets/seg-gauge";
import { fieldText } from "../../fields";

export function createVehicleBoostModule(frameSource: FrameSource, callbacks?: PanelCallbacks): PanelHandle {
  const outputGauge = createSegGauge("OUTPUT", "load");
  const reservesGauge = createSegGauge("RESERVES");

  // Status chips row
  const statusRow = document.createElement("div");
  statusRow.className = "boost-status-row";

  // Engaged chip — annunciator-style backlit pill
  const engagedChip = document.createElement("div");
  engagedChip.className = "boost-chip";
  const engagedLabel = document.createElement("span");
  engagedLabel.className = "boost-chip-label";
  engagedLabel.textContent = "OFF";
  engagedChip.appendChild(engagedLabel);

  // Critical chip
  const criticalChip = document.createElement("div");
  criticalChip.className = "boost-chip";
  const criticalTag = document.createElement("span");
  criticalTag.className = "boost-chip-tag";
  criticalTag.textContent = "CRIT";
  const criticalLabel = document.createElement("span");
  criticalLabel.className = "boost-chip-label";
  criticalLabel.textContent = "OFF";
  criticalChip.appendChild(criticalTag);
  criticalChip.appendChild(criticalLabel);

  statusRow.appendChild(engagedChip);
  statusRow.appendChild(criticalChip);

  const panel = createPanel(
    { id: "vehicle-boost", title: "Thruster Boost", size: "sm", disabledOverlay: "NO FLIGHT DATA" },
    (_container: HTMLElement, frame: TelemetryFrame) => {
      const v = frame.vehicle;

      if (v.state.flight) {
        panel.setDisabled(false);
        const boost = v.state.flight.instruments.boost;

        outputGauge.update(boost.output, fieldText(frame, "boost_output"));
        reservesGauge.update(boost.reserves, fieldText(frame, "boost_reserves"));

        // Engaged chip: nominal when engaged, dark/off when not
        engagedChip.className = boost.engaged ? "boost-chip boost-chip--nominal" : "boost-chip boost-chip--off";
        engagedLabel.textContent = fieldText(frame, "boost_engaged");

        // Critical chip: warning when critical, dark/off when not
        criticalChip.className = boost.critical ? "boost-chip boost-chip--warning" : "boost-chip boost-chip--off";
        criticalLabel.textContent = fieldText(frame, "boost_critical");
      } else {
        panel.setDisabled(true);
      }
    },
    frameSource,
    callbacks,
  );

  panel.content.appendChild(outputGauge.element);
  panel.content.appendChild(reservesGauge.element);
  panel.content.appendChild(statusRow);

  return panel;
}
