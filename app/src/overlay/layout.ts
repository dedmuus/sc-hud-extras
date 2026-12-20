// Panel positions, saved per situation (on foot, pilot, crew, turret, mining/salvage/scan),
// because the game's own HUD moves between them. Positions are % of the screen, so they
// survive a change of resolution or monitor.

import { load, type Store } from "@tauri-apps/plugin-store";
import type { Context } from "../types";

export type Pos = { x: number; y: number };
export type PanelPositions = Record<string, Pos>;
export type LayoutGroup = "foot" | "pilot" | "crew" | "turret" | "ops";

export const GROUP_LABELS: Record<LayoutGroup, string> = {
  foot: "On foot",
  pilot: "Pilot",
  crew: "Crew",
  turret: "Turret",
  ops: "Mining / salvage / scan",
};

/**
 * Panels with one position for every situation: they look the same everywhere, so moving
 * them once should move them in every profile.
 */
export const SHARED_PANELS: ReadonlySet<string> = new Set(["perf"]);
const SHARED_KEY = "all";

/** Short names for the switcher buttons. */
export const GROUP_SHORT: Record<LayoutGroup, string> = {
  foot: "On foot",
  pilot: "Pilot",
  crew: "Crew",
  turret: "Turret",
  ops: "Mining",
};

export const GROUP_ORDER: LayoutGroup[] = ["foot", "pilot", "crew", "turret", "ops"];

/** Panels shown in every situation. */
const COMMON = ["banner", "title", "location", "perf", "alerts", "toasts", "hint", "notes", "timers", "contract"];

/**
 * The panels each situation can show, so the layout editor shows one situation's panels at a
 * time instead of every panel stacked together.
 */
export const GROUP_PANELS: Record<LayoutGroup, ReadonlySet<string>> = {
  foot: new Set([...COMMON, "vitals", "trade", "latch", "hauling"]),
  pilot: new Set([...COMMON, "quantum", "hauling"]),
  crew: new Set([...COMMON, "quantum", "hauling"]),
  turret: new Set([...COMMON, "quantum"]),
  ops: new Set([...COMMON, "quantum"]),
};

const OPS_MODES = new Set(["mining", "salvage", "scanning"]);
const STORE_FILE = "layout.json";
const STORE_KEY = "layouts";
const OLD_KEY = "panels";
const OFF_KEY = "off";

/** Default positions (the fps line, quantum, alerts and contract follow Moose's in-game setup). Panels anchored at their centre (banner, toasts) say so in CSS. */
export const DEFAULTS: PanelPositions = {
  banner: { x: 50, y: 9 },
  quantum: { x: 84.9, y: 33.8 },
  latch: { x: 84.9, y: 20 }, // on foot: right side, where the seated quantum panel sits
  toasts: { x: 98, y: 60 }, // anchored at its right edge
  alerts: { x: 84.8, y: 51.3 },
  hint: { x: 3, y: 22 },
  title: { x: 50, y: 20 },
  location: { x: 3, y: 5 },
  perf: { x: 83.8, y: 1.1 },
  vitals: { x: 3, y: 40 },
  contract: { x: 2.9, y: 61.1 },
  notes: { x: 3, y: 70 },
  trade: { x: 3, y: 49 }, // on foot only, in the contract card's place
  hauling: { x: 3, y: 34 }, // seated: the on-foot vitals spot is free
  timers: { x: 74, y: 78 },
};

/** Defaults that differ by layout group. On foot the quantum panel's place is free. */
export const GROUP_DEFAULTS: Partial<Record<LayoutGroup, PanelPositions>> = {
  foot: { hauling: { x: 74, y: 34 } },
};

/** Brief top-middle items: allowed in the middle of the top edge, so exempt from the centre rule. */
export const BRIEF_PANELS: ReadonlySet<string> = new Set(["banner", "title"]);

/** The centre third of the screen, in %, kept clear of persistent panels. */
export const CENTRE = { left: 100 / 3, right: 200 / 3, top: 100 / 3, bottom: 200 / 3 };

export type Rect = { left: number; top: number; right: number; bottom: number };

/** Whether a panel's rectangle (in % of the screen) reaches into the centre zone. */
export function inCentre(r: Rect): boolean {
  return r.right > CENTRE.left && r.left < CENTRE.right && r.bottom > CENTRE.top && r.top < CENTRE.bottom;
}

