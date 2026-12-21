// Line icons for deck buttons, drawn for this app on a 24-unit grid (stroke, no fill).
import type { IconId } from "./deck";

const PATHS: Record<IconId, string> = {
  gear: "M12 3v7M8 10h8M12 10l-4 6M12 10l4 6M5 19a2 2 0 1 0 4 0a2 2 0 1 0-4 0M15 19a2 2 0 1 0 4 0a2 2 0 1 0-4 0",
  lights: "M9 17h6M10 20h4M12 3a6 6 0 0 0-3.5 10.9c.3.3.5.7.5 1.1v2h6v-2c0-.4.2-.8.5-1.1A6 6 0 0 0 12 3z",
  door: "M6 21V4a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v17M3 21h18M14 12h.01",
  lock: "M6 11h12v10H6zM8.5 11V7.5a3.5 3.5 0 0 1 7 0V11M12 15v2",
  power: "M12 3v9M7.05 6.05a7 7 0 1 0 9.9 0",
  shield: "M12 3l7 3v5c0 4.5-3 8.3-7 10c-4-1.7-7-5.5-7-10V6z",
  engine: "M4 9h9l4-3v12l-4-3H4zM20 9v6M17 12h3",
  weapon: "M12 3v5M12 16v5M3 12h5M16 12h5M12 8a4 4 0 1 0 0 8a4 4 0 1 0 0-8",
  flight: "M12 3l2 7l7 4v2l-7-1.5l-.5 4.5l2.5 2v1l-4-1l-4 1v-1l2.5-2l-.5-4.5L3 16v-2l7-4z",
  speed: "M5.6 18.4a9 9 0 1 1 12.8 0M12 14l4-4M12 14h.01",
  decouple: "M12 4v16M8 8L4 12l4 4M16 8l4 4l-4 4",
  vtol: "M12 3v11M8 10l4 4l4-4M5 20h14M5 17h3M16 17h3",
  quantum: "M4 12h10M10 6l6 6l-6 6M18 5v14M21 8v8",
  mining: "M4 20l9-9M14 4l6 6M11 7l3-3c2 0 4 2 6 6l-3 3z",
  salvage: "M4 20h16M7 20V9l5-5l5 5v11M10 20v-6h4v6",
  scan: "M12 12l6-6M12 21a9 9 0 1 1 9-9M12 16a4 4 0 1 1 4-4",
  eye: "M2 12s3.5-6 10-6s10 6 10 6s-3.5 6-10 6S2 12 2 12zM12 9a3 3 0 1 0 0 6a3 3 0 1 0 0-6",
  emote: "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M8.5 14.5s1.2 2 3.5 2s3.5-2 3.5-2M9 9.5h.01M15 9.5h.01",
  hud: "M3 7V4h3M18 4h3v3M21 17v3h-3M6 20H3v-3M8 12h8M12 8v8",
  dot: "M12 8a4 4 0 1 0 0 8a4 4 0 1 0 0-8",
};

export function iconSvg(id: IconId): string {
  return `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${PATHS[id]}"/></svg>`;
}
