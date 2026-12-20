// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { createTreeView } from "./tree";
import { createChartPane } from "./charts";
import type { FrameSource } from "../stores/frame-source";

export function initRawData(container: HTMLElement, frameSource: FrameSource): void {
  // Create flex layout
  const flexContainer = document.createElement("div");
  flexContainer.className = "rawdata-container";

  // Left pane: tree view
  const treePane = document.createElement("div");
  treePane.className = "rawdata-tree-pane";

  const tree = createTreeView(frameSource);
  treePane.appendChild(tree.element);

  // Right pane: chart pane
  const chartPaneWrapper = document.createElement("div");
  chartPaneWrapper.className = "rawdata-chart-pane";

  const chartPane = createChartPane();
  chartPaneWrapper.appendChild(chartPane.element);

  flexContainer.appendChild(treePane);
  flexContainer.appendChild(chartPaneWrapper);
  container.appendChild(flexContainer);

  // Wire tree pin changes to chart updates
  tree.onPinChange((pinned: string[]) => {
    chartPane.updatePins(pinned);
  });

  // Wire chart remove button back to tree
  chartPane.setRemovePinCallback((path: string) => {
    tree.removePinned(path);
    // After removing from tree, update charts with new pinned list
    chartPane.updatePins(tree.getPinnedFields());
  });
}
