// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { createPanel, type PanelHandle, type PanelCallbacks } from "../panel";
import type { QuantumTravelState, TelemetryFrame, VehicleQuantumTravel, VehicleMasterMode } from "../../types";
import type { FrameSource } from "../../stores/frame-source";
import { createSegGauge } from "../widgets/seg-gauge";
import { makeReading, setValueWithUnits, type ValuePart } from "../widgets/reading";
import { createChip } from "../widgets/chip";
import { fieldText, setFieldValue } from "../../fields";

/**
 * Quantum drive of the controlled vehicle: the travel phase as the pilot sees it, spool and calibration,
 * the destination, and travel progress.
 * The phases follow the StarDeck quantum travel model (sc-streamdeck keys/quantum_travel.rs).
 * Idle outside NAV mode is STANDBY. Travel reads APPROACHING in the last quarter of the trip's time
 * and ARRIVING in the last tenth.
 */

const APPROACHING_LEFT = 0.25;
const ARRIVING_LEFT = 0.1;
const FULL = 0.999;
const LIGHT_SPEED = 299_792_458;

// Chip style for the drive state the game sends. The chip text comes from the catalog (qt_state).
const STATE_CLASS: Record<QuantumTravelState, string> = {
  unspecified: "off",
  off: "off",
  idle: "nominal",
  aligning: "caution",
  traveling: "nominal",
  cooldown: "caution",
};

/** How the phase banner looks: off, active (yellow), ready (green, blinks), flight, approach (pulses), arrive (flashes), cool (red). */
type Tone = "off" | "active" | "ready" | "flight" | "approach" | "arrive" | "cool";

interface Phase {
  word: string;
  detail?: string;
  tone: Tone;
  /** Share of the trip done, 0 to 1, while travelling with a known departure distance. */
  progress?: number;
}

/** The average speed that arrives on time: distance over ETA, as a fraction of light speed and in Mm/s. */
function formatArrivalSpeed(meters: number, seconds: number): ValuePart[] {
  if (seconds <= 0) return ["---"];
  const speed = meters / seconds;
  return [`${(speed / LIGHT_SPEED).toFixed(2)} `, { unit: "c" }, ` · ${(speed / 1e6).toFixed(0)} `, { unit: "Mm/s" }];
}

const MODE_SHORT: Record<VehicleMasterMode, string> = {
  unspecified: "---",
  navigation: "NAV",
  scm: "SCM",
  stealth: "STEALTH",
};

/** What earlier frames said about the current trip: where it started and how long it is. */
class TripMemory {
  private previous: QuantumTravelState | null = null;
  private departure: number | null = null;
  private trip: number | null = null;
  private etaSeen = false;

  reset(): void {
    this.previous = null;
    this.startTrip();
  }

  private startTrip(): void {
    this.departure = null;
    this.trip = null;
    this.etaSeen = false;
  }

  phase(qt: VehicleQuantumTravel, mode: VehicleMasterMode | null): Phase {
    const eta = qt.eta_seconds;
    const distance = qt.remaining_distance_m;
    if (qt.state === "traveling") {
      if (this.previous !== "traveling") this.startTrip();
      if (eta != null) this.trip = Math.max(this.trip ?? eta, eta);
      if (this.departure == null && distance != null && distance > 0) this.departure = distance;
      this.etaSeen ||= eta != null;
    } else if (this.previous === "traveling") {
      this.startTrip();
    }
    this.previous = qt.state;

    switch (qt.state) {
      case "unspecified":
        return { word: "---", tone: "off" };
      case "off":
        return { word: "QD OFF", tone: "off" };
      case "idle": {
        // Quantum travel is out of reach outside NAV mode.
        if (mode === "scm" || mode === "stealth") {
          return { word: "STANDBY", detail: `${MODE_SHORT[mode]} MODE`, tone: "off" };
        }
        if (qt.spool_ratio < FULL) return { word: "SPOOLING", tone: "active" };
        if (qt.calibration_ratio >= FULL) return { word: "READY TO JUMP", tone: "ready" };
        // Calibration starts only once a destination is set.
        return qt.calibration_ratio > 0
          ? { word: "CALIBRATING", tone: "active" }
          : { word: "SPOOLED", detail: qt.destination ? undefined : "SET A DESTINATION", tone: "active" };
      }
      case "aligning":
        return { word: "ALIGNING", tone: "active" };
      case "traveling": {
        // The ETA goes away, or reaches zero, as the drive drops out of travel.
        if ((eta == null && this.etaSeen) || (eta != null && Math.ceil(eta) <= 0)) {
          return { word: "COOLDOWN", tone: "cool" };
        }
        const progress =
          distance != null && this.departure != null
            ? Math.min(Math.max(1 - distance / this.departure, 0), 1)
            : undefined;
        if (eta != null) {
          const trip = Math.max(this.trip ?? eta, eta);
          const left = trip > 0 ? eta / trip : 0;
          if (left <= ARRIVING_LEFT) return { word: "ARRIVING", tone: "arrive", progress };
          if (left <= APPROACHING_LEFT) return { word: "APPROACHING", tone: "approach", progress };
        }
        if (eta == null && distance == null) return { word: "RAMP UP", tone: "active" };
        return { word: "IN FLIGHT", tone: "flight", progress };
      }
      case "cooldown":
        return { word: "COOLDOWN", tone: "cool" };
    }
  }
}

