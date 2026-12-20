// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { highlightOnChange } from "./flash";
import { colors } from "../../theme";

export interface StatusGridItem {
  key: string;
  label: string;
}

const STRING_COLORS: Record<string, string> = {
  nominal: colors.nominal,
  off: colors.statusOff,
  inactive: colors.caution,
  unavailable: colors.statusUnspecified,
  minor_flashing: colors.caution,
  minor_on: colors.caution,
  major_flashing: colors.warning,
  major_on: colors.warning,
  unspecified: colors.statusUnspecified,
};

const ON_STATES = new Set(["nominal", "minor_on", "minor_flashing", "major_on", "major_flashing"]);
const FLASHING_STATES = new Set(["minor_flashing", "major_flashing"]);

export function createStatusGrid(items: StatusGridItem[]): {
  element: HTMLElement;
  update(values: Record<string, string | boolean>): void;
} {
  const grid = document.createElement("div");
  grid.className = "status-grid";

  const indicators: Map<string, { cell: HTMLElement; dot: HTMLElement; label: HTMLElement; wasOn: boolean | undefined }> = new Map();

  for (const item of items) {
    const cell = document.createElement("div");
    cell.className = "status-grid-cell";

    const dot = document.createElement("span");
    dot.className = "status-dot-indicator";
    dot.addEventListener("animationend", () => {
      dot.classList.remove("status-changed");
    });

    const label = document.createElement("span");
    label.className = "status-grid-label";
    label.textContent = item.label;

    cell.appendChild(dot);
    cell.appendChild(label);
    grid.appendChild(cell);

    cell.addEventListener("animationend", () => {
      cell.classList.remove("status-pulsed");
    });

    indicators.set(item.key, { cell, dot, label, wasOn: undefined as boolean | undefined });
  }

  function update(values: Record<string, string | boolean>): void {
    for (const item of items) {
      const entry = indicators.get(item.key);
      if (!entry) continue;

      const val = values[item.key];
      let isOn = false;

      if (typeof val === "boolean") {
        entry.dot.style.backgroundColor = val ? colors.nominal : colors.statusOff;
        entry.dot.classList.remove("status-flashing");
        highlightOnChange(entry.dot, String(val));
        isOn = val;
      } else if (typeof val === "string") {
        const color = STRING_COLORS[val] || "#444";
        entry.dot.style.backgroundColor = color;

        if (FLASHING_STATES.has(val)) {
          entry.dot.classList.add("status-flashing");
        } else {
          entry.dot.classList.remove("status-flashing");
        }
        highlightOnChange(entry.dot, val);
        isOn = ON_STATES.has(val);
      } else {
        entry.dot.style.backgroundColor = colors.statusUnspecified;
        entry.dot.classList.remove("status-flashing");
      }

      entry.cell.classList.toggle("status-on", isOn);
      entry.cell.classList.toggle("status-off", !isOn);

      // Pulse on state change (skip first frame)
      if (entry.wasOn !== undefined && entry.wasOn !== isOn) {
        entry.cell.classList.remove("status-pulsed");
        requestAnimationFrame(() => {
          entry.cell.classList.add("status-pulsed");
        });
      }
      entry.wasOn = isOn;
    }
  }

  return { element: grid, update };
}
