// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

export interface AnnunciatorItem {
  key: string;
  label: string;
}

export type AnnState =
  | "off"
  | "nominal"
  | "caution"
  | "warning"
  | "flash-minor"
  | "flash-major";

export interface AnnUpdate {
  state: AnnState;
  value?: string;
}

/**
 * Maps raw annunciator string values from telemetry to AnnState.
 */
export function mapAnnunciatorString(raw: string): AnnState {
  switch (raw) {
    case "nominal":
      return "nominal";
    case "minor_on":
      return "caution";
    case "minor_flashing":
      return "flash-minor";
    case "major_on":
      return "warning";
    case "major_flashing":
      return "flash-major";
    case "off":
    case "unspecified":
    default:
      return "off";
  }
}

const STATE_CLASSES: Record<AnnState, string> = {
  off: "",
  nominal: "ann-nominal",
  caution: "ann-caution",
  warning: "ann-warning",
  "flash-minor": "ann-flash-minor",
  "flash-major": "ann-flash-major",
};

const ALL_STATE_CLASSES = [
  "ann-nominal",
  "ann-caution",
  "ann-warning",
  "ann-flash-minor",
  "ann-flash-major",
];

export function createAnnunciatorGrid(
  items: AnnunciatorItem[],
  columns?: number,
): {
  element: HTMLElement;
  update(values: Record<string, AnnUpdate>): void;
} {
  const grid = document.createElement("div");
  grid.className = "ann-grid";
  if (columns) {
    grid.style.gridTemplateColumns = `repeat(${columns}, 1fr)`;
  }

  const cells: Map<
    string,
    { cell: HTMLElement; labelEl: HTMLElement; valueEl: HTMLElement | null }
  > = new Map();

  for (const item of items) {
    const cell = document.createElement("div");
    cell.className = "ann-cell";

    const labelEl = document.createElement("span");
    labelEl.className = "ann-label";
    labelEl.textContent = item.label;
    cell.appendChild(labelEl);

    cells.set(item.key, { cell, labelEl, valueEl: null });
    grid.appendChild(cell);
  }

  function update(values: Record<string, AnnUpdate>): void {
    for (const item of items) {
      const entry = cells.get(item.key);
      if (!entry) continue;

      const upd = values[item.key];
      if (!upd) continue;

      // Update state class
      entry.cell.classList.remove(...ALL_STATE_CLASSES);
      const cls = STATE_CLASSES[upd.state];
      if (cls) entry.cell.classList.add(cls);

      // Update value sub-label if provided
      if (upd.value !== undefined) {
        if (!entry.valueEl) {
          const valueEl = document.createElement("span");
          valueEl.className = "ann-value";
          entry.cell.appendChild(valueEl);
          entry.valueEl = valueEl;
        }
        entry.valueEl.textContent = upd.value;
      } else if (entry.valueEl) {
        entry.valueEl.textContent = "";
      }
    }
  }

  return { element: grid, update };
}
