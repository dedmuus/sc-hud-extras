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
  short: string;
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

export interface VitalsView {
  health: number | null;
  oxygen: number | null;
  hunger: number | null;
  thirst: number | null;
  bodyTemp: number | null;
  low: string[];
}

export interface ContractView {
  title: string;
  giver: string;
  objective: string | null;
  done: number;
  total: number;
  endsAtMs: number | null;
}

export interface LocationView {
  path: string[];
  jurisdiction: string | null;
  armistice: boolean;
  crimeStat: number;
}

export interface PerfView {
  fps: number;
  frameMs: number;
  gpuMs: number | null;
  pingMs: number | null;
  packetLoss: number | null;
  serverFps: number | null;
  vramUsedMb: number | null;
  vramBudgetMb: number | null;
  shard: string | null;
}

export interface TitleView {
  seq: number;
  place: string;
  sub: string;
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
  vitals: VitalsView | null;
  ranges: RangeView;
  contract: ContractView | null;
  place: LocationView | null;
  perf: PerfView | null;
  title: TitleView | null;
  gameTimeMs: number;
  hauling: HaulingView | null;
  nearestServices: { name: string; distance: string } | null;
  hold: HoldPlan | null;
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
  minimal: boolean;
  streamer: boolean;
  gameRunning: boolean;
  fullscreenHint: boolean;
  vitalsMode: VitalsMode;
  showContract: boolean;
  showLocation: boolean;
  showPerf: boolean;
  arrivalBanner: boolean;
  arrivalStyle: "simple" | "cinematic";
  showNotes: boolean;
  haulingMode: boolean;
  haulingAuto: boolean;
  trade: TradeView | null;
  uexError: string | null;
}

export type VitalsMode = "off" | "low" | "always";

export interface Settings {
  hotkeys: Record<string, string>;
  manualPassphrase: string;
  gameFolder: string;
  opacity: number;
  followShipColor: boolean;
  shipColors: Record<string, string>;
  alertOnly: boolean;
  minimal: boolean;
  companion: boolean;
  companionPort: number;
  keyboardHook: boolean;
  streamerMode: boolean;
  hideFromCapture: boolean;
  autostart: boolean;
  followGame: boolean;
  vitalsMode: VitalsMode;
  rangeWarnPercent: number;
  vitalsLowPercent: number;
  memoryWarnPercent: number;
  showContract: boolean;
  showLocation: boolean;
  showPerf: boolean;
  arrivalBanner: boolean;
  arrivalStyle: "simple" | "cinematic";
  showNotes: boolean;
  haulingMode: boolean;
  haulingAuto: boolean;
  uexPrices: boolean;
  updateCheck: "ask" | "on" | "off";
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

export type Earning = "contracts" | "trading" | "refinery" | "upkeep" | "other";

export interface Recap {
  startedMs: number;
  endedMs: number;
  playedMs: number;
  balanceStart: number | null;
  balanceEnd: number | null;
  earnings: Partial<Record<Earning, number>> & Record<string, number>;
  deaths: number;
  downs: number;
  jumps: number;
  contractsCompleted: number;
  contractsFailed: number;
  contractsAbandoned: number;
  activity: Record<string, number>;
}

export interface Playtime {
  totalMs: number;
  sessions: number;
  sinceMs: number | null;
}

export interface RecapPayload {
  live: boolean;
  recap: Recap | null;
  playtime: Playtime | null;
  streamer: boolean;
}

export interface StopAction {
  letter: string;
  color: string;
  pickup: boolean;
  commodity: string;
  amount: number;
  scu: boolean;
  done: boolean;
}

export interface Stop {
  place: string;
  actions: StopAction[];
  done: boolean;
}

export interface HaulingView {
  contracts: { letter: string; color: string; title: string; scu: number; delivered: number }[];
  stops: Stop[];
  next: string | null;
  profit: number;
  perHour: number | null;
  runMs: number;
}

export interface TradeIdea {
  commodity: string;
  buy: number;
  sellAt: string;
  sell: number;
  margin: number;
}

export interface TradeView {
  terminal: string;
  ideas: TradeIdea[];
  fetchedMs: number;
}

export interface HoldPlan {
  ship: string;
  racks: { length: number; width: number; height: number; stacks: (string | null)[] }[];
  legend: [string, string][];
  overflow: number;
  free: number;
}

export interface RangeView {
  fuel: number | null;
  fuelSeconds: number | null;
  fuelRangeM: number | null;
  quantumFuel: number | null;
  quantumRangeM: number | null;
  oxygen: number | null;
  oxygenSeconds: number | null;
  suffocating: boolean;
}

export interface UpdateStatus {
  current: string;
  checking: boolean;
  installing: boolean;
  available: string | null;
  notes: string | null;
  upToDate: boolean;
  error: string | null;
}
