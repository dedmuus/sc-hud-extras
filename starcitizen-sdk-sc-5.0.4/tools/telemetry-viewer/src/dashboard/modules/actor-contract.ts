// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { createPanel, type PanelHandle, type PanelCallbacks } from "../panel";
import type { TelemetryFrame } from "../../types";
import type { FrameSource } from "../../stores/frame-source";
import { makeReading } from "../widgets/reading";
import { createChip } from "../widgets/chip";

/**
 * The contract the player tracks: title, giver, current objective, progress, and time left.
 * Progress and the countdown follow the StarDeck Mission key (sc-streamdeck keys/mission.rs):
 * one pip per objective, and a red, blinking countdown in the last two minutes.
 * Changes to the contract and its objectives show as toasts (watchers.ts).
 */

// With this many seconds left or fewer, the countdown turns red and blinks.
const CRITICAL_SECONDS = 120;
// More objectives than this show as a count only.
const MAX_PIPS = 10;

/** M:SS under an hour, H:MM:SS above it, and days in front past a day. */
function formatTimeLeft(seconds: number): string {
  const d = Math.floor(seconds / 86400);
  const h = Math.floor((seconds % 86400) / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  const s = seconds % 60;
  const ss = String(s).padStart(2, "0");
  if (d > 0) return `${d}D ${h}:${String(m).padStart(2, "0")}:${ss}`;
  if (h > 0) return `${h}:${String(m).padStart(2, "0")}:${ss}`;
  return `${m}:${ss}`;
}

export function createActorContractModule(frameSource: FrameSource, callbacks?: PanelCallbacks): PanelHandle {
  const chipRow = document.createElement("div");
  chipRow.className = "boost-status-row";
  const syncChip = createChip("DATA");
  const statusChip = createChip("STATUS");
  chipRow.appendChild(syncChip.element);
  chipRow.appendChild(statusChip.element);

  const title = makeReading("CONTRACT");
  title.value.classList.add("instr-reading-value--text");
  const giver = makeReading("GIVER");
  giver.value.classList.add("instr-reading-value--text");
  const objective = makeReading("OBJECTIVE");
  objective.value.classList.add("instr-reading-value--text");

  const progressRow = document.createElement("div");
  progressRow.className = "reading-pair";
  const progress = makeReading("PROGRESS");
  const timeLeft = makeReading("TIME LEFT");
  progressRow.appendChild(progress.cell);
  progressRow.appendChild(timeLeft.cell);

  const pips = document.createElement("div");
  pips.className = "objective-pips";
  let pipCount = -1;

  function setPips(done: number, total: number): void {
    const shown = total <= MAX_PIPS ? total : 0;
    if (shown !== pipCount) {
      pips.replaceChildren();
      for (let i = 0; i < shown; i++) {
        const pip = document.createElement("span");
        pip.className = "objective-pip";
        pips.appendChild(pip);
      }
      pipCount = shown;
    }
    pips.hidden = shown === 0;
    Array.from(pips.children).forEach((pip, i) => pip.classList.toggle("objective-pip--done", i < done));
  }

  const panel = createPanel(
    { id: "actor-contract", title: "Tracked Contract", size: "sm", disabledOverlay: "NO TRACKED CONTRACT" },
    (_container: HTMLElement, frame: TelemetryFrame) => {
      const contract = frame.has_actor ? frame.actor.state.tracked_contract : null;
      if (!contract) {
        panel.setDisabled(true);
        return;
      }
      panel.setDisabled(false);

      syncChip.set(contract.pending ? "caution" : "nominal", contract.pending ? "UPDATING" : `REV ${contract.revision}`);
      panel.element.classList.toggle("panel--updating", contract.pending);

      const details = contract.details;
      if (!details) {
        statusChip.set("off", "---");
        title.value.textContent = "---";
        giver.value.textContent = "---";
        objective.value.textContent = "---";
        progress.value.textContent = "---";
        timeLeft.value.textContent = "---";
        timeLeft.value.classList.remove("countdown--critical");
        setPips(0, 0);
        return;
      }

      title.value.textContent = details.title || "---";
      title.value.title = details.contract_id;
      giver.value.textContent = details.giver_name || "---";
      objective.value.textContent = details.current_objective ?? "---";

      const done = Math.min(details.objectives_completed, details.objectives_total);
      const total = details.objectives_total;
      progress.value.textContent = `${done} / ${total}`;
      setPips(done, total);
      const allDone = total > 0 && done >= total;

      // The game sends only the end time, so the viewer computes the time left from the local UTC clock.
      let critical = false;
      let timeUp = false;
      if (details.ends_at_unix_ms != null) {
        const seconds = Math.max(0, Math.ceil((details.ends_at_unix_ms - Date.now()) / 1000));
        timeUp = seconds === 0;
        critical = !timeUp && seconds <= CRITICAL_SECONDS;
        // At zero, wait for the game to end the contract.
        timeLeft.value.textContent = timeUp ? "TIME UP" : formatTimeLeft(seconds);
      } else {
        timeLeft.value.textContent = "NO LIMIT";
      }
      timeLeft.value.classList.toggle("countdown--critical", critical || timeUp);
      timeLeft.value.classList.toggle("countdown--blink", critical);

      if (allDone) {
        statusChip.set("nominal", "ALL DONE");
      } else if (timeUp) {
        statusChip.set("warning", "TIME UP");
      } else if (critical) {
        statusChip.set("warning", "HURRY");
      } else {
        statusChip.set("caution", "ACTIVE");
      }
    },
    frameSource,
    callbacks,
  );

  panel.content.appendChild(chipRow);
  panel.content.appendChild(title.cell);
  panel.content.appendChild(giver.cell);
  panel.content.appendChild(objective.cell);
  panel.content.appendChild(progressRow);
  panel.content.appendChild(pips);

  return panel;
}
