// The phone deck: pages of big buttons, each one a game action from the official telemetry API.
// Pure logic, no DOM, so it can be tested.

export interface ActionInfo {
  name: string;
  category: string;
  holdable: boolean;
}

export interface DeckPage {
  id: string;
  name: string;
  /** Actions in order. */
  actions: string[];
  /** Also show every game action whose category matches this (case-insensitive regex). */
  match?: string;
  /** Edited by hand: show exactly `actions`, nothing added by `match`. */
  fixed?: boolean;
}

export interface Deck {
  version: 1;
  pages: DeckPage[];
  /** Icon picked by hand, per action. */
  icons: Record<string, IconId>;
}

/** One button as drawn: `info` is null while the game isn't listing actions (greyed stand-in). */
export interface DeckButton {
  name: string;
  info: ActionInfo | null;
}

export const ICONS = [
  "gear", "lights", "door", "lock", "power", "shield", "engine", "weapon", "flight", "speed", "decouple", "vtol",
  "quantum", "mining", "salvage", "scan", "eye", "emote", "hud", "dot",
] as const;
export type IconId = (typeof ICONS)[number];

const FLIGHT = [
  "v_toggle_landing_system", "v_lights", "v_toggle_all_doors", "v_toggle_all_doorlocks",
  "v_power_toggle", "v_power_toggle_shields", "v_power_toggle_thrusters", "v_power_toggle_weapons",
  "v_ifcs_vector_decoupling_toggle", "v_ifcs_throttle_swap_mode", "v_ifcs_speed_limiter_toggle", "v_vtol_toggle",
  "v_ifcs_toggle_gforce_safety", "v_ifcs_toggle_esp", "v_ifcs_proximity_assist_toggle", "v_light_amplification_toggle",
];
const WEAPONS = [
  "v_power_toggle_weapons", "v_weapon_gimbals_state_toggle", "v_weapon_staggered_fire_toggle",
  "v_weapon_pip_combination_type_toggle", "v_weapon_pip_toggle_lead_lag", "v_weapon_pip_prec_line_toggle",
  "v_weapon_pip_fade_toggle", "v_weapon_ui_scale_toggle",
];

export function defaultDeck(): Deck {
  return {
    version: 1,
    icons: {},
    pages: [
      { id: "flight", name: "Flight", actions: FLIGHT },
      { id: "weapons", name: "Weapons", actions: WEAPONS, match: "weapon" },
      { id: "foot", name: "On foot", actions: [], match: "foot|player|personal|emote|eva" },
      { id: "work", name: "Mining & salvage", actions: [], match: "mining|salvage|scan|tractor" },
      { id: "turret", name: "Turret", actions: [], match: "turret" },
      { id: "custom", name: "Custom", actions: [], fixed: true },
    ],
  };
}

/** A saved deck from the PC, or the default when it is missing or not one of ours. */
export function parseDeck(value: unknown): Deck {
  const d = value as Partial<Deck> | null;
  if (!d || d.version !== 1 || !Array.isArray(d.pages) || d.pages.length === 0) return defaultDeck();
  const pages = d.pages
    .filter((p) => p && typeof p.id === "string" && typeof p.name === "string" && Array.isArray(p.actions))
    .map((p) => ({ ...p, actions: p.actions.filter((a) => typeof a === "string") }));
  return pages.length ? { version: 1, pages, icons: { ...(d.icons ?? {}) } } : defaultDeck();
}

/** The buttons on a page. With the game's list, only actions the game offers; without it, the
 *  page's own names as stand-ins. */
export function pageButtons(page: DeckPage, available: ActionInfo[] | null): DeckButton[] {
  if (!available) return page.actions.map((name) => ({ name, info: null }));
  const byName = new Map(available.map((a) => [a.name, a]));
  const out: DeckButton[] = [];
  const seen = new Set<string>();
  for (const name of page.actions) {
    const info = byName.get(name);
    if (info && !seen.has(name)) {
      out.push({ name, info });
      seen.add(name);
    }
  }
  if (page.match && !page.fixed) {
    let re: RegExp | null = null;
    try {
      re = new RegExp(page.match, "i");
    } catch {
      re = null;
    }
    for (const a of available) {
      if (re && !seen.has(a.name) && (re.test(a.category) || re.test(a.name))) {
        out.push({ name: a.name, info: a });
        seen.add(a.name);
      }
    }
  }
  return out;
}

