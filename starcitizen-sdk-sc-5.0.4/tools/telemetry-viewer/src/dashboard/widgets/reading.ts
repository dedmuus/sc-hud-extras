// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

/** Vertical reading cell -- small label on top, large value below. */
export function makeReading(label: string): { cell: HTMLElement; value: HTMLElement } {
  const cell = document.createElement("div");
  cell.className = "instr-reading";

  const lbl = document.createElement("div");
  lbl.className = "instr-reading-label";
  lbl.textContent = label;

  const val = document.createElement("div");
  val.className = "instr-reading-value";
  val.textContent = "---";

  cell.appendChild(lbl);
  cell.appendChild(val);
  return { cell, value: val };
}

/** A value with its unit. The unit keeps its own case, because "Mm" in capitals reads as millimetres. */
export type ValuePart = string | { unit: string };

/** Sets a reading's value from text and units. Rebuilds the DOM only when the text changes. */
export function setValueWithUnits(el: HTMLElement, ...parts: ValuePart[]): void {
  const key = parts.map((p) => (typeof p === "string" ? p : `\u0000${p.unit}`)).join("");
  if (el.dataset.valueKey === key) return;
  el.dataset.valueKey = key;
  el.replaceChildren(
    ...parts.map((p) => {
      if (typeof p === "string") return document.createTextNode(p);
      const unit = document.createElement("span");
      unit.className = "unit";
      unit.textContent = p.unit;
      return unit;
    }),
  );
}
