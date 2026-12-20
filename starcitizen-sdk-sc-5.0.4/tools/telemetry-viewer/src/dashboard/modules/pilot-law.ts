// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { createPanel, type PanelHandle, type PanelCallbacks } from "../panel";
import type { TelemetryFrame } from "../../types";
import type { FrameSource } from "../../stores/frame-source";
import { makeReading } from "../widgets/reading";
import { fieldText } from "../../fields";
import { createChip } from "../widgets/chip";
import { CRIMESTAT_MAX, crimeStatColor, crimeStatWord } from "../crimestat";

/**
 * The player and the law, like the StarDeck Pilot key and dial: the player handle, the CrimeStat level
 * on a ladder of six cells in the game's colours, the jurisdiction, and the armistice zone.
 * The panel border turns red from level 3 and breathes from level 4.
 */

export function createPilotLawModule(frameSource: FrameSource, callbacks?: PanelCallbacks): PanelHandle {
  const player = makeReading("PLAYER");
  player.value.classList.add("instr-reading-value--text");

  const crime = document.createElement("div");
  crime.className = "crimestat";
  const level = document.createElement("div");
  level.className = "crimestat-level";
  const side = document.createElement("div");
  side.className = "crimestat-side";
  const tag = document.createElement("div");
  tag.className = "crimestat-tag";
  tag.textContent = "CRIMESTAT";
  const word = document.createElement("div");
  word.className = "crimestat-word";
  const ladder = document.createElement("div");
  ladder.className = "crimestat-ladder";
  const cells: HTMLElement[] = [];
  for (let i = 0; i <= CRIMESTAT_MAX; i++) {
    const cell = document.createElement("span");
    cell.className = "crimestat-cell";
    cell.style.setProperty("--cell-color", crimeStatColor(i));
    cell.title = `${i}: ${crimeStatWord(i)}`;
    ladder.appendChild(cell);
    cells.push(cell);
  }
  side.append(tag, word, ladder);
  crime.append(level, side);

  const jurisdiction = makeReading("JURISDICTION");
  jurisdiction.value.classList.add("instr-reading-value--text");

  const zoneRow = document.createElement("div");
  zoneRow.className = "boost-status-row";
  const zoneChip = createChip("ZONE");
  zoneRow.appendChild(zoneChip.element);

  const panel = createPanel(
    { id: "pilot-law", title: "Pilot & Law", size: "sm", disabledOverlay: "NO PLAYER" },
    (_container: HTMLElement, frame: TelemetryFrame) => {
      if (!frame.has_actor) {
        panel.setDisabled(true);
        return;
      }
      panel.setDisabled(false);
      const state = frame.actor.state;

      // The game sends the handle only after the server has sent it.
      player.value.textContent = fieldText(frame, "player_name");

      const cs = state.crime_stat;
      const color = crimeStatColor(cs);
      crime.style.setProperty("--crime-color", color);
      level.textContent = fieldText(frame, "crime_stat");
      word.textContent = crimeStatWord(cs);
      cells.forEach((cell, i) => cell.classList.toggle("crimestat-cell--lit", i <= Math.min(cs, CRIMESTAT_MAX)));
      panel.element.classList.toggle("panel--crime-hot", cs >= 3);
      panel.element.classList.toggle("panel--crime-breathe", cs >= 4);
      panel.element.style.setProperty("--crime-color", color);

      const location = state.location;
      jurisdiction.value.textContent = fieldText(frame, "jurisdiction");
      jurisdiction.value.title = location?.jurisdiction?.id ?? "";
      zoneChip.set(location?.armistice_zone ? "nominal" : "off", fieldText(frame, "armistice_zone"));
    },
    frameSource,
    callbacks,
  );

  panel.content.appendChild(player.cell);
  panel.content.appendChild(crime);
  panel.content.appendChild(jurisdiction.cell);
  panel.content.appendChild(zoneRow);

  return panel;
}
