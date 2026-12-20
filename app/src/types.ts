// Shapes of the data the Rust side sends (see app/src-tauri/src/main.rs and crates/hud-core).

export type Context =
  | "offline"
  | "menu"
  | "loading"
  | "paused"
  | "on_foot"
  | "eva"
  | "pilot"
  | "crew"
  | "turret"
  | "seated";

export interface QuantumView {
  source: "live" | "latch";
  phase: "aligning" | "traveling";
  destination: string;
  etaSeconds: number | null;
  distanceM: number | null;
  spool: number;
  calibration: number;
  headsUp: boolean;
}

export interface Banner {
  seq: number;
  kind: "arrived" | "check_position";
  place: string;
  text: string;
  confirmed: boolean;
}

export type Level = "info" | "good" | "caution" | "danger";

export interface Alert {
  id: string;
  level: Level;
  text: string;
}

export interface Toast {
  id: number;
  kind: string;
  level: Level;
  text: string;
  amount: number | null;
}

export interface Ship {
  name: string;
  className: string;
  manufacturer: string;
}

export interface HudSnapshot {
  context: Context;
  operatorMode: string | null;
  location: string[];
  quantum: QuantumView | null;
  distanceText: string | null;
  banner: Banner | null;
  alerts: Alert[];
  toasts: Toast[];
  ship: Ship | null;
  gameTimeMs: number;
}

export interface LinkInfo {
  status: "no_passphrase" | "connecting" | "connected" | "disconnected" | "unauthenticated";
  detail: string | null;
  source: string | null;
  mock: boolean;
}

export interface HudPayload {
  hud: HudSnapshot;
  link: LinkInfo;
  interact: boolean;
  hidden: boolean;
  color: string;
  alertOnly: boolean;
  streamer: boolean;
  gameRunning: boolean;
  fullscreenHint: boolean;
}

export interface Settings {
  hotkeys: Record<string, string>;
  manualPassphrase: string;
  gameFolder: string;
  opacity: number;
  followShipColor: boolean;
  shipColors: Record<string, string>;
  alertOnly: boolean;
  streamerMode: boolean;
  hideFromCapture: boolean;
  autostart: boolean;
  followGame: boolean;
}

export interface HotkeyAction {
  id: string;
  label: string;
  default: string;
}

export interface SettingsPayload {
  settings: Settings;
  actions: HotkeyAction[];
}

export interface HotkeyIssue {
  id: string;
  level: "error" | "warning";
  message: string;
}

export const HIDDEN_CONTEXTS: ReadonlySet<Context> = new Set(["offline", "menu", "loading", "paused"]);

export function linkText(link: LinkInfo): string {
  const source = link.source ? ` (passphrase: ${link.source})` : "";
  switch (link.status) {
    case "connected":
      return `Connected to ${link.mock ? "mock game" : "Star Citizen"}${source}`;
    case "connecting":
      return `Connecting${source}…`;
    case "unauthenticated":
      return link.detail ?? "The game refused the passphrase.";
    case "no_passphrase":
      return link.detail ?? "No passphrase.";
    default:
      return link.detail ?? "Not connected.";
  }
}
