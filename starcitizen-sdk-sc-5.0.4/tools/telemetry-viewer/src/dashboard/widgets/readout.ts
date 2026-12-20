// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { colors, alpha, fontMono } from "../../theme";

export function drawReadout(
  c: CanvasRenderingContext2D,
  x: number,
  y: number,
  cw: number,
  label: string,
  value: string,
  valueColor: string,
  // Catalog text keeps its case, for example "hPa".
  uppercaseValue = true,
): void {
  c.textBaseline = "top";
  c.textAlign = "left";
  c.font = `bold 9px ${fontMono}`;
  c.fillStyle = alpha(colors.textPrimary, 0.55);
  c.fillText(label.toUpperCase(), x, y);
  c.font = `bold 16px ${fontMono}`;
  c.fillStyle = valueColor;
  c.fillText(uppercaseValue ? value.toUpperCase() : value, x, y + 11);
}
