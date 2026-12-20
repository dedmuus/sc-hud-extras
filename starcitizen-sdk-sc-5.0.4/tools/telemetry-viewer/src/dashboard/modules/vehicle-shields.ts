// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { createPanel, type PanelHandle, type PanelCallbacks } from "../panel";
import type { TelemetryFrame } from "../../types";
import type { FrameSource } from "../../stores/frame-source";
import { createSegGauge, type SegGauge } from "../widgets/seg-gauge";
import { createChip } from "../widgets/chip";
import { fieldText } from "../../fields";

/**
 * Master mode, hull health, and shields of the controlled vehicle.
 *
 * SC notes (these values differ from SQ42):
 * - shields.level is total shield HP over the theoretical max, the same value as the shield HUD.
 * - SC master modes that are not in the proto enum (for example SMP) arrive as "unspecified".
 */

// Face labels by shield layout, in proto order (Front, Back, Left, Right).
const FACE_LABELS: Record<number, string[]> = {
  2: ["FRONT", "BACK"],
  4: ["FRONT", "BACK", "LEFT", "RIGHT"],
};

// Catalog fields for the faces, in proto order. The catalog has no field past the fourth face.
const FACE_FIELDS = ["shield_front", "shield_back", "shield_left", "shield_right"];

export function createVehicleShieldsModule(frameSource: FrameSource, callbacks?: PanelCallbacks): PanelHandle {
  // Master mode chips
  const modeRow = document.createElement("div");
  modeRow.className = "boost-status-row";
  const modeChip = createChip("MODE");
  const spoolChip = createChip("SPOOL");
  modeRow.appendChild(modeChip.element);
  modeRow.appendChild(spoolChip.element);

  const hullGauge = createSegGauge("HULL");
  const shieldGauge = createSegGauge("SHIELD");

  const noShields = document.createElement("div");
  noShields.className = "shields-none";
  noShields.textContent = "NO SHIELDS";

  // Per-face gauges, rebuilt only when the face count changes.
  const facesWrap = document.createElement("div");
  facesWrap.className = "shields-faces";
  let faceGauges: SegGauge[] = [];
  let faceCount = -1;

  function rebuildFaces(count: number): void {
    faceCount = count;
    facesWrap.replaceChildren();
    faceGauges = [];
    // One face is a bubble shield; the SHIELD gauge already shows it.
    if (count <= 1) return;
    const labels = FACE_LABELS[count] ?? Array.from({ length: count }, (_, i) => `FACE ${i + 1}`);
    for (const label of labels) {
      const gauge = createSegGauge(label);
      faceGauges.push(gauge);
      facesWrap.appendChild(gauge.element);
    }
  }

  const panel = createPanel(
    { id: "vehicle-shields", title: "Shields & Hull", size: "sm", disabledOverlay: "NO VEHICLE" },
    (_container: HTMLElement, frame: TelemetryFrame) => {
      const state = frame.vehicle.state;
      if (!state.name) {
        panel.setDisabled(true);
        return;
      }
      panel.setDisabled(false);

      const mm = state.master_mode;
      if (mm) {
        modeChip.set(mm.mode === "unspecified" ? "off" : "nominal", fieldText(frame, "master_mode"));
        spoolChip.set(mm.spooled ? "nominal" : "caution", fieldText(frame, "master_spooled"));
      } else {
        modeChip.set("off", fieldText(frame, "master_mode"));
        spoolChip.set("off", fieldText(frame, "master_spooled"));
      }

      // The game omits health when it has no health source for the vehicle.
      if (state.health != null) {
        hullGauge.element.style.display = "";
        hullGauge.update(state.health, fieldText(frame, "hull"));
      } else {
        hullGauge.element.style.display = "none";
      }

      const shields = state.shields;
      if (shields) {
        shieldGauge.element.style.display = "";
        noShields.style.display = "none";
        shieldGauge.update(shields.level, fieldText(frame, "shields"));
        if (shields.faces.length !== faceCount) {
          rebuildFaces(shields.faces.length);
        }
        for (let i = 0; i < faceGauges.length; i++) {
          const id = FACE_FIELDS[i];
          faceGauges[i].update(shields.faces[i], id ? fieldText(frame, id) : `${Math.round(shields.faces[i] * 100)}%`);
        }
      } else {
        shieldGauge.element.style.display = "none";
        noShields.style.display = "";
        if (faceCount !== 0) {
          rebuildFaces(0);
        }
      }
    },
    frameSource,
    callbacks,
  );

  panel.content.appendChild(modeRow);
  panel.content.appendChild(hullGauge.element);
  panel.content.appendChild(shieldGauge.element);
  panel.content.appendChild(noShields);
  panel.content.appendChild(facesWrap);

  return panel;
}