/** Which default page fits what the player is doing, or null to stay where we are. */
export function pageForContext(context: string, operatorMode: string | null, pages: DeckPage[]): string | null {
  const want =
    operatorMode === "mining" || operatorMode === "salvage" || operatorMode === "scanning"
      ? "work"
      : operatorMode === "turret" || context === "turret"
        ? "turret"
        : operatorMode === "combat" || operatorMode === "missile"
          ? "weapons"
          : context === "pilot" || context === "crew" || context === "seated"
            ? "flight"
            : context === "on_foot" || context === "eva"
              ? "foot"
              : null;
  return want && pages.some((p) => p.id === want) ? want : null;
}

const NAMES: Record<string, string> = {
  v_toggle_landing_system: "Landing gear",
  v_lights: "Lights",
  v_toggle_all_doors: "Doors",
  v_toggle_all_doorlocks: "Door locks",
  v_power_toggle: "Power",
  v_power_toggle_shields: "Shields",
  v_power_toggle_thrusters: "Engines",
  v_power_toggle_weapons: "Weapon power",
  v_ifcs_vector_decoupling_toggle: "Decoupled",
  v_ifcs_throttle_swap_mode: "Cruise",
  v_ifcs_speed_limiter_toggle: "Speed limiter",
  v_vtol_toggle: "VTOL",
  v_ifcs_toggle_gforce_safety: "G-safe",
  v_ifcs_toggle_esp: "ESP",
  v_ifcs_proximity_assist_toggle: "Prox assist",
  v_ifcs_gravity_compensation_toggle: "Gravity comp",
  v_light_amplification_toggle: "Night vision",
  v_weapon_gimbals_state_toggle: "Gimbals",
  v_weapon_staggered_fire_toggle: "Staggered fire",
  v_weapon_pip_combination_type_toggle: "Single pip",
  v_weapon_pip_toggle_lead_lag: "Lead / lag pip",
  v_weapon_pip_prec_line_toggle: "Precision lines",
  v_weapon_pip_fade_toggle: "Pip fade",
  v_weapon_ui_scale_toggle: "Magnified HUD",
};

/** "v_toggle_landing_system" → "Landing gear"; unknown names are tidied ("v_foo_bar" → "Foo bar"). */
export function actionLabel(name: string): string {
  const known = NAMES[name];
  if (known) return known;
  const words = name
    .replace(/^(v|pl|ui|foip)_/, "")
    .replace(/_/g, " ")
    .replace(/\btoggle\b/g, "")
    .replace(/\s+/g, " ")
    .trim();
  return words ? words.charAt(0).toUpperCase() + words.slice(1) : name;
}

const ICON_RULES: [RegExp, IconId][] = [
  [/landing|gear/, "gear"],
  [/light_amp|night/, "eye"],
  [/light/, "lights"],
  [/doorlock|lock/, "lock"],
  [/door/, "door"],
  [/shield/, "shield"],
  [/thruster|engine/, "engine"],
  [/weapon|pip|gimbal|stagger|missile/, "weapon"],
  [/power/, "power"],
  [/vtol/, "vtol"],
  [/quantum|qt_/, "quantum"],
  [/mining|mine_/, "mining"],
  [/salvag|tractor/, "salvage"],
  [/scan|ping|radar/, "scan"],
  [/decoupl/, "decouple"],
  [/cruise|speed|throttle/, "speed"],
  [/ifcs|esp|gforce|prox|stabil|gravity|flight/, "flight"],
  [/emote|wave|dance|salute|gesture/, "emote"],
  [/hud|ui_|visor|helmet/, "hud"],
];

export function iconFor(name: string, picked: Record<string, IconId>): IconId {
  const chosen = picked[name];
  if (chosen && (ICONS as readonly string[]).includes(chosen)) return chosen;
  return ICON_RULES.find(([re]) => re.test(name))?.[1] ?? "dot";
}

/** Moves an item one place left (-1) or right (+1); unchanged at the ends. */
export function move<T>(list: T[], index: number, step: -1 | 1): T[] {
  const to = index + step;
  if (index < 0 || index >= list.length || to < 0 || to >= list.length) return list;
  const out = [...list];
  [out[index], out[to]] = [out[to], out[index]];
  return out;
}