export function createVehicleQuantumModule(frameSource: FrameSource, callbacks?: PanelCallbacks): PanelHandle {
  const banner = document.createElement("div");
  banner.className = "qt-phase qt-phase--off";
  const bannerWord = document.createElement("div");
  bannerWord.className = "qt-phase-word";
  const bannerDetail = document.createElement("div");
  bannerDetail.className = "qt-phase-detail";
  banner.append(bannerWord, bannerDetail);

  const stateRow = document.createElement("div");
  stateRow.className = "boost-status-row";
  const stateChip = createChip("QT");
  stateRow.appendChild(stateChip.element);

  const spoolGauge = createSegGauge("SPOOL", "progress");
  const calibrationGauge = createSegGauge("CALIB", "progress");
  const tripGauge = createSegGauge("TRIP", "progress");
  const destination = makeReading("DESTINATION");
  destination.value.classList.add("instr-reading-value--text");

  const progressRow = document.createElement("div");
  progressRow.className = "reading-pair";
  const eta = makeReading("ETA");
  const distance = makeReading("DISTANCE");
  progressRow.appendChild(eta.cell);
  progressRow.appendChild(distance.cell);
  const speed = makeReading("ARRIVAL SPEED");

  const memory = new TripMemory();

  const panel = createPanel(
    { id: "vehicle-quantum", title: "Quantum Drive", size: "sm", disabledOverlay: "NO QUANTUM DRIVE" },
    (_container: HTMLElement, frame: TelemetryFrame) => {
      const qt = frame.vehicle.state.quantum_travel;
      if (!qt) {
        memory.reset();
        panel.setDisabled(true);
        return;
      }
      panel.setDisabled(false);

      const phase = memory.phase(qt, frame.vehicle.state.master_mode?.mode ?? null);
      banner.className = `qt-phase qt-phase--${phase.tone}`;
      bannerWord.textContent = phase.word;
      bannerDetail.textContent = phase.detail ?? "";
      bannerDetail.hidden = !phase.detail;

      stateChip.set(STATE_CLASS[qt.state] ?? STATE_CLASS.unspecified, fieldText(frame, "qt_state"));

      spoolGauge.update(qt.spool_ratio, fieldText(frame, "qt_spool"));
      calibrationGauge.update(qt.calibration_ratio, fieldText(frame, "qt_calib"));
      tripGauge.element.style.display = phase.progress != null ? "" : "none";
      // Trip progress is the viewer's own value: the catalog has no field for it.
      if (phase.progress != null) tripGauge.update(phase.progress, `${Math.round(phase.progress * 100)}%`);

      // UNMARKED when the game names no destination in travel, as the StarDeck dial shows it.
      // The catalog can't do this: it formats qt_dest without the drive state.
      destination.value.textContent =
        qt.state === "traveling" && !qt.destination?.display_name?.trim() ? "UNMARKED" : fieldText(frame, "qt_dest");
      destination.value.title = qt.destination?.id ?? "";

      setFieldValue(eta.value, frame, "qt_eta");
      setFieldValue(distance.value, frame, "qt_dist");
      setValueWithUnits(
        speed.value,
        ...(qt.remaining_distance_m != null && qt.eta_seconds != null
          ? formatArrivalSpeed(qt.remaining_distance_m, qt.eta_seconds)
          : ["---"]),
      );
    },
    frameSource,
    callbacks,
  );

  panel.content.appendChild(banner);
  panel.content.appendChild(stateRow);
  panel.content.appendChild(spoolGauge.element);
  panel.content.appendChild(calibrationGauge.element);
  panel.content.appendChild(tripGauge.element);
  panel.content.appendChild(destination.cell);
  panel.content.appendChild(progressRow);
  panel.content.appendChild(speed.cell);

  return panel;
}
