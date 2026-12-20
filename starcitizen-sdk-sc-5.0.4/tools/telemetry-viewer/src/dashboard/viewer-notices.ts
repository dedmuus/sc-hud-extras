// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

/**
 * Notices the viewer derives by comparing frames, such as a completed objective or a CrimeStat change.
 * The game sends no event for these. The notification toasts show them next to the game events.
 */

export interface ViewerNotice {
  /** Toasts with the same key coalesce, like repeated game events. */
  key: string;
  label: string;
  detail?: string;
  color: string;
  /** 24x24 stroke icon paths. */
  icon: string;
}

type NoticeCallback = (notice: ViewerNotice) => void;

const listeners = new Set<NoticeCallback>();

export function emitNotice(notice: ViewerNotice): void {
  for (const fn of listeners) {
    try {
      fn(notice);
    } catch (err) {
      console.error("[notices] listener threw:", err);
    }
  }
}

export function onNotice(fn: NoticeCallback): () => void {
  listeners.add(fn);
  return () => listeners.delete(fn);
}
