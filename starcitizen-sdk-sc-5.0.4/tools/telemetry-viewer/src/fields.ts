// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

// Display text for telemetry values comes from the StarDeck field catalog (fields.toml),
// formatted in Rust by crates/sc-field-catalog. The Stream Deck keys use the same formatter,
// so a value reads the same in both tools. Don't format a catalog field in TypeScript:
// change fields.toml in sc-streamdeck, then copy the crates here again.

import type { FieldReading, TelemetryFrame } from "./types";
import { setValueWithUnits, type ValuePart } from "./dashboard/widgets/reading";

/** What the catalog shows for a field with no data. */
export const NO_DATA = "—";

export function field(frame: TelemetryFrame, id: string): FieldReading | undefined {
  return frame.fields[id];
}

/** Catalog text with the unit, or NO_DATA. */
export function fieldText(frame: TelemetryFrame, id: string): string {
  return frame.fields[id]?.text ?? NO_DATA;
}

/** Catalog text without the unit, or NO_DATA. Use it where a label already shows the unit. */
export function fieldBare(frame: TelemetryFrame, id: string): string {
  return frame.fields[id]?.bare ?? NO_DATA;
}

/** Catalog text as value parts, with the unit apart so that it keeps its case ("Mm", not "MM"). */
export function fieldParts(frame: TelemetryFrame, id: string): ValuePart[] {
  const reading = frame.fields[id];
  if (!reading) return [NO_DATA];
  if (!reading.unit) return [reading.text];
  // The formatter writes "°" and "%" units with no space.
  const gap = reading.unit.startsWith("\u00B0") || reading.unit.startsWith("%") ? "" : " ";
  return [reading.bare + gap, { unit: reading.unit }];
}

/** Shows a catalog field in a DOM element whose CSS uppercases text, keeping the unit's case. */
export function setFieldValue(el: HTMLElement, frame: TelemetryFrame, id: string): void {
  setValueWithUnits(el, ...fieldParts(frame, id));
}
