# Build progress

Kept up to date after every commit, so a new session can pick up from here.
Read `docs/plan.md` (decisions, anti-cheat hard rule) first.

## How to work in this repo

- Local git only, no remote, never push. Small commits on `main`.
- `protoc` is needed: `PROTOC` = the winget path (`%LOCALAPPDATA%\Microsoft\WinGet\Packages\Google.Protobuf_*\bin\protoc.exe`) or a new shell with it on PATH.
- Build checks from the repo root: `cargo test --workspace`, `cargo clippy --workspace --all-targets` (must stay clean), and `npm run build` in `app/` (runs `tsc`).
- If an overlay instance is running (Moose may leave one open), its exe is locked: build into another dir with `CARGO_TARGET_DIR=target/claude`.
- Never stop processes you didn't start.
- Mock: `npm run app:mock` in `app/`; `--settings` opens the settings window at start. Mock scenarios live in `crates/hud-core/src/scenario.rs`.
- Every feature: mock scenario + unit tests + a section in `docs/test-checklist.md` (setup, steps, expected, pass/fail, VERIFY notes).
- Moose tests in game only at the very end. Don't ask him to test between milestones.

## Status

**Current milestone:** M5 Hauling mode (next up).

### Done
- M4: Game.log reader (`hud-core/gamelog.rs`, app `logwatch.rs`, mock replays `scenario::log_lines()`), session tracker (`session.rs`, in HudCore), session JSON saved in app data `sessions/` when the game closes, recap window (`recap.html`, tray "Session recap…"), all-time playtime from logs (`playtime.rs`), notes/checklists panel (hotkeys Ctrl+Shift+F7 toggle, Ctrl+Shift+F6 tick next, edit in interact mode, store notes.json), manual refinery timers (same store). Checklist section 10.
- M1: overlay window, interact/hide hotkeys, tray, telemetry connection with passphrase auto-read, quantum panel, on-foot QT latch, arrival banner, settings window.
- Settings window restyle (frameless, HUD style). Moose likes it: use this style for every window.
- M2: per-context layouts (`app/src/overlay/layout.ts`, centre-third rule + sideways nudge), ship colours (`hud-core/theme.rs` + per-ship picks), alerts (`alerts.rs`, levels info/good/caution/danger) and alert-only mode, toasts (`events.rs`), streamer mode (`HudSnapshot::redact`) + hide from capture, single instance, autostart, show/hide with StarCitizen.exe and the exclusive-fullscreen hint (`app/src-tauri/src/watch.rs`). Frontend tests: `npm test` in `app/` (vitest).
- Visual check without the app: copy `app/dist` and add a stub `window.__TAURI_INTERNALS__` (see the scratch `stub.js` approach) and open it in the browser pane. Don't screenshot Moose's desktop.

- M3: vitals strip (off/low/always), range warnings (`hud-core/panels.rs` RangeTracker + `rates.rs`), helmet-off warning, contract card with deadline steps, location line, performance strip (debug info), arrival title (top middle, brief), memory warning (watch.rs working set). Frontend panels in `app/src/overlay/panels.ts`.

### Half-done
- Nothing half-done. M4 finished (see Done).
- Findings from Moose's logs (read-only): Game.log is in the channel folder (LIVE\Game.log); old logs in LIVE\logbackups (2000+ files since Mar 2025). No refinery lines in any log, so the refinery timer is manual. No death line found; deaths come from telemetry ActorDead.

### Next step
M5 Hauling mode, in this order:
1. hud-core `hauling.rs`: build contracts from LogEvent (ContractAccepted + HaulingStop lines; HaulingStop lines carry missionId 0000…, so link stops to contracts by the GUID inside objectiveId `d_<hash>_<guid>_<n>_<i>` and by time near Contract Accepted). Merge stops by place code, order route (pick-ups before their drop-offs), auto-tick a stop when the player's location path contains the place and the objective completes (ObjectiveCompleted lines / ContractCompleted). Next-stop and wrong-destination hint (quantum destination not the next stop). Run profit and aUEC/hour from the session's contract earnings since hauling started.
2. Settings: haulingMode (off), haulingAuto (auto on with a hauling contract), hotkey "hauling" Ctrl+Shift+F5, tray item.
3. Overlay hauling panel (right side) with stop checklist, cargo letters/colours per contract.
4. Hold plan: needs CargoPlan MIT ship data; check licence, vendor with notices. UEX prices: off by default, internet-permission prompt. Nearest refuel/repair: StarBreaker (MIT) star-map extraction from Data.p4k, read-only into the app's own folder.
5. Mock scenario hauling lines (scenario::log_lines already has two stops), tests, checklist section 11, commit, report.
Then M6 phone companion.

### Milestones left
- M4 Session and logs: Game.log watcher; session log; recap (with all-time playtime); refinery timer; notes and checklists.
- M5 Hauling mode (see plan).
- M6 Phone companion (see plan).

### Layout rule (Moose)
- Persistent panels on the left/right edges; the centre third stays clear. Top-middle allowed for brief items (arrival banner, cinematic title: leave the title at top middle). See plan.md.

### Open decisions for Moose
- Licence for our own code before going public.
- App name ("SC HUD Overlay" is a working name).
