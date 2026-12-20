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

**Current milestone:** M4 Session and logs (next up).

### Done
- M1: overlay window, interact/hide hotkeys, tray, telemetry connection with passphrase auto-read, quantum panel, on-foot QT latch, arrival banner, settings window.
- Settings window restyle (frameless, HUD style). Moose likes it: use this style for every window.
- M2: per-context layouts (`app/src/overlay/layout.ts`, centre-third rule + sideways nudge), ship colours (`hud-core/theme.rs` + per-ship picks), alerts (`alerts.rs`, levels info/good/caution/danger) and alert-only mode, toasts (`events.rs`), streamer mode (`HudSnapshot::redact`) + hide from capture, single instance, autostart, show/hide with StarCitizen.exe and the exclusive-fullscreen hint (`app/src-tauri/src/watch.rs`). Frontend tests: `npm test` in `app/` (vitest).
- Visual check without the app: copy `app/dist` and add a stub `window.__TAURI_INTERNALS__` (see the scratch `stub.js` approach) and open it in the browser pane. Don't screenshot Moose's desktop.

- M3: vitals strip (off/low/always), range warnings (`hud-core/panels.rs` RangeTracker + `rates.rs`), helmet-off warning, contract card with deadline steps, location line, performance strip (debug info), arrival title (top middle, brief), memory warning (watch.rs working set). Frontend panels in `app/src/overlay/panels.ts`.

### Half-done
- M4 core (committed): `hud-core/src/gamelog.rs` (Game.log line parser for contract accepted/complete/failed, EndMission, objectives, hauling pick/drop stops, quantum arrival, Transaction Complete, Awarded aUEC; `LogTail` read-only follower that notices a new log) and `hud-core/src/session.rs` (`SessionTracker`: earnings split contracts/trading/refinery/upkeep/other by matching wallet changes to log lines within 20 s, deaths, downs, jumps, contract counts, time per activity; `peek()` / `finish()` give a `Recap`). `EventTracker::take_fresh()` added for it. Not yet wired into HudCore or the app.
- Findings from Moose's logs (read-only): Game.log is in the channel folder (LIVE\Game.log); old logs in LIVE\logbackups (2000+ files since Mar 2025). No refinery lines in any log, so the refinery timer must be manual entry. No death line found; deaths come from telemetry ActorDead.

### Next step
1. HudCore: own a SessionTracker; in absorb() call session.frame(now, session::activity(context, ops-mode), balance) and session.toasts(&events.take_fresh(), now); add `log_line(&LogLine)` that feeds session.log and keeps accepted contracts for M5.
2. App: `logwatch.rs` thread, poll LogTail every 1 s on <channel root>\Game.log (expose a public channel-root finder from passphrase.rs); in mock, feed fake log lines from a new `scenario::log_lines()` (contract accepted ~10 s, Contract Complete ~124 s, Transaction).
3. playtime.rs: total of first-to-last timestamp per file in logbackups + Game.log ("since <first date>").
4. Session save as JSON under app data `sessions/`; recap window (recap.html, same frameless HUD style) opened when the game exits and from the tray; the wallet shows only there.
5. Notes/checklists panel (own toggle hotkey, tick-next hotkey, edit in interact mode, plugin-store notes.json) and manual refinery timers (absolute end time, persisted).
6. Checklist section 10, progress, commit, M4 report. Then M5, M6.

### Milestones left
- M4 Session and logs: Game.log watcher; session log; recap (with all-time playtime); refinery timer; notes and checklists.
- M5 Hauling mode (see plan).
- M6 Phone companion (see plan).

### Layout rule (Moose)
- Persistent panels on the left/right edges; the centre third stays clear. Top-middle allowed for brief items (arrival banner, cinematic title: leave the title at top middle). See plan.md.

### Open decisions for Moose
- Licence for our own code before going public.
- App name ("SC HUD Overlay" is a working name).
