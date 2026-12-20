// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { createPanel, type PanelHandle, type PanelCallbacks } from "../panel";
import {
  createAnnunciatorGrid,
  mapAnnunciatorString,
  type AnnUpdate,
} from "../widgets/annunciator";
import type { TelemetryFrame } from "../../types";
import type { FrameSource } from "../../stores/frame-source";

const ANNUNCIATOR_ITEMS = [
  { key: "pwr", label: "PWR" },
  { key: "wpn", label: "WPN" },
  { key: "thr", label: "THR" },
  { key: "shld", label: "SHLD" },
  { key: "cool", label: "COOL" },
  { key: "qdrv", label: "QDRV" },
  { key: "radr", label: "RADR" },
  { key: "prox", label: "PROX" },
  { key: "hit", label: "HIT" },
  { key: "misl", label: "MISL" },
];

export function createVehicleAnnunciatorsModule(frameSource: FrameSource, callbacks?: PanelCallbacks): PanelHandle {
  const annGrid = createAnnunciatorGrid(ANNUNCIATOR_ITEMS, 5);

  const panel = createPanel(
    { id: "vehicle-annunciators", title: "Annunciators", size: "sm", disabledOverlay: "NO FLIGHT DATA" },
    (_container: HTMLElement, frame: TelemetryFrame) => {
      const v = frame.vehicle;

      if (!v.state.name) {
        panel.setDisabled(true);
        return;
      }
      panel.setDisabled(false);

      if (v.state.annunciators) {
        const annStates: Record<string, AnnUpdate> = {};
        const raw = v.state.annunciators as unknown as Record<string, string>;
        for (const item of ANNUNCIATOR_ITEMS) {
          const val = raw[item.key];
          annStates[item.key] = { state: val ? mapAnnunciatorString(val) : "off" };
        }
        annGrid.update(annStates);
      }
    },
    frameSource,
    callbacks,
  );

  panel.content.appendChild(annGrid.element);

  return panel;
}
