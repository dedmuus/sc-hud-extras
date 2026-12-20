// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

/**
 * Shared design tokens for canvas widgets and dynamic JS color assignments.
 * Source of truth for colors used outside CSS (canvas 2D, inline style.color, etc.).
 *
 * CSS classes should use the Tailwind theme tokens / CSS custom properties instead.
 */

export const colors = {
  /* ── Surfaces ── */
  glass: "#050810",
  surface1: "#080c14",
  surface2: "#0a0f18",
  surface3: "#0e141e",
  surfaceInset: "#040710",

  /* ── Foreground ── */
  textPrimary: "#d4dae0",
  textSecondary: "#99a3ad",
  textTertiary: "#738090",
  textMuted: "#4d5868",

  /* ── Accent — tactical amber ── */
  accent: "#f0b430",

  /* ── Semantic ── */
  nominal: "#00eebc",
  caution: "#f0b430",
  warning: "#ef4442",
  warningBright: "#ff5654",
  info: "#6cb6ff",

  /* ── Status dot colors ── */
  statusOff: "#484f58",
  statusUnspecified: "#363b44",
} as const;

/** Font stack used in canvas text rendering. Canvas text ignores CSS text-transform, so callers uppercase their strings. */
export const fontMono =
  "'Saira Condensed', 'Cascadia Mono', 'JetBrains Mono', 'Consolas', monospace";

/**
 * Convert a hex color to an rgba() string.
 * Accepts 3, 4, 6, or 8-char hex (with or without #).
 */
export function alpha(hex: string, a: number): string {
  const h = hex.replace("#", "");
  const r = parseInt(h.substring(0, 2), 16);
  const g = parseInt(h.substring(2, 4), 16);
  const b = parseInt(h.substring(4, 6), 16);
  return `rgba(${r}, ${g}, ${b}, ${a})`;
}

/** Map a 0-1 ratio to nominal/caution/warning colors for vital gauges. */
export function vitalColor(ratio: number): string {
  if (ratio > 0.6) return colors.nominal;
  if (ratio > 0.3) return colors.caution;
  return colors.warning;
}

/** Map a 0-1 ratio to temperature colors (cold=info, normal=nominal, hot=warning). */
export function bodyTempColor(ratio: number): string {
  if (ratio < 0.3) return colors.info;
  if (ratio < 0.75) return colors.nominal;
  if (ratio < 0.9) return colors.caution;
  return colors.warning;
}

/** Map a G-force value to zone color. */
export function zoneColor(g: number): string {
  if (g < -1) return colors.warning;
  if (g < 0) return colors.caution;
  if (g < 3) return colors.nominal;
  if (g < 6) return colors.caution;
  return colors.warning;
}