/**
 * Moves a panel's anchor (top-left, in %) out of the centre zone, sideways: persistent panels
 * belong on the left and right. Up or down only when neither side has room.
 */
export function nudgeOut(pos: Pos, r: Rect): Pos {
  if (!inCentre(r)) return pos;
  const moves = [
    { x: pos.x - (r.right - CENTRE.left), y: pos.y },
    { x: pos.x + (CENTRE.right - r.left), y: pos.y },
    { x: pos.x, y: pos.y - (r.bottom - CENTRE.top) },
    { x: pos.x, y: pos.y + (CENTRE.bottom - r.top) },
  ];
  const cost = (p: Pos) => Math.abs(p.x - pos.x) + Math.abs(p.y - pos.y);
  const width = r.right - r.left;
  const height = r.bottom - r.top;
  const fits = (p: Pos) => p.x >= 0 && p.y >= 0 && p.x + width <= 100 && p.y + height <= 100;
  const sideways = moves.slice(0, 2).filter(fits);
  const options = sideways.length ? sideways : moves.filter(fits);
  return (options.length ? options : moves).reduce((a, b) => (cost(b) < cost(a) ? b : a));
}

/** Which saved layout a situation uses. */
export function groupFor(context: Context, operatorMode: string | null): LayoutGroup {
  if (operatorMode && OPS_MODES.has(operatorMode)) return "ops";
  switch (context) {
    case "pilot":
      return "pilot";
    case "crew":
    case "seated":
      return "crew";
    case "turret":
      return "turret";
    default:
      return "foot";
  }
}

export class Layouts {
  private store: Store | null = null;
  private saved: Partial<Record<LayoutGroup | typeof SHARED_KEY, PanelPositions>> = {};
  private base: PanelPositions = { ...DEFAULTS };
  /** Panels switched off per layout ("all" for shared panels). */
  private off: Partial<Record<LayoutGroup | typeof SHARED_KEY, string[]>> = {};

  async load(): Promise<void> {
    try {
      this.store = await load(STORE_FILE);
      this.saved = (await this.store.get<typeof this.saved>(STORE_KEY)) ?? {};
      this.off = (await this.store.get<typeof this.off>(OFF_KEY)) ?? {};
      // Milestone 1 saved one layout for everything: keep it as the base for every group.
      const old = await this.store.get<PanelPositions>(OLD_KEY);
      if (old) this.base = { ...DEFAULTS, ...old };
    } catch (err) {
      console.error("[layout] could not load", err);
    }
  }

  /** The position of a panel in a group. */
  get(group: LayoutGroup, panel: string): Pos {
    if (SHARED_PANELS.has(panel) && this.saved[SHARED_KEY]?.[panel]) return this.saved[SHARED_KEY][panel];
    return this.saved[group]?.[panel] ?? GROUP_DEFAULTS[group]?.[panel] ?? this.base[panel] ?? DEFAULTS[panel] ?? { x: 40, y: 40 };
  }

  set(group: LayoutGroup, panel: string, pos: Pos): void {
    if (SHARED_PANELS.has(panel)) {
      this.saved[SHARED_KEY] = { ...this.saved[SHARED_KEY], [panel]: pos };
      return;
    }
    this.saved[group] = { ...this.saved[group], [panel]: pos };
  }

  /** Whether the player switched a panel off in this layout. */
  isOff(group: LayoutGroup, panel: string): boolean {
    const key = SHARED_PANELS.has(panel) ? SHARED_KEY : group;
    return this.off[key]?.includes(panel) ?? false;
  }

  toggleOff(group: LayoutGroup, panel: string): void {
    const key = SHARED_PANELS.has(panel) ? SHARED_KEY : group;
    const list = this.off[key] ?? [];
    this.off[key] = list.includes(panel) ? list.filter((p) => p !== panel) : [...list, panel];
  }

  async save(): Promise<void> {
    try {
      await this.store?.set(STORE_KEY, this.saved);
      await this.store?.set(OFF_KEY, this.off);
      await this.store?.save();
    } catch (err) {
      console.error("[layout] could not save", err);
    }
  }

  /** Forgets every saved position. */
  async reset(): Promise<void> {
    this.saved = {};
    this.off = {};
    this.base = { ...DEFAULTS };
    try {
      await this.store?.delete(OLD_KEY);
    } catch {
      // Nothing to delete.
    }
    await this.save();
  }
}
