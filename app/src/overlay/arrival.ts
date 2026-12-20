// One arrival banner per arrival, in the style the player chose. A quantum arrival (with its
// "Location confirmed" / "Check your position" follow-ups) wins over the new-place title.

import type { Banner, TitleView } from "../types";

export interface Arrival {
  style: "simple" | "cinematic";
  /** Changes with each arrival, to replay the animation. */
  key: string;
  label: string;
  text: string;
  sub: string;
  warn: boolean;
}

export function arrival(
  banner: Banner | null,
  title: TitleView | null,
  style: "simple" | "cinematic",
  alertOnly: boolean,
  /** The place of a quantum arrival shown in the last minute: its new-place title is skipped. */
  recentPlace: string | null = null,
): Arrival | null {
  if (banner) {
    const warn = banner.kind === "check_position";
    if (alertOnly && !warn) return null;
    const sub = warn ? banner.text : banner.confirmed ? "Location confirmed" : title?.place === banner.place ? title.sub : "";
    return style === "simple"
      ? { style, key: `b${banner.seq}`, label: warn ? banner.place : "Arrived at", text: warn ? banner.text : banner.place, sub: warn ? "" : sub, warn }
      : { style, key: `b${banner.seq}`, label: "", text: banner.place, sub, warn };
  }
  if (!title || alertOnly || title.place === recentPlace) return null;
  return style === "simple"
    ? { style, key: `t${title.seq}`, label: "Arrived at", text: title.place, sub: title.sub, warn: false }
    : { style, key: `t${title.seq}`, label: "", text: title.place, sub: title.sub, warn: false };
}
