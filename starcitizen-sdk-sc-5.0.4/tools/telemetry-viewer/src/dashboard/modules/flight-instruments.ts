// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { createPanel, type PanelHandle, type PanelCallbacks } from "../panel";
import { createHeadingIndicator } from "../widgets/heading-indicator";
import { createAltitudeTape } from "../widgets/altitude-tape";
import { makeReading } from "../widgets/reading";
import type { TelemetryFrame } from "../../types";
import { fieldBare, fieldText, setFieldValue } from "../../fields";
import type { FrameSource } from "../../stores/frame-source";

export function createFlightInstrumentsModule(frameSource: FrameSource, callbacks?: PanelCallbacks): PanelHandle {
  // Heading compass strip — full width, label baked into canvas
  const headingIndicator = createHeadingIndicator();

  // Primary row: speed | altitude tape | atmo density
  const primaryRow = document.createElement("div");
  primaryRow.className = "instr-primary-row";

  const speedReading = makeReading("SPEED");
  speedReading.value.classList.add("instr-reading-value--accent");
  primaryRow.appendChild(speedReading.cell);

  const altitudeTape = createAltitudeTape();
  primaryRow.appendChild(altitudeTape.element);

  const atmReading = makeReading("ATMO DENSITY");
  primaryRow.appendChild(atmReading.cell);

  const panel = createPanel(
    { id: "flight-instruments", title: "Flight Instruments", size: "lg", disabledOverlay: "NO FLIGHT DATA" },
    (_container: HTMLElement, frame: TelemetryFrame) => {
      const v = frame.vehicle;

      if (v.state.flight) {
        panel.setDisabled(false);
        const instr = v.state.flight.instruments;

        headingIndicator.update(instr.heading, fieldText(frame, "heading"));
        altitudeTape.update(instr.altitude, instr.vertical_speed_indicator, {
          alt: fieldBare(frame, "alt"),
          radarAlt: fieldBare(frame, "radar_alt"),
          vsi: fieldBare(frame, "vsi"),
        });

        setFieldValue(speedReading.value, frame, "speed");
        setFieldValue(atmReading.value, frame, "atmo_density");
      } else {
        panel.setDisabled(true);
      }
    },
    frameSource,
    callbacks,
  );

  panel.content.appendChild(headingIndicator.element);
  panel.content.appendChild(primaryRow);

  return panel;
}
