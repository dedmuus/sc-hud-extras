// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import type { FrameSource } from "../stores/frame-source";
import type { ContractDetails, TelemetryFrame } from "../types";
import { colors } from "../theme";
import { emitNotice } from "./viewer-notices";
import { crimeStatColor, crimeStatWord } from "./crimestat";

/**
 * Watches frames for changes the game sends no event for, and raises viewer notices for them:
 * contract and objective changes, CrimeStat changes, and a new location.
 * The rules follow the StarDeck plugin (sc-streamdeck keys/mission.rs, keys/pilot.rs, and the Navigation dial).
 * The viewer polls the newest frame on every animation frame, so the same frame arrives many times.
 * Every rule compares values, so a repeated frame changes nothing.
 */

const ICON_CONTRACT = `<path d="M7 3h10v18H7z"/><path d="M10 8h4"/><path d="M10 12h4"/><path d="M10 16h2"/>`;
const ICON_OBJECTIVE = `<circle cx="12" cy="12" r="8"/><path d="M8.5 12.5l2.5 2.5 4.5-5"/>`;
const ICON_LAW = `<path d="M12 3l7 3v5c0 4.5-3 8.5-7 10-4-1.5-7-5.5-7-10V6z"/>`;
const ICON_PLACE = `<path d="M12 21s-6-5.6-6-11a6 6 0 0 1 12 0c0 5.4-6 11-6 11z"/><circle cx="12" cy="10" r="2"/>`;

// Digits stand for any number, so "0/2 SCU" and "1/2 SCU" are the same objective.
function shape(text: string): string {
  return text.replace(/\d+/g, "#");
}

function trimmed(text: string | null | undefined): string | null {
  const t = (text ?? "").trim();
  return t ? t : null;
}

class ContractWatch {
  // The contract tracked when the viewer connects is not announced.
  private started = false;
  private contract: string | null = null;
  private title = "";
  private done = 0;
  private total = 0;
  private objective: string | null = null;

  reset(): void {
    this.started = false;
    this.forgetQuietly();
  }

  observe(details: ContractDetails | null, tracked: boolean): void {
    if (!tracked || !details) {
      this.forget();
      return;
    }
    const id = details.contract_id || details.title.trim();
    const title = details.title.trim();
    const giver = trimmed(details.giver_name);
    const objective = trimmed(details.current_objective);
    const done = details.objectives_completed;
    const total = details.objectives_total;
    const same = this.contract === id;
    const moved = (objective && shape(objective)) !== (this.objective && shape(this.objective));

    if (this.started && !same) {
      emitNotice({ key: "contract", label: `NEW CONTRACT: ${title}`, detail: giver ? `FROM ${giver}` : undefined, color: colors.info, icon: ICON_CONTRACT });
    }
    if (same && done > this.done) {
      emitNotice({
        key: "objective-done",
        label: `OBJECTIVE COMPLETE: ${this.objective ?? title}`,
        detail: `${Math.min(done, total)} OF ${total} DONE`,
        color: colors.nominal,
        icon: ICON_OBJECTIVE,
      });
    }
    if (this.started && same && objective) {
      if (moved) {
        emitNotice({
          key: "objective-new",
          label: `NEW OBJECTIVE: ${objective}`,
          detail: total > 0 ? `OBJECTIVE ${Math.min(done + 1, total)} OF ${total}` : undefined,
          color: colors.caution,
          icon: ICON_OBJECTIVE,
        });
      } else if (done === this.done && objective !== this.objective) {
        // A count inside the objective's text moved. Repeats coalesce into one toast.
        emitNotice({ key: "objective-update", label: `OBJECTIVE UPDATE: ${objective}`, color: colors.textSecondary, icon: ICON_OBJECTIVE });
      }
    }

    this.started = true;
    this.contract = id;
    this.title = title;
    this.done = done;
    this.total = total;
    this.objective = objective;
  }

  private forget(): void {
    if (this.contract !== null) {
      if (this.total > 0 && this.done >= this.total) {
        emitNotice({ key: "contract", label: `CONTRACT COMPLETE: ${this.title}`, detail: `ALL ${this.total} OBJECTIVES DONE`, color: colors.nominal, icon: ICON_CONTRACT });
      } else {
        // The game doesn't say whether the contract failed or the player dropped it.
        emitNotice({
          key: "contract",
          label: `CONTRACT ENDED: ${this.title}`,
          detail: this.total > 0 ? `${this.done} OF ${this.total} DONE` : undefined,
          color: colors.textSecondary,
          icon: ICON_CONTRACT,
        });
      }
    }
    this.started = true;
    this.forgetQuietly();
  }

  private forgetQuietly(): void {
    this.contract = null;
    this.title = "";
    this.done = 0;
    this.total = 0;
    this.objective = null;
  }
}

class CrimeStatWatch {
  private last: number | null = null;

  reset(): void {
    this.last = null;
  }

  observe(level: number): void {
    if (this.last !== null && this.last !== level) {
      const raised = level > this.last;
      emitNotice({
        key: "crimestat",
        label: raised ? "CRIMESTAT RAISED" : "CRIMESTAT CLEARED",
        detail: `LEVEL ${level}: ${crimeStatWord(level)}`,
        color: crimeStatColor(level),
        icon: ICON_LAW,
      });
    }
    this.last = level;
  }
}

class LocationWatch {
  private chain: string[] | null = null;

  reset(): void {
    this.chain = null;
  }

  /** A frame without a location keeps the last one, so a gap doesn't announce the place again. */
  observe(frame: TelemetryFrame): void {
    const hierarchy = frame.actor.state.location?.hierarchy ?? [];
    if (hierarchy.length === 0) return;
    const ids = hierarchy.map((l) => l.id);
    const before = this.chain;
    this.chain = ids;
    if (!before) return;
    const deepest = ids[ids.length - 1];
    // Entering a deeper or different place announces it. Moving up the chain, such as leaving a station, doesn't.
    if (deepest !== before[before.length - 1] && ids.length >= before.length) {
      const place = hierarchy[hierarchy.length - 1];
      const parent = hierarchy.length > 1 ? hierarchy[hierarchy.length - 2].display_name : undefined;
      emitNotice({ key: "location", label: `ENTERED ${place.display_name || place.id}`, detail: parent, color: colors.info, icon: ICON_PLACE });
    }
  }
}

export function initViewerWatchers(frameSource: FrameSource): () => void {
  const contract = new ContractWatch();
  const crimeStat = new CrimeStatWatch();
  const location = new LocationWatch();

  const unsubFrame = frameSource.onFrame((frame) => {
    if (!frame.has_actor) {
      // Menus and loading screens: the contract goes away like the game shows it, the rest starts over.
      contract.observe(null, false);
      crimeStat.reset();
      location.reset();
      return;
    }
    const state = frame.actor.state;
    const tracked = state.tracked_contract;
    if (!tracked) {
      contract.observe(null, false);
    } else if (tracked.details) {
      contract.observe(tracked.details, true);
    }
    // A revision whose details haven't arrived yet changes nothing. For a contract already shown,
    // the cache keeps the old details until the new ones arrive.
    crimeStat.observe(state.crime_stat);
    location.observe(frame);
  });

  const unsubStatus = frameSource.onStatus((status) => {
    if (status.state !== "connected") {
      contract.reset();
      crimeStat.reset();
      location.reset();
    }
  });

  return () => {
    unsubFrame();
    unsubStatus();
  };
}
