// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

/**
 * Briefly highlights a status dot with a teal outline ring when its state changes.
 * Applies `.status-changed` CSS class which shows a fading box-shadow outline.
 */
export function highlightOnChange(dot: HTMLElement, newState: string): boolean {
  const prev = dot.dataset.state;
  if (prev === newState) return false;
  dot.dataset.state = newState;
  if (prev === undefined) return true; // first call, don't animate
  dot.classList.remove("status-changed");
  requestAnimationFrame(() => {
    dot.classList.add("status-changed");
  });
  return true;
}
