// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

/**
 * CrimeStat levels in the game's own colours and words, as the StarDeck Pilot key shows them
 * (sc-streamdeck keys/pilot.rs). CrimeStat is the one place that leaves the viewer's palette.
 */

export const CRIMESTAT_MAX = 5;

export function crimeStatColor(level: number): string {
  if (level <= 0) return "#3dd87a";
  if (level === 1) return "#f2d33a";
  if (level === 2) return "#ff8f2e";
  return "#ff4533";
}

/** CLEAN at 0, WANTED from 1 to 3, HIGH from 4. */
export function crimeStatWord(level: number): string {
  if (level <= 0) return "CLEAN";
  if (level <= 3) return "WANTED";
  return "HIGH";
}
