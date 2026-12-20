// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { createPanel, type PanelHandle, type PanelCallbacks } from "../panel";
import type { GameState, TelemetryFrame } from "../../types";
import type { FrameSource } from "../../stores/frame-source";
import { makeReading } from "../widgets/reading";
import { createChip } from "../widgets/chip";

/** Game session state, pause menu, and game mode. The game sends these in every frame. */

const STATE_DISPLAY: Record<GameState, { style: string; text: string }> = {
  unspecified: { style: "off", text: "---" },
  front_end: { style: "off", text: "MENU" },
  loading: { style: "caution", text: "LOADING" },
  in_game: { style: "nominal", text: "IN GAME" },
};

export function createGameSessionModule(frameSource: FrameSource, callbacks?: PanelCallbacks): PanelHandle {
  const chipRow = document.createElement("div");
  chipRow.className = "boost-status-row";
  const stateChip = createChip("STATE");
  const pauseChip = createChip("MENU");
  chipRow.appendChild(stateChip.element);
  chipRow.appendChild(pauseChip.element);

  const mode = makeReading("GAME MODE");
  mode.value.classList.add("instr-reading-value--text");

  const panel = createPanel(
    { id: "game-session", title: "Game Session", size: "sm", disabledOverlay: "NO GAME DATA" },
    (_container: HTMLElement, frame: TelemetryFrame) => {
      panel.setDisabled(false);
      const game = frame.game;
      const display = STATE_DISPLAY[game.state] ?? STATE_DISPLAY.unspecified;
      stateChip.set(display.style, display.text);
      pauseChip.set(game.menu_open ? "caution" : "off", game.menu_open ? "PAUSED" : "CLOSED");

      mode.value.textContent = game.game_mode || "---";
    },
    frameSource,
    callbacks,
  );

  panel.content.appendChild(chipRow);
  panel.content.appendChild(mode.cell);

  return panel;
}
